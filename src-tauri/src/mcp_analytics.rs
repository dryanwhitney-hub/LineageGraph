//! Stufe 3: Cloud-sichere Forschungs-, Insel-, Plausibilitäts- & Pfad-Tools
//! (UC-2 & UC-3 Read-Only in Tier 1–2, ohne Klarnamen, ohne exakte Tagesdaten,
//! ohne `NOTE`-Freitexte und ohne `EXID`/`media_assets`).

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use crate::gedcom_date::{self, GedcomDateExpr};
use crate::mcp_data_layer::{
    self, classify_person_privacy, get_or_create_mcp_token, has_privacy_restriction,
    resolve_mcp_token, McpAccessTier, PrivacyClassification, ScopedDataFacade, ScopedResult,
    Tier1TreeStatsDto,
};
use crate::research;
use crate::{get_all_persons_internal, Person};

const MAX_ADVICE_LEN: usize = 2000;

fn coarse_region(place: Option<&str>) -> Option<String> {
    let raw = place?.trim();
    if raw.is_empty() {
        return None;
    }
    let last = raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .next_back()?;
    if last.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(last.to_string())
}

fn decade_string(year: i32) -> String {
    if year < 0 {
        format!("{}s BCE", ((-year) / 10) * 10)
    } else {
        format!("{}s", (year / 10) * 10)
    }
}

/// Extrahiert ein einzelnes plausibles Jahr für biologisch-chronologische Prüfungen
/// (nur für eindeutige/`ABT`/`CAL`/`EST`/`INT`-Daten oder exakte Start-/Endpunkte).
fn parse_plausibility_year(date_str: Option<&str>) -> Option<i32> {
    let raw = date_str?.trim();
    if raw.is_empty() {
        return None;
    }
    let expr = gedcom_date::parse_date_expr(raw)?;
    let simple = match expr {
        GedcomDateExpr::Exact(d)
        | GedcomDateExpr::Approx { date: d, .. }
        | GedcomDateExpr::Interpreted { date: d, .. } => d,
        GedcomDateExpr::Between { start, end } => {
            if start.year == end.year && start.is_bce == end.is_bce {
                start
            } else {
                return None;
            }
        }
        GedcomDateExpr::RangeSingle { .. } | GedcomDateExpr::Period { .. } | GedcomDateExpr::Phrase(_) => {
            return None;
        }
    };
    Some(if simple.is_bce { -simple.year } else { simple.year })
}

// ============================================================================
// UC-2 DTOs (Tier 1–2)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchGapItemDto {
    pub task_token: String,
    pub person_token: String,
    pub privacy_class: PrivacyClassification,
    pub gap_type: String,
    pub status: String,
    pub priority_score: i32,
    pub birth_decade: Option<String>,
    pub death_decade: Option<String>,
    pub region: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchGapsResponseDto {
    pub tier: String,
    pub total_count: usize,
    pub gaps: Vec<ResearchGapItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IslandConnectionHintDto {
    pub isolated_person_token: String,
    pub target_person_token: String,
    pub target_scope: String,
    pub target_branch_token: Option<String>,
    pub suggestion_kind: String,
    pub suggested_relation: String,
    pub confidence_score: u32,
    pub reason_codes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IsolatedIslandItemDto {
    pub branch_token: String,
    pub anchor_person_token: String,
    pub person_count: usize,
    pub generation_depth: usize,
    pub earliest_decade: Option<String>,
    pub latest_decade: Option<String>,
    pub regions: Vec<String>,
    pub best_confidence_score: u32,
    pub status: String,
    pub suggested_connections: Vec<IslandConnectionHintDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IsolatedIslandsResponseDto {
    pub tier: String,
    pub total_components: usize,
    pub main_tree_person_count: usize,
    pub isolated_branches_count: usize,
    pub islands: Vec<IsolatedIslandItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskAdviceResultDto {
    pub task_token: String,
    pub person_token: String,
    pub updated_at: String,
    pub marker: String,
}

// ============================================================================
// UC-3 Read-Only DTOs (Tier 2)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlausibilityIssueDto {
    pub code: String,
    pub severity: String, // "error" | "warning" | "info"
    pub person_token: String,
    pub related_person_token: Option<String>,
    pub family_token: Option<String>,
    pub delta_years: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlausibilityReportDto {
    pub tier: String,
    pub total_issues: usize,
    pub counts_by_code: BTreeMap<String, usize>,
    pub counts_by_severity: BTreeMap<String, usize>,
    pub issues: Vec<PlausibilityIssueDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KinshipStepDto {
    pub from_token: String,
    pub to_token: String,
    pub edge_role: String, // "father" | "mother" | "parent" | "child" | "spouse"
    pub delta_generation: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KinshipPathDto {
    pub tier: String,
    pub found: bool,
    pub from_token: String,
    pub to_token: String,
    pub step_count: usize,
    pub net_generation_offset: i32,
    pub steps: Vec<KinshipStepDto>,
}

// ============================================================================
// Tool-Implementierungen
// ============================================================================

/// UC-2 (Tier 1): Aggregierte Baum-Übersicht ohne Klarnamen oder Einzeldaten.
pub fn tree_get_anonymized_overview(
    conn: &Connection,
    max_tier: McpAccessTier,
    current_year: i32,
) -> Result<ScopedResult<Tier1TreeStatsDto>, String> {
    ScopedDataFacade::new(conn, max_tier, current_year).get_tier1_tree_stats()
}

/// UC-2 (Tier 2): Offene `research_tasks` auf `p`-/`t`-Tokens ohne Klarnamen oder Notizen.
pub fn research_list_gaps(
    conn: &Connection,
    current_year: i32,
    status_filter: Option<&str>,
    gap_type_filter: Option<&str>,
    limit: usize,
) -> Result<ScopedResult<ResearchGapsResponseDto>, String> {
    let persons = get_all_persons_internal(conn)?;
    let by_id: HashMap<&str, &Person> = persons.iter().map(|p| (p.id.as_str(), p)).collect();
    let effective_status = status_filter
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("open");
    let effective_limit = limit.clamp(1, 500);

    let mut stmt = conn
        .prepare(
            "SELECT id, person_id, gap_type, status, priority_score
             FROM research_tasks
             WHERE status = ?1
             ORDER BY priority_score DESC, id ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows: Vec<(String, String, String, String, i32)> = stmt
        .query_map([effective_status], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();

    let mut gaps = Vec::new();
    let mut redacted_living = 0usize;
    let mut redacted_resn = 0usize;

    for (task_id, person_id, gap_type, status, priority_score) in rows {
        if let Some(gt) = gap_type_filter.map(str::trim).filter(|s| !s.is_empty()) {
            if !gap_type.eq_ignore_ascii_case(gt) {
                continue;
            }
        }
        if gaps.len() >= effective_limit {
            break;
        }
        let task_token = get_or_create_mcp_token(conn, "task", &task_id)?;
        let person_token = get_or_create_mcp_token(conn, "person", &person_id)?;

        let (privacy_class, birth_decade, death_decade, region) =
            if let Some(person) = by_id.get(person_id.as_str()).copied() {
                let cls = classify_person_privacy(person, current_year);
                match cls {
                    PrivacyClassification::ProtectedResn => {
                        redacted_resn += 1;
                        (cls, None, None, None)
                    }
                    PrivacyClassification::ProtectedLivingOrUnknown => {
                        redacted_living += 1;
                        let bd = mcp_data_layer::latest_possible_year(person.birth_date.as_deref())
                            .map(decade_string);
                        let dd = mcp_data_layer::latest_possible_year(person.death_date.as_deref())
                            .map(decade_string);
                        let reg = coarse_region(person.birth_place.as_deref())
                            .or_else(|| coarse_region(person.death_place.as_deref()));
                        (cls, bd, dd, reg)
                    }
                    PrivacyClassification::HistoricallyPublic => {
                        let bd = mcp_data_layer::latest_possible_year(person.birth_date.as_deref())
                            .map(decade_string);
                        let dd = mcp_data_layer::latest_possible_year(person.death_date.as_deref())
                            .map(decade_string);
                        let reg = coarse_region(person.birth_place.as_deref())
                            .or_else(|| coarse_region(person.death_place.as_deref()));
                        (cls, bd, dd, reg)
                    }
                }
            } else {
                redacted_living += 1;
                (PrivacyClassification::ProtectedLivingOrUnknown, None, None, None)
            };

        gaps.push(ResearchGapItemDto {
            task_token,
            person_token,
            privacy_class,
            gap_type,
            status,
            priority_score,
            birth_decade,
            death_decade,
            region,
        });
    }

    let count = gaps.len();
    Ok(ScopedResult {
        data: ResearchGapsResponseDto {
            tier: McpAccessTier::Tier2PseudonymizedDomain.as_str().to_string(),
            total_count: count,
            gaps,
        },
        records_returned: count,
        redacted_living_count: redacted_living,
        redacted_resn_count: redacted_resn,
    })
}

/// UC-2 (Tier 2): Isolierte Teilbäume aus `research::find_isolated_branches`,
/// vollständig ohne Klarnamen, exakte Tagesdaten oder `RESN`-Leaks.
pub fn research_list_islands(
    conn: &Connection,
    current_year: i32,
    active_proband_id: Option<&str>,
    limit: usize,
) -> Result<ScopedResult<IsolatedIslandsResponseDto>, String> {
    let persons = get_all_persons_internal(conn)?;
    let by_id: HashMap<&str, &Person> = persons.iter().map(|p| (p.id.as_str(), p)).collect();
    let res = research::find_isolated_branches(conn, &persons, active_proband_id)?;
    let effective_limit = limit.clamp(1, 200);

    // Vorab b-Tokens für alle isolierten Zweige erzeugen, damit Cross-Branch-Links stabil auflösen
    let mut branch_token_by_num: HashMap<usize, String> = HashMap::new();
    for b in &res.branches {
        let tok = get_or_create_mcp_token(conn, "branch", &b.anchor_person_id)?;
        branch_token_by_num.insert(b.id, tok);
    }

    let mut islands = Vec::new();
    let mut redacted_living = 0usize;
    let mut redacted_resn = 0usize;

    for b in res.branches.iter().take(effective_limit) {
        let branch_token = branch_token_by_num
            .get(&b.id)
            .cloned()
            .unwrap_or_default();
        let anchor_person_token = get_or_create_mcp_token(conn, "person", &b.anchor_person_id)?;

        // Jahrzehnte und grobe Regionen nur aus NICHT-RESN-Personen berechnen
        let mut min_year: Option<i32> = None;
        let mut max_year: Option<i32> = None;
        let mut region_set: Vec<String> = Vec::new();
        let mut seen_regions: HashSet<String> = HashSet::new();

        for bp in &b.persons {
            if let Some(person) = by_id.get(bp.id.as_str()).copied() {
                match classify_person_privacy(person, current_year) {
                    PrivacyClassification::ProtectedResn => {
                        redacted_resn += 1;
                        continue;
                    }
                    PrivacyClassification::ProtectedLivingOrUnknown => {
                        redacted_living += 1;
                    }
                    PrivacyClassification::HistoricallyPublic => {}
                }
                for d in [person.birth_date.as_deref(), person.death_date.as_deref()] {
                    if let Some(y) = mcp_data_layer::latest_possible_year(d) {
                        min_year = Some(min_year.map_or(y, |m| m.min(y)));
                        max_year = Some(max_year.map_or(y, |m| m.max(y)));
                    }
                }
                for pl in [person.birth_place.as_deref(), person.death_place.as_deref()] {
                    if let Some(reg) = coarse_region(pl) {
                        if seen_regions.insert(reg.to_lowercase()) && region_set.len() < 5 {
                            region_set.push(reg);
                        }
                    }
                }
            }
        }

        let mut suggested_connections = Vec::new();
        for sc in &b.suggested_connections {
            let iso_tok = get_or_create_mcp_token(conn, "person", &sc.isolated_person_id)?;
            let tgt_tok = get_or_create_mcp_token(conn, "person", &sc.main_person_id)?;
            let tgt_branch_tok = sc
                .target_branch_id
                .and_then(|bid| branch_token_by_num.get(&bid).cloned());
            let reason_codes: Vec<String> = sc.reason_items.iter().map(|ri| ri.code.clone()).collect();
            suggested_connections.push(IslandConnectionHintDto {
                isolated_person_token: iso_tok,
                target_person_token: tgt_tok,
                target_scope: sc.target_scope.clone(),
                target_branch_token: tgt_branch_tok,
                suggestion_kind: sc.suggestion_kind.clone(),
                suggested_relation: sc.suggested_relation.clone(),
                confidence_score: sc.confidence_score,
                reason_codes,
            });
        }

        islands.push(IsolatedIslandItemDto {
            branch_token,
            anchor_person_token,
            person_count: b.person_count,
            generation_depth: b.generation_depth,
            earliest_decade: min_year.map(decade_string),
            latest_decade: max_year.map(decade_string),
            regions: region_set,
            best_confidence_score: b.best_confidence_score,
            status: b.status.clone(),
            suggested_connections,
        });
    }

    let count = islands.len();
    Ok(ScopedResult {
        data: IsolatedIslandsResponseDto {
            tier: McpAccessTier::Tier2PseudonymizedDomain.as_str().to_string(),
            total_components: res.total_components,
            main_tree_person_count: res.main_tree_person_count,
            isolated_branches_count: res.isolated_branches_count,
            islands,
        },
        records_returned: count,
        redacted_living_count: redacted_living,
        redacted_resn_count: redacted_resn,
    })
}

/// UC-2 (Tier 2): Ergänzt einen bestehenden `research_task` um einen klar
/// gekennzeichneten KI-Entwurfshinweis, ohne bestehende Nutzer-Notizen zu überschreiben.
pub fn research_add_task_advice(
    conn: &Connection,
    profile_name: &str,
    task_ref: &str,
    advice_text: &str,
) -> Result<ScopedResult<TaskAdviceResultDto>, String> {
    let trimmed_ref = task_ref.trim();
    if trimmed_ref.is_empty() {
        return Err("Parameter 'task_token' fehlt.".to_string());
    }
    let trimmed_advice = advice_text.trim();
    if trimmed_advice.is_empty() {
        return Err("Parameter 'advice_text' darf nicht leer sein.".to_string());
    }
    if trimmed_advice.chars().count() > MAX_ADVICE_LEN {
        return Err(format!(
            "Parameter 'advice_text' darf maximal {} Zeichen enthalten.",
            MAX_ADVICE_LEN
        ));
    }

    let real_task_id = match resolve_mcp_token(conn, "task", trimmed_ref)? {
        Some(id) => id,
        None => {
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM research_tasks WHERE id = ?1)",
                    [trimmed_ref],
                    |r| r.get(0),
                )
                .unwrap_or(false);
            if exists {
                trimmed_ref.to_string()
            } else {
                return Err(format!("Recherche-Aufgabe '{}' nicht gefunden.", trimmed_ref));
            }
        }
    };

    let (person_id, existing_notes): (String, Option<String>) = conn
        .query_row(
            "SELECT person_id, notes FROM research_tasks WHERE id = ?1",
            [&real_task_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Recherche-Aufgabe '{}' nicht gefunden.", trimmed_ref))?;

    let now = Utc::now();
    let marker = format!("[KI-Entwurf / {}]", profile_name.trim());
    let entry_block = format!("{} {}\n{}", marker, now.format("%Y-%m-%d"), trimmed_advice);
    let combined = match existing_notes.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(prev) => format!("{}\n\n{}", prev, entry_block),
        None => entry_block,
    };
    let updated_at = now.to_rfc3339();

    conn.execute(
        "UPDATE research_tasks SET notes = ?1, updated_at = ?2 WHERE id = ?3",
        params![combined, updated_at, real_task_id],
    )
    .map_err(|e| format!("Recherche-Hinweis konnte nicht gespeichert werden: {}", e))?;

    let task_token = get_or_create_mcp_token(conn, "task", &real_task_id)?;
    let person_token = get_or_create_mcp_token(conn, "person", &person_id)?;

    Ok(ScopedResult {
        data: TaskAdviceResultDto {
            task_token,
            person_token,
            updated_at,
            marker,
        },
        records_returned: 1,
        redacted_living_count: 0,
        redacted_resn_count: 0,
    })
}

/// UC-3 Read-Only (Tier 2): Biologisch-chronologische Plausibilitätsprüfung
/// ausschließlich über `p`-/`f`-Tokens (ohne Klarnamen oder exakte Daten).
pub fn quality_scan_plausibility(
    conn: &Connection,
    current_year: i32,
    severity_filter: Option<&str>,
    code_filter: Option<&str>,
    limit: usize,
) -> Result<ScopedResult<PlausibilityReportDto>, String> {
    let persons = get_all_persons_internal(conn)?;
    let by_id: HashMap<&str, &Person> = persons.iter().map(|p| (p.id.as_str(), p)).collect();
    let classes: HashMap<&str, PrivacyClassification> = persons
        .iter()
        .map(|p| (p.id.as_str(), classify_person_privacy(p, current_year)))
        .collect();

    let mut redacted_living = 0usize;
    let mut redacted_resn = 0usize;
    for cls in classes.values() {
        match cls {
            PrivacyClassification::ProtectedResn => redacted_resn += 1,
            PrivacyClassification::ProtectedLivingOrUnknown => redacted_living += 1,
            PrivacyClassification::HistoricallyPublic => {}
        }
    }

    let mut raw_issues: Vec<PlausibilityIssueDto> = Vec::new();
    let mut counts_by_code: BTreeMap<String, usize> = BTreeMap::new();
    let mut counts_by_severity: BTreeMap<String, usize> = BTreeMap::new();

    let mut push_issue = |code: &str,
                          severity: &str,
                          p_tok: String,
                          rel_tok: Option<String>,
                          fam_tok: Option<String>,
                          delta: Option<i32>| {
        *counts_by_code.entry(code.to_string()).or_insert(0) += 1;
        *counts_by_severity.entry(severity.to_string()).or_insert(0) += 1;
        raw_issues.push(PlausibilityIssueDto {
            code: code.to_string(),
            severity: severity.to_string(),
            person_token: p_tok,
            related_person_token: rel_tok,
            family_token: fam_tok,
            delta_years: delta,
        });
    };

    // Familien-Einschränkungen laden
    let mut fam_restrictions: HashMap<String, Option<String>> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare("SELECT id, restriction FROM families") {
        if let Ok(rows) =
            stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)))
        {
            for row in rows.flatten() {
                fam_restrictions.insert(row.0, row.1);
            }
        }
    }

    // 1. Personen-Prüfungen
    for p in &persons {
        if classes[p.id.as_str()] == PrivacyClassification::ProtectedResn {
            // Keine Datums-/Alters-Seitenkanäle über RESN-Personen offenlegen
            continue;
        }
        let p_tok = get_or_create_mcp_token(conn, "person", &p.id)?;
        let birth_y = parse_plausibility_year(p.birth_date.as_deref());
        let death_y = parse_plausibility_year(p.death_date.as_deref());

        if let (Some(by), Some(dy)) = (birth_y, death_y) {
            if dy < by {
                push_issue("DEATH_BEFORE_BIRTH", "error", p_tok.clone(), None, None, Some(dy - by));
            } else if dy - by > 115 {
                push_issue("IMPLAUSIBLE_LIFESPAN", "warning", p_tok.clone(), None, None, Some(dy - by));
            }
        }

        // Eltern-Kind-Prüfungen
        if let Some(child_by) = birth_y {
            for parent_id in &p.parent_ids {
                if classes.get(parent_id.as_str()).copied() == Some(PrivacyClassification::ProtectedResn) {
                    continue;
                }
                let Some(parent) = by_id.get(parent_id.as_str()).copied() else {
                    continue;
                };
                let parent_tok = get_or_create_mcp_token(conn, "person", parent_id)?;
                if let Some(parent_by) = parse_plausibility_year(parent.birth_date.as_deref()) {
                    let age = child_by - parent_by;
                    if age < 14 {
                        push_issue(
                            "PARENT_TOO_YOUNG",
                            "error",
                            p_tok.clone(),
                            Some(parent_tok.clone()),
                            None,
                            Some(age),
                        );
                    } else {
                        let is_mother = parent
                            .sex
                            .as_deref()
                            .map(|s| s.eq_ignore_ascii_case("F"))
                            .unwrap_or(false);
                        let max_age = if is_mother { 65 } else { 80 };
                        if age > max_age {
                            push_issue(
                                "PARENT_TOO_OLD",
                                "warning",
                                p_tok.clone(),
                                Some(parent_tok.clone()),
                                None,
                                Some(age),
                            );
                        }
                    }
                }
                if let Some(parent_dy) = parse_plausibility_year(parent.death_date.as_deref()) {
                    let is_mother = parent
                        .sex
                        .as_deref()
                        .map(|s| s.eq_ignore_ascii_case("F"))
                        .unwrap_or(false);
                    if is_mother && child_by > parent_dy {
                        push_issue(
                            "CHILD_AFTER_MOTHER_DEATH",
                            "error",
                            p_tok.clone(),
                            Some(parent_tok),
                            None,
                            Some(child_by - parent_dy),
                        );
                    } else if !is_mother && child_by > parent_dy + 1 {
                        push_issue(
                            "CHILD_AFTER_FATHER_DEATH",
                            "error",
                            p_tok.clone(),
                            Some(parent_tok),
                            None,
                            Some(child_by - parent_dy),
                        );
                    }
                }
            }
        }

        // Ehe vor Geburt (dedupliziert über family_id)
        for sp in &p.spouses {
            let fam_key = sp.family_id.as_deref().unwrap_or(&sp.id);
            if let Some(fid) = sp.family_id.as_ref() {
                if has_privacy_restriction(fam_restrictions.get(fid).and_then(|o| o.as_deref())) {
                    continue;
                }
            }
            if let (Some(by), Some(my)) = (birth_y, parse_plausibility_year(sp.date.as_deref())) {
                if my < by {
                    let fam_tok = get_or_create_mcp_token(conn, "family", fam_key)?;
                    push_issue(
                        "MARRIAGE_BEFORE_BIRTH",
                        "error",
                        p_tok.clone(),
                        None,
                        Some(fam_tok),
                        Some(my - by),
                    );
                }
            }
        }
    }

    // 2. Große Geschwisterabstände (> 25 Jahre) pro Familie
    let mut fam_children: HashMap<String, Vec<String>> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare("SELECT family_id, child_id FROM parent_child") {
        if let Ok(rows) =
            stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        {
            for (fid, cid) in rows.flatten() {
                fam_children.entry(fid).or_default().push(cid);
            }
        }
    }
    for (fid, cids) in fam_children {
        if has_privacy_restriction(fam_restrictions.get(&fid).and_then(|o| o.as_deref())) {
            continue;
        }
        let mut birth_years = Vec::new();
        for cid in &cids {
            if classes.get(cid.as_str()).copied() == Some(PrivacyClassification::ProtectedResn) {
                continue;
            }
            if let Some(child) = by_id.get(cid.as_str()).copied() {
                if let Some(by) = parse_plausibility_year(child.birth_date.as_deref()) {
                    birth_years.push((by, cid.as_str()));
                }
            }
        }
        if birth_years.len() >= 2 {
            birth_years.sort_by_key(|(y, _)| *y);
            let min_item = birth_years.first().unwrap();
            let max_item = birth_years.last().unwrap();
            let gap = max_item.0 - min_item.0;
            if gap > 25 {
                let fam_tok = get_or_create_mcp_token(conn, "family", &fid)?;
                let c_min_tok = get_or_create_mcp_token(conn, "person", min_item.1)?;
                let c_max_tok = get_or_create_mcp_token(conn, "person", max_item.1)?;
                push_issue(
                    "LARGE_SIBLING_GAP",
                    "info",
                    c_min_tok,
                    Some(c_max_tok),
                    Some(fam_tok),
                    Some(gap),
                );
            }
        }
    }

    // 3. GEDCOM-7 `NO`-Aussagen prüfen
    if let Ok(mut stmt) = conn.prepare(
        "SELECT owner_id, restriction FROM events WHERE owner_type = 'INDI' AND event_kind = 'non_event'",
    ) {
        if let Ok(rows) =
            stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)))
        {
            for (oid, ev_resn) in rows.flatten() {
                if has_privacy_restriction(ev_resn.as_deref())
                    || classes.get(oid.as_str()).copied() == Some(PrivacyClassification::ProtectedResn)
                {
                    continue;
                }
                let p_tok = get_or_create_mcp_token(conn, "person", &oid)?;
                push_issue("NO_STATEMENT_REVIEW", "info", p_tok, None, None, None);
            }
        }
    }

    let effective_limit = limit.clamp(1, 1000);
    let filtered: Vec<PlausibilityIssueDto> = raw_issues
        .into_iter()
        .filter(|item| {
            if let Some(sev) = severity_filter.map(str::trim).filter(|s| !s.is_empty()) {
                if !item.severity.eq_ignore_ascii_case(sev) {
                    return false;
                }
            }
            if let Some(code) = code_filter.map(str::trim).filter(|s| !s.is_empty()) {
                if !item.code.eq_ignore_ascii_case(code) {
                    return false;
                }
            }
            true
        })
        .take(effective_limit)
        .collect();

    let total_issues = filtered.len();
    Ok(ScopedResult {
        data: PlausibilityReportDto {
            tier: McpAccessTier::Tier2PseudonymizedDomain.as_str().to_string(),
            total_issues,
            counts_by_code,
            counts_by_severity,
            issues: filtered,
        },
        records_returned: total_issues,
        redacted_living_count: redacted_living,
        redacted_resn_count: redacted_resn,
    })
}

fn resolve_person_ref(
    conn: &Connection,
    by_id: &HashMap<&str, &Person>,
    person_ref: &str,
) -> Result<String, String> {
    let trimmed = person_ref.trim();
    if trimmed.is_empty() {
        return Err("Personen-Token darf nicht leer sein.".to_string());
    }
    if let Some(real_id) = resolve_mcp_token(conn, "person", trimmed)? {
        if by_id.contains_key(real_id.as_str()) {
            return Ok(real_id);
        }
    }
    if by_id.contains_key(trimmed) {
        return Ok(trimmed.to_string());
    }
    Err(format!("Person '{}' nicht gefunden.", trimmed))
}

/// UC-3 Read-Only (Tier 2): Kürzester Verwandtschaftspfad (BFS) zwischen zwei
/// Personen-Tokens inklusive Kantenrollen und Generationenversatz.
pub fn graph_find_kinship_path(
    conn: &Connection,
    from_ref: &str,
    to_ref: &str,
    max_hops: usize,
) -> Result<ScopedResult<KinshipPathDto>, String> {
    let persons = get_all_persons_internal(conn)?;
    let by_id: HashMap<&str, &Person> = persons.iter().map(|p| (p.id.as_str(), p)).collect();

    let start_id = resolve_person_ref(conn, &by_id, from_ref)?;
    let goal_id = resolve_person_ref(conn, &by_id, to_ref)?;
    let from_token = get_or_create_mcp_token(conn, "person", &start_id)?;
    let to_token = get_or_create_mcp_token(conn, "person", &goal_id)?;

    if start_id == goal_id {
        return Ok(ScopedResult {
            data: KinshipPathDto {
                tier: McpAccessTier::Tier2PseudonymizedDomain.as_str().to_string(),
                found: true,
                from_token,
                to_token,
                step_count: 0,
                net_generation_offset: 0,
                steps: Vec::new(),
            },
            records_returned: 1,
            redacted_living_count: 0,
            redacted_resn_count: 0,
        });
    }

    // Adjazenzliste: (nachbar_id, kantenrolle, delta_generation)
    let mut adj: HashMap<&str, Vec<(&str, &'static str, i32)>> = HashMap::new();
    for p in &persons {
        let entry = adj.entry(p.id.as_str()).or_default();
        for pid in &p.parent_ids {
            if let Some(parent) = by_id.get(pid.as_str()).copied() {
                let role = match parent.sex.as_deref() {
                    Some("M") | Some("m") => "father",
                    Some("F") | Some("f") => "mother",
                    _ => "parent",
                };
                entry.push((parent.id.as_str(), role, 1));
            }
        }
        for cid in &p.children_ids {
            if let Some(child) = by_id.get(cid.as_str()).copied() {
                entry.push((child.id.as_str(), "child", -1));
            }
        }
        for sp in &p.spouses {
            if let Some(spouse) = by_id.get(sp.id.as_str()).copied() {
                entry.push((spouse.id.as_str(), "spouse", 0));
            }
        }
    }

    let hop_limit = max_hops.clamp(1, 50);
    let mut visited: HashSet<&str> = HashSet::new();
    let mut prev: HashMap<&str, (&str, &'static str, i32)> = HashMap::new();
    let mut queue: VecDeque<(&str, usize)> = VecDeque::new();

    visited.insert(start_id.as_str());
    queue.push_back((start_id.as_str(), 0));
    let mut found = false;

    while let Some((curr, depth)) = queue.pop_front() {
        if depth >= hop_limit {
            continue;
        }
        if let Some(neighbors) = adj.get(curr) {
            for &(next, role, dgen) in neighbors {
                if visited.insert(next) {
                    prev.insert(next, (curr, role, dgen));
                    if next == goal_id.as_str() {
                        found = true;
                        break;
                    }
                    queue.push_back((next, depth + 1));
                }
            }
        }
        if found {
            break;
        }
    }

    if !found {
        return Ok(ScopedResult {
            data: KinshipPathDto {
                tier: McpAccessTier::Tier2PseudonymizedDomain.as_str().to_string(),
                found: false,
                from_token,
                to_token,
                step_count: 0,
                net_generation_offset: 0,
                steps: Vec::new(),
            },
            records_returned: 0,
            redacted_living_count: 0,
            redacted_resn_count: 0,
        });
    }

    let mut rev_steps = Vec::new();
    let mut cursor = goal_id.as_str();
    while cursor != start_id.as_str() {
        let &(parent_cursor, role, dgen) = &prev[cursor];
        let f_tok = get_or_create_mcp_token(conn, "person", parent_cursor)?;
        let t_tok = get_or_create_mcp_token(conn, "person", cursor)?;
        rev_steps.push(KinshipStepDto {
            from_token: f_tok,
            to_token: t_tok,
            edge_role: role.to_string(),
            delta_generation: dgen,
        });
        cursor = parent_cursor;
    }
    rev_steps.reverse();

    let net_gen: i32 = rev_steps.iter().map(|s| s.delta_generation).sum();
    let step_count = rev_steps.len();

    Ok(ScopedResult {
        data: KinshipPathDto {
            tier: McpAccessTier::Tier2PseudonymizedDomain.as_str().to_string(),
            found: true,
            from_token,
            to_token,
            step_count,
            net_generation_offset: net_gen,
            steps: rev_steps,
        },
        records_returned: step_count,
        redacted_living_count: 0,
        redacted_resn_count: 0,
    })
}

// ============================================================================
// Unit- & Zero-PII-Canary-Tests (Stufe 3)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_in_memory_database;

    fn seed_analytics_db() -> Connection {
        let conn = init_in_memory_database().unwrap();
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, restriction, json_data)
            VALUES
                -- Historischer Vater (Hauptbaum)
                ('I_GF', 'I_GF', 'SecretGrandfather', 'CanaryMain', 'M',
                 '01 JAN 1840', 'Hofstraße 9, Münster, Deutschland', '05 MAY 1905', 'Münster, Deutschland', NULL,
                 '{\"NOTE\": \"CANARY_NOTE_GF\"}'),
                -- Historische Mutter (mit Tod vor Geburt des Kindes!)
                ('I_GM', 'I_GM', 'SecretGrandmother', 'CanaryMain', 'F',
                 '02 FEB 1845', 'Münster, Deutschland', '01 JAN 1870', 'Münster, Deutschland', NULL,
                 '{}'),
                -- Kind geboren 1875 (nach Tod der Mutter 1870!)
                ('I_CHILD', 'I_CHILD', 'SecretChild', 'CanaryMain', 'M',
                 '12 MAR 1875', 'Münster, Deutschland', '10 APR 1940', 'Berlin, Deutschland', NULL,
                 '{}'),
                -- Zweites Kind 1905 (Geschwisterlücke 30 J. > 25 J.!)
                ('I_CHILD2', 'I_CHILD2', 'SecretChildTwo', 'CanaryMain', 'F',
                 '04 JUN 1905', 'Berlin, Deutschland', '09 SEP 1980', 'Berlin, Deutschland', NULL,
                 '{}'),
                -- Lebende Person mit RESN PRIVACY
                ('I_RESN', 'I_RESN', 'SecretResnFirst', 'CanaryResn', 'F',
                 '15 MAY 1992', 'Geheimweg 4, Hamburg, Deutschland', NULL, NULL, 'PRIVACY',
                 '{\"NOTE\": \"CANARY_RESN_NOTE\"}'),
                -- Isolierter Zweig (zwei Personen ohne Kante zum Hauptbaum, ähnlicher Nachname/Zeitraum)
                ('I_ISO_1', 'I_ISO_1', 'SecretIslandAlpha', 'CanaryMain', 'M',
                 '01 JAN 1842', 'Münster, Deutschland', '01 JAN 1900', 'Münster, Deutschland', NULL,
                 '{}'),
                ('I_ISO_2', 'I_ISO_2', 'SecretIslandBeta', 'CanaryMain', 'F',
                 '02 FEB 1868', 'Münster, Deutschland', '03 MAR 1930', 'Münster, Deutschland', NULL,
                 '{}');

            INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, marriage_place, is_divorced, json_data)
            VALUES
                ('F_MAIN', 'F_MAIN', 'I_GF', 'I_GM', '10 MAY 1835', 'Münster, Deutschland', 0, '{}'),
                ('F_ISO', 'F_ISO', 'I_ISO_1', NULL, NULL, NULL, 0, '{}');

            INSERT INTO parent_child (family_id, child_id)
            VALUES ('F_MAIN', 'I_CHILD'),
                   ('F_MAIN', 'I_CHILD2'),
                   ('F_ISO', 'I_ISO_2');

            INSERT INTO research_tasks (id, person_id, gap_type, context_json, status, priority_score, notes, created_at, updated_at)
            VALUES
                ('TASK_1', 'I_CHILD', 'MISSING_MARRIAGE', '{}', 'open', 85, 'Human private note CANARY_TASK_NOTE', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
                ('TASK_RESN', 'I_RESN', 'MISSING_DEATH', '{}', 'open', 50, 'RESN note CANARY_RESN_TASK', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
            ",
        )
        .unwrap();
        conn
    }

    #[test]
    fn test_stage3_zero_pii_canaries_across_all_tools() {
        let conn = seed_analytics_db();
        let forbidden = [
            "SecretGrandfather",
            "SecretGrandmother",
            "SecretChild",
            "SecretResnFirst",
            "SecretIslandAlpha",
            "SecretIslandBeta",
            "CanaryMain",
            "CanaryResn",
            "Hofstraße 9",
            "Geheimweg 4",
            "CANARY_NOTE_GF",
            "CANARY_RESN_NOTE",
            "CANARY_TASK_NOTE",
            "CANARY_RESN_TASK",
            "15 MAY 1992",
            "12 MAR 1875",
        ];

        let overview = tree_get_anonymized_overview(&conn, McpAccessTier::Tier1AnonymizedAnalytics, 2026).unwrap();
        let overview_json = serde_json::to_string(&overview.data).unwrap();
        for s in forbidden {
            assert!(!overview_json.contains(s), "overview leaked: {}", s);
        }

        let gaps = research_list_gaps(&conn, 2026, None, None, 50).unwrap();
        let gaps_json = serde_json::to_string(&gaps.data).unwrap();
        for s in forbidden {
            assert!(!gaps_json.contains(s), "gaps leaked: {}", s);
        }
        assert_eq!(gaps.data.total_count, 2);
        assert_eq!(gaps.redacted_resn_count, 1);

        let islands = research_list_islands(&conn, 2026, None, 50).unwrap();
        let islands_json = serde_json::to_string(&islands.data).unwrap();
        for s in forbidden {
            assert!(!islands_json.contains(s), "islands leaked: {}", s);
        }
        assert!(islands.data.isolated_branches_count >= 1);

        let plaus = quality_scan_plausibility(&conn, 2026, None, None, 100).unwrap();
        let plaus_json = serde_json::to_string(&plaus.data).unwrap();
        for s in forbidden {
            assert!(!plaus_json.contains(s), "plausibility leaked: {}", s);
        }
        assert!(plaus.data.counts_by_code.contains_key("CHILD_AFTER_MOTHER_DEATH"));
        assert!(plaus.data.counts_by_code.contains_key("MARRIAGE_BEFORE_BIRTH"));
        assert!(plaus.data.counts_by_code.contains_key("LARGE_SIBLING_GAP"));

        let c1_tok = get_or_create_mcp_token(&conn, "person", "I_CHILD").unwrap();
        let c2_tok = get_or_create_mcp_token(&conn, "person", "I_CHILD2").unwrap();
        let path = graph_find_kinship_path(&conn, &c1_tok, &c2_tok, 10).unwrap();
        let path_json = serde_json::to_string(&path.data).unwrap();
        for s in forbidden {
            assert!(!path_json.contains(s), "kinship path leaked: {}", s);
        }
        assert!(path.data.found);
        assert_eq!(path.data.step_count, 2);
        assert_eq!(path.data.net_generation_offset, 0);
    }

    #[test]
    fn test_research_add_task_advice_appends_with_marker_and_preserves_existing() {
        let conn = seed_analytics_db();
        let t1_tok = get_or_create_mcp_token(&conn, "task", "TASK_1").unwrap();
        let res = research_add_task_advice(
            &conn,
            "Claude Desktop",
            &t1_tok,
            "Kirchenbuch Münster St. Lamberti 1898-1905 prüfen.",
        )
        .unwrap();
        assert_eq!(res.data.task_token, t1_tok);
        assert!(res.data.marker.contains("[KI-Entwurf / Claude Desktop]"));

        let stored: String = conn
            .query_row("SELECT notes FROM research_tasks WHERE id = 'TASK_1'", [], |r| r.get(0))
            .unwrap();
        assert!(stored.contains("Human private note CANARY_TASK_NOTE"));
        assert!(stored.contains("[KI-Entwurf / Claude Desktop]"));
        assert!(stored.contains("Kirchenbuch Münster St. Lamberti 1898-1905 prüfen."));
    }
}
