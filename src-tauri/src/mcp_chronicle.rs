//! Stufe 5: Chronik-/Buch-Assistent (UC-4), Namens-Dubletten-Scan (UC-3)
//! & lokaler Medien-/Scan-Zugriff (UC-5, strikt nur Tier 3 `LocalOnlyOllama`).

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

use crate::mcp_data_layer::{
    classify_person_privacy, get_or_create_mcp_token, latest_possible_year, resolve_mcp_token,
    McpAccessTier, PrivacyClassification, ScopedDataFacade, ScopedResult,
    Tier2bHistoricalPersonDto, Tier3FullPersonDto,
};
use crate::mcp_staging::{self, ProposalQueuedDto};
use crate::{get_all_persons_internal, Person};

const MAX_LOCAL_MEDIA_BYTES: usize = 20 * 1024 * 1024; // 20 MB Safety-Cap

// ============================================================================
// UC-4: Chronik- & Familienbuch-DTOs
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleBranchSummaryDto {
    pub branch_token: String,
    pub branch_id: String,
    pub anchor_person_token: String,
    pub name: String,
    pub short_code: String,
    pub descendant_count: usize,
    pub historically_public_count: usize,
    pub protected_living_or_unknown_count: usize,
    pub protected_resn_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleBranchesResponseDto {
    pub tier: String,
    pub count: usize,
    pub branches: Vec<ChronicleBranchSummaryDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleMaskedSummaryDto {
    pub protected_living_or_unknown_count: usize,
    pub protected_resn_count: usize,
    pub masked_person_tokens: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleBranchDossierDto {
    pub tier: String,
    pub branch_token: String,
    pub name: String,
    pub short_code: String,
    pub historically_public_persons: Vec<Tier2bHistoricalPersonDto>,
    pub full_local_persons: Vec<Tier3FullPersonDto>,
    pub protected_summary: ChronicleMaskedSummaryDto,
}

// ============================================================================
// UC-3: Namens-Dubletten-Scan DTOs
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NameDuplicateCandidateDto {
    pub person_a_token: String,
    pub person_b_token: String,
    pub person_a_name: String,
    pub person_b_name: String,
    pub person_a_birth_year: Option<i32>,
    pub person_b_birth_year: Option<i32>,
    pub confidence_score: u32,
    pub match_reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NameDuplicatesResponseDto {
    pub tier: String,
    pub count: usize,
    pub candidates: Vec<NameDuplicateCandidateDto>,
}

// ============================================================================
// UC-5: Lokale Medien-Assets DTOs (Strikt nur Tier 3!)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalMediaAssetMetaDto {
    pub id: String,
    pub file_name: String,
    pub mime_type: String,
    pub width: i64,
    pub height: i64,
    pub byte_size: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalMediaAssetBase64Dto {
    pub id: String,
    pub file_name: String,
    pub mime_type: String,
    pub width: i64,
    pub height: i64,
    pub byte_size: i64,
    pub base64_data: String,
}

fn collect_descendants(
    anchor_id: &str,
    by_id: &HashMap<&str, &Person>,
    max_generations: usize,
) -> Vec<String> {
    let mut visited = HashSet::new();
    let mut ordered = Vec::new();
    let mut queue = VecDeque::new();
    if by_id.contains_key(anchor_id) {
        visited.insert(anchor_id.to_string());
        queue.push_back((anchor_id.to_string(), 0usize));
    }
    while let Some((curr, depth)) = queue.pop_front() {
        ordered.push(curr.clone());
        if depth >= max_generations {
            continue;
        }
        if let Some(p) = by_id.get(curr.as_str()) {
            for cid in &p.children_ids {
                if by_id.contains_key(cid.as_str()) && visited.insert(cid.clone()) {
                    queue.push_back((cid.clone(), depth + 1));
                }
            }
        }
    }
    ordered
}

fn load_branch_rows(conn: &Connection) -> Vec<(String, String, String, String)> {
    let mut out = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT id, anchor_person_id, COALESCE(name, ''), COALESCE(short_code, '')
         FROM lineage_branches
         ORDER BY short_code ASC, name ASC, id ASC",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))) {
            out.extend(rows.filter_map(Result::ok));
        }
    }
    if out.is_empty() {
        if let Ok(mut stmt) = conn.prepare(
            "SELECT person_id, person_id, COALESCE(name, ''), COALESCE(short_code, '')
             FROM root_ancestors
             ORDER BY short_code ASC, name ASC, person_id ASC",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))) {
                out.extend(rows.filter_map(Result::ok));
            }
        }
    }
    out
}

/// UC-4: Listet konfigurierte Stämme (`lineage_branches` / `root_ancestors`) mit Datenschutz-Zählern.
pub fn chronicle_list_branches(
    conn: &Connection,
    tier: McpAccessTier,
    current_year: i32,
) -> Result<ScopedResult<ChronicleBranchesResponseDto>, String> {
    if tier < McpAccessTier::Tier2bHistoricalPublic {
        return Err("chronicle_list_branches erfordert mindestens Tier 2b.".to_string());
    }
    let persons = get_all_persons_internal(conn)?;
    let by_id: HashMap<&str, &Person> = persons.iter().map(|p| (p.id.as_str(), p)).collect();
    let rows = load_branch_rows(conn);

    let mut branches = Vec::with_capacity(rows.len());
    let mut redacted_living = 0usize;
    let mut redacted_resn = 0usize;

    for (branch_id, anchor_id, name, short_code) in rows {
        let branch_token = get_or_create_mcp_token(conn, "branch", &branch_id)?;
        let anchor_person_token = get_or_create_mcp_token(conn, "person", &anchor_id)?;
        let members = collect_descendants(&anchor_id, &by_id, 20);
        let mut pub_cnt = 0usize;
        let mut liv_cnt = 0usize;
        let mut resn_cnt = 0usize;
        for mid in &members {
            if let Some(p) = by_id.get(mid.as_str()) {
                match classify_person_privacy(p, current_year) {
                    PrivacyClassification::HistoricallyPublic => pub_cnt += 1,
                    PrivacyClassification::ProtectedLivingOrUnknown => liv_cnt += 1,
                    PrivacyClassification::ProtectedResn => resn_cnt += 1,
                }
            }
        }
        redacted_living += liv_cnt;
        redacted_resn += resn_cnt;

        branches.push(ChronicleBranchSummaryDto {
            branch_token,
            branch_id,
            anchor_person_token,
            name,
            short_code,
            descendant_count: members.len(),
            historically_public_count: pub_cnt,
            protected_living_or_unknown_count: liv_cnt,
            protected_resn_count: resn_cnt,
        });
    }

    let count = branches.len();
    Ok(ScopedResult {
        data: ChronicleBranchesResponseDto {
            tier: tier.as_str().to_string(),
            count,
            branches,
        },
        records_returned: count,
        redacted_living_count: redacted_living,
        redacted_resn_count: redacted_resn,
    })
}

/// UC-4: Erstellt ein Stamm-Dossier passend zum Tier:
/// - `Tier 2b`: Klardaten nur für `HistoricallyPublic`, keine `NOTE`s, lebende Nachkommen maskiert.
/// - `Tier 3`: Vollständiges lokales Dossier (respektiert weiterhin `RESN: PRIVACY`).
pub fn chronicle_get_branch_dossier(
    conn: &Connection,
    tier: McpAccessTier,
    current_year: i32,
    branch_ref: &str,
    max_generations: usize,
) -> Result<ScopedResult<ChronicleBranchDossierDto>, String> {
    if tier < McpAccessTier::Tier2bHistoricalPublic {
        return Err("chronicle_get_branch_dossier erfordert mindestens Tier 2b.".to_string());
    }
    let trimmed = branch_ref.trim();
    let rows = load_branch_rows(conn);
    let resolved_id = resolve_mcp_token(conn, "branch", trimmed)?;
    let (branch_id, anchor_id, name, short_code) = rows
        .into_iter()
        .find(|(bid, aid, _, _)| {
            bid == trimmed || aid == trimmed || resolved_id.as_deref() == Some(bid.as_str())
        })
        .ok_or_else(|| format!("Stamm '{}' nicht gefunden.", trimmed))?;

    let branch_token = get_or_create_mcp_token(conn, "branch", &branch_id)?;
    let persons = get_all_persons_internal(conn)?;
    let by_id: HashMap<&str, &Person> = persons.iter().map(|p| (p.id.as_str(), p)).collect();
    let members = collect_descendants(&anchor_id, &by_id, max_generations.clamp(1, 30));

    let facade = ScopedDataFacade::new(conn, tier, current_year);
    let mut historically_public_persons = Vec::new();
    let mut full_local_persons = Vec::new();
    let mut masked_tokens = Vec::new();
    let mut liv_cnt = 0usize;
    let mut resn_cnt = 0usize;

    for mid in members {
        if tier >= McpAccessTier::Tier3FullLocal {
            let sr = facade.get_tier3_full_person(&mid)?;
            if let Some(dto) = sr.data {
                full_local_persons.push(dto);
            } else if sr.redacted_resn_count > 0 {
                resn_cnt += 1;
                masked_tokens.push(get_or_create_mcp_token(conn, "person", &mid)?);
            }
        } else {
            let sr = facade.get_tier2b_historical_person(&mid)?;
            if let Some(dto) = sr.data {
                historically_public_persons.push(dto);
            } else {
                if sr.redacted_resn_count > 0 {
                    resn_cnt += 1;
                } else {
                    liv_cnt += 1;
                }
                masked_tokens.push(get_or_create_mcp_token(conn, "person", &mid)?);
            }
        }
    }

    let returned = historically_public_persons.len() + full_local_persons.len();
    Ok(ScopedResult {
        data: ChronicleBranchDossierDto {
            tier: tier.as_str().to_string(),
            branch_token,
            name,
            short_code,
            historically_public_persons,
            full_local_persons,
            protected_summary: ChronicleMaskedSummaryDto {
                protected_living_or_unknown_count: liv_cnt,
                protected_resn_count: resn_cnt,
                masked_person_tokens: masked_tokens,
            },
        },
        records_returned: returned,
        redacted_living_count: liv_cnt,
        redacted_resn_count: resn_cnt,
    })
}

/// UC-4: Legt einen Chronik- / LaTeX-`% lg-anchor:`-Entwurf als `ai_draft` im Staging-Korb ab.
/// Überschreibt niemals direkt `.tex`-Dateien.
pub fn chronicle_propose_chapter_draft(
    conn: &Connection,
    profile_name: &str,
    tier: McpAccessTier,
    branch_ref: Option<&str>,
    title: &str,
    format: &str,
    content: &str,
    rationale: &str,
) -> Result<ProposalQueuedDto, String> {
    if tier < McpAccessTier::Tier2bHistoricalPublic {
        return Err("chronicle_propose_chapter_draft erfordert mindestens Tier 2b.".to_string());
    }
    let resolved_branch = match branch_ref.map(str::trim).filter(|s| !s.is_empty()) {
        Some(b) => Some(resolve_mcp_token(conn, "branch", b)?.unwrap_or_else(|| b.to_string())),
        None => None,
    };
    let fmt = match format.trim().to_ascii_lowercase().as_str() {
        "latex" | "tex" => "latex",
        _ => "markdown",
    };
    mcp_staging::propose_chronicle_draft(
        conn,
        profile_name,
        tier,
        resolved_branch.as_deref(),
        title,
        fmt,
        content,
        rationale,
    )
}

fn normalize_name_token(raw: Option<&str>) -> String {
    raw.unwrap_or("")
        .to_lowercase()
        .replace('ä', "ae")
        .replace('ö', "oe")
        .replace('ü', "ue")
        .replace('ß', "ss")
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// UC-3 Erweiterung (`Tier 2b` / `Tier 3`): Namens-Dubletten-Scan.
/// In `Tier 2b` werden ausschließlich `HistoricallyPublic`-Personen verglichen,
/// sodass keine Namen lebender oder `RESN`-geschützter Personen abfließen.
pub fn quality_find_name_duplicates(
    conn: &Connection,
    tier: McpAccessTier,
    current_year: i32,
    min_score: u32,
    limit: usize,
) -> Result<ScopedResult<NameDuplicatesResponseDto>, String> {
    if tier < McpAccessTier::Tier2bHistoricalPublic {
        return Err("quality_find_name_duplicates erfordert mindestens Tier 2b.".to_string());
    }
    let persons = get_all_persons_internal(conn)?;
    let mut visible: Vec<(&Person, String, String, Option<i32>)> = Vec::new();
    let mut redacted_living = 0usize;
    let mut redacted_resn = 0usize;

    for p in &persons {
        let cls = classify_person_privacy(p, current_year);
        match cls {
            PrivacyClassification::ProtectedResn => {
                redacted_resn += 1;
                continue;
            }
            PrivacyClassification::ProtectedLivingOrUnknown if tier < McpAccessTier::Tier3FullLocal => {
                redacted_living += 1;
                continue;
            }
            _ => {}
        }
        let g = normalize_name_token(p.given_name.as_deref());
        let s = normalize_name_token(p.surname.as_deref());
        if g.is_empty() && s.is_empty() {
            continue;
        }
        let by = latest_possible_year(p.birth_date.as_deref());
        visible.push((p, g, s, by));
    }

    let threshold = min_score.min(100);
    let max_items = limit.clamp(1, 200);
    let mut candidates = Vec::new();

    for i in 0..visible.len() {
        for j in (i + 1)..visible.len() {
            let (pa, ga, sa, ba) = &visible[i];
            let (pb, gb, sb, bb) = &visible[j];
            if sa.is_empty() || sb.is_empty() || sa != sb {
                continue;
            }
            if let (Some(xa), Some(xb)) = (pa.sex.as_deref(), pb.sex.as_deref()) {
                if !xa.is_empty() && !xb.is_empty() && !xa.eq_ignore_ascii_case(xb) {
                    continue;
                }
            }
            let mut score = 40u32;
            let mut reasons = vec!["MATCH_SURNAME".to_string()];

            if !ga.is_empty() && !gb.is_empty() {
                if ga == gb {
                    score += 35;
                    reasons.push("MATCH_GIVEN_EXACT".to_string());
                } else {
                    let first_a = ga.split_whitespace().next().unwrap_or("");
                    let first_b = gb.split_whitespace().next().unwrap_or("");
                    if !first_a.is_empty() && first_a == first_b {
                        score += 25;
                        reasons.push("MATCH_FIRST_GIVEN".to_string());
                    }
                }
            }
            if let (Some(ya), Some(yb)) = (ba, bb) {
                let diff = (ya - yb).abs();
                if diff == 0 {
                    score += 25;
                    reasons.push("MATCH_BIRTH_YEAR_EXACT".to_string());
                } else if diff <= 2 {
                    score += 18;
                    reasons.push("MATCH_BIRTH_YEAR_CLOSE".to_string());
                } else if diff > 10 {
                    continue;
                }
            }
            if score >= threshold {
                let tok_a = get_or_create_mcp_token(conn, "person", &pa.id)?;
                let tok_b = get_or_create_mcp_token(conn, "person", &pb.id)?;
                let name_a = format!(
                    "{} {}",
                    pa.given_name.as_deref().unwrap_or(""),
                    pa.surname.as_deref().unwrap_or("")
                )
                .trim()
                .to_string();
                let name_b = format!(
                    "{} {}",
                    pb.given_name.as_deref().unwrap_or(""),
                    pb.surname.as_deref().unwrap_or("")
                )
                .trim()
                .to_string();
                candidates.push(NameDuplicateCandidateDto {
                    person_a_token: tok_a,
                    person_b_token: tok_b,
                    person_a_name: name_a,
                    person_b_name: name_b,
                    person_a_birth_year: *ba,
                    person_b_birth_year: *bb,
                    confidence_score: score.min(100),
                    match_reasons: reasons,
                });
            }
        }
    }

    candidates.sort_by(|a, b| b.confidence_score.cmp(&a.confidence_score));
    candidates.truncate(max_items);
    let count = candidates.len();

    Ok(ScopedResult {
        data: NameDuplicatesResponseDto {
            tier: tier.as_str().to_string(),
            count,
            candidates,
        },
        records_returned: count,
        redacted_living_count: redacted_living,
        redacted_resn_count: redacted_resn,
    })
}

/// UC-5 (Strikt nur Tier 3 `LocalOnlyOllama` + `allow_local_media`):
/// Listet Metadaten der lokalen `media_assets`.
pub fn media_list_local_assets(conn: &Connection) -> Result<ScopedResult<Vec<LocalMediaAssetMetaDto>>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, file_name, mime_type, width, height, byte_size, created_at
             FROM media_assets
             ORDER BY created_at DESC, id ASC",
        )
        .map_err(|e| e.to_string())?;
    let items: Vec<LocalMediaAssetMetaDto> = stmt
        .query_map([], |r| {
            Ok(LocalMediaAssetMetaDto {
                id: r.get(0)?,
                file_name: r.get(1)?,
                mime_type: r.get(2)?,
                width: r.get(3)?,
                height: r.get(4)?,
                byte_size: r.get(5)?,
                created_at: r.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();
    let count = items.len();
    Ok(ScopedResult {
        data: items,
        records_returned: count,
        redacted_living_count: 0,
        redacted_resn_count: 0,
    })
}

/// UC-5 (Strikt nur Tier 3 `LocalOnlyOllama` + `allow_local_media`):
/// Liefert ein einzelnes lokales Medien-Asset als Base64-String.
pub fn media_get_local_asset_base64(
    conn: &Connection,
    asset_id: &str,
) -> Result<ScopedResult<LocalMediaAssetBase64Dto>, String> {
    let trimmed = asset_id.trim();
    if trimmed.is_empty() {
        return Err("Parameter 'asset_id' fehlt.".to_string());
    }
    let row: (String, String, String, i64, i64, i64, Vec<u8>) = conn
        .query_row(
            "SELECT id, file_name, mime_type, width, height, byte_size, data
             FROM media_assets WHERE id = ?1",
            [trimmed],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            },
        )
        .optional()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Medien-Asset '{}' nicht gefunden.", trimmed))?;

    if row.6.len() > MAX_LOCAL_MEDIA_BYTES {
        return Err(format!(
            "Medien-Asset '{}' überschreitet das lokale Größenlimit (20 MB).",
            trimmed
        ));
    }

    Ok(ScopedResult {
        data: LocalMediaAssetBase64Dto {
            id: row.0,
            file_name: row.1,
            mime_type: row.2,
            width: row.3,
            height: row.4,
            byte_size: row.5,
            base64_data: BASE64_STANDARD.encode(&row.6),
        },
        records_returned: 1,
        redacted_living_count: 0,
        redacted_resn_count: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_in_memory_database;

    fn seed_chronicle_db() -> Connection {
        let conn = init_in_memory_database().unwrap();
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, restriction, json_data)
            VALUES
                ('I_ROOT', 'I_ROOT', 'HeinrichHist', 'Froning', 'M', '10 MAY 1840', 'Münster', '12 JUN 1905', 'Münster', NULL, '{\"NOTE\":\"SECRET_NOTE_2B\"}'),
                ('I_DUP', 'I_DUP', 'HeinrichHist', 'Froning', 'M', '11 MAY 1841', 'Münster', '01 JAN 1906', 'Münster', NULL, '{}'),
                ('I_LIV_CHILD', 'I_LIV_CHILD', 'LinaLiving', 'Froning', 'F', '20 APR 1995', 'Köln', NULL, NULL, NULL, '{\"NOTE\":\"LIVING_NOTE\"}'),
                ('I_LIV_DUP', 'I_LIV_DUP', 'LinaLiving', 'Froning', 'F', '20 APR 1995', 'Köln', NULL, NULL, NULL, '{}'),
                ('I_RESN', 'I_RESN', 'ResnHist', 'Froning', 'M', '01 JAN 1842', 'Berlin', '01 JAN 1902', 'Berlin', 'PRIVACY', '{\"NOTE\":\"RESN_NOTE\"}');

            INSERT INTO families (id, xref_id, husband_id, wife_id, json_data)
            VALUES ('F1', 'F1', 'I_ROOT', NULL, '{}');
            INSERT INTO parent_child (family_id, child_id)
            VALUES ('F1', 'I_LIV_CHILD'), ('F1', 'I_RESN');

            INSERT INTO lineage_branches (id, root_person_id, anchor_person_id, name, short_code, color, notes, created_at, updated_at)
            VALUES ('B_MAIN', 'I_ROOT', 'I_ROOT', 'Hauptstamm', 'H1', '#2563eb', '', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');

            INSERT INTO media_assets (id, file_name, mime_type, width, height, byte_size, data, created_at)
            VALUES ('ASSET_1', 'scan.png', 'image/png', 10, 10, 4, X'89504E47', '2026-01-01T00:00:00Z');
            ",
        )
        .unwrap();
        conn
    }

    #[test]
    fn test_chronicle_dossier_tier2b_vs_tier3_and_duplicates() {
        let conn = seed_chronicle_db();

        // Tier 2b: Nur HistoricallyPublic, KEINE NOTEs, lebende & RESN maskiert
        let d2b = chronicle_get_branch_dossier(
            &conn,
            McpAccessTier::Tier2bHistoricalPublic,
            2026,
            "B_MAIN",
            10,
        )
        .unwrap();
        let j2b = serde_json::to_string(&d2b.data).unwrap();
        assert!(j2b.contains("HeinrichHist"));
        assert!(!j2b.contains("LinaLiving"));
        assert!(!j2b.contains("ResnHist"));
        assert!(!j2b.contains("SECRET_NOTE_2B"));
        assert!(!j2b.contains("LIVING_NOTE"));
        assert_eq!(d2b.data.protected_summary.protected_living_or_unknown_count, 1);
        assert_eq!(d2b.data.protected_summary.protected_resn_count, 1);

        // Tier 3: Enthält lebende Personen + NOTEs, respektiert weiterhin RESN: PRIVACY
        let d3 = chronicle_get_branch_dossier(
            &conn,
            McpAccessTier::Tier3FullLocal,
            2026,
            "B_MAIN",
            10,
        )
        .unwrap();
        let j3 = serde_json::to_string(&d3.data).unwrap();
        assert!(j3.contains("HeinrichHist"));
        assert!(j3.contains("LinaLiving"));
        assert!(j3.contains("SECRET_NOTE_2B"));
        assert!(j3.contains("LIVING_NOTE"));
        assert!(!j3.contains("ResnHist"));
        assert_eq!(d3.data.protected_summary.protected_resn_count, 1);

        // Namens-Dubletten-Scan: in Tier 2b nur historisches Paar sichtbar, nicht lebendes Paar!
        let dup2b = quality_find_name_duplicates(&conn, McpAccessTier::Tier2bHistoricalPublic, 2026, 70, 50).unwrap();
        assert_eq!(dup2b.data.count, 1);
        assert!(dup2b.data.candidates[0].person_a_name.contains("HeinrichHist"));

        let dup3 = quality_find_name_duplicates(&conn, McpAccessTier::Tier3FullLocal, 2026, 70, 50).unwrap();
        assert_eq!(dup3.data.count, 2);

        // Chronik-Entwurf landet als ai_draft im Staging-Korb
        let q = chronicle_propose_chapter_draft(
            &conn,
            "Ollama Local",
            McpAccessTier::Tier3FullLocal,
            Some("B_MAIN"),
            "Kapitel Hauptstamm",
            "latex",
            "% lg-anchor: I_ROOT\n\\section{Hauptstamm}",
            "Erstentwurf",
        )
        .unwrap();
        assert_eq!(q.provenance_flag, "ai_draft");
        assert_eq!(q.proposal_kind, "chronicle_draft");

        // Lokale Medien-Assets Base64-Roundtrip
        let meta = media_list_local_assets(&conn).unwrap();
        assert_eq!(meta.data.len(), 1);
        let b64 = media_get_local_asset_base64(&conn, "ASSET_1").unwrap();
        assert_eq!(b64.data.base64_data, BASE64_STANDARD.encode([0x89, 0x50, 0x4E, 0x47]));
    }
}
