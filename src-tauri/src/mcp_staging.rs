//! Stufe 4: Human-in-the-Loop Staging-Korb (`ai_staging_proposals`) & `ai_draft`-Provenienz.
//!
//! Kerndaten (`individuals`, `families`, `events`, `parent_child`) sind über MCP niemals
//! direkt beschreibbar. Sämtliche Extraktions-, Korrektur-, Dubletten- und Chronik-Vorschläge
//! landen ausschließlich mit `status = 'pending'` und `provenance_flag = 'ai_draft'` im
//! Staging-Korb und können erst nach expliziter Nutzer-Freigabe (inkl. harter
//! `RESN: LOCKED`-Prüfung und `CHAN`-Aktualisierung) atomar übernommen werden.

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::current_gedcom_chan;
use crate::db::get_next_individual_id;
use crate::gedcom_date;
use crate::mcp_data_layer::{resolve_mcp_token, McpAccessTier};

const ALLOWED_PERSON_FIX_FIELDS: &[&str] = &[
    "given_name",
    "surname",
    "sex",
    "birth_date",
    "birth_place",
    "death_date",
    "death_place",
];

const ALLOWED_FAMILY_FIX_FIELDS: &[&str] = &["marriage_date", "marriage_place"];

/// Prüft, ob ein `RESN`-Wert eine harte Bearbeitungssperre (`LOCKED`) enthält.
pub fn has_locked_restriction(restriction: Option<&str>) -> bool {
    let Some(raw) = restriction else {
        return false;
    };
    raw.split(|c: char| c == ',' || c.is_whitespace())
        .any(|part| part.trim().eq_ignore_ascii_case("LOCKED"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiStagingProposalDto {
    pub id: String,
    pub proposal_kind: String, // "extracted_records" | "anomaly_fix" | "duplicate_pair" | "chronicle_draft"
    pub client_profile_name: String,
    pub tier_used: String,
    pub provenance_flag: String, // immer "ai_draft"
    pub target_real_id: Option<String>,
    pub title: String,
    pub rationale: String,
    pub payload_json: String,
    pub status: String, // "pending" | "accepted" | "rejected"
    pub created_at: String,
    pub reviewed_at: Option<String>,
    /// Vom Server bei Abruf angereicherte Sperr-Warnung (`RESN: LOCKED`).
    #[serde(default)]
    pub target_is_locked: bool,
    /// Optionaler aktueller Wert des Zielfelds (für Feld-Diff in der Review-UI).
    #[serde(default)]
    pub current_snapshot_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposalQueuedDto {
    pub id: String,
    pub proposal_kind: String,
    pub provenance_flag: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposalAcceptResultDto {
    pub id: String,
    pub status: String,
    pub applied_entity_ids: Vec<String>,
    pub reviewed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedPersonDelta {
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub sex: Option<String>,
    pub birth_date: Option<String>,
    pub birth_place: Option<String>,
    pub death_date: Option<String>,
    pub death_place: Option<String>,
    #[serde(default)]
    pub source_note: Option<String>,
}

fn insert_proposal(
    conn: &Connection,
    proposal_kind: &str,
    client_profile_name: &str,
    tier_used: McpAccessTier,
    target_real_id: Option<&str>,
    title: &str,
    rationale: &str,
    payload_json: &str,
) -> Result<ProposalQueuedDto, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO ai_staging_proposals (
            id, proposal_kind, client_profile_name, tier_used, provenance_flag,
            target_real_id, title, rationale, payload_json, status, created_at
         ) VALUES (?1, ?2, ?3, ?4, 'ai_draft', ?5, ?6, ?7, ?8, 'pending', ?9)",
        params![
            id,
            proposal_kind,
            client_profile_name,
            tier_used.as_str(),
            target_real_id,
            title.trim(),
            rationale.trim(),
            payload_json,
            now
        ],
    )
    .map_err(|e| format!("Staging-Vorschlag konnte nicht gespeichert werden: {}", e))?;

    Ok(ProposalQueuedDto {
        id,
        proposal_kind: proposal_kind.to_string(),
        provenance_flag: "ai_draft".to_string(),
        status: "pending".to_string(),
        created_at: now,
    })
}

/// UC-5: Legt extrahierte Personendatensätze (z. B. aus Kirchenbuch-Transkriptionen)
/// ausschließlich als `ai_draft` im Staging-Korb ab.
pub fn propose_extracted_records(
    conn: &Connection,
    client_profile_name: &str,
    tier_used: McpAccessTier,
    title: &str,
    rationale: &str,
    records_json: &str,
) -> Result<ProposalQueuedDto, String> {
    let parsed: Vec<ExtractedPersonDelta> = serde_json::from_str(records_json)
        .map_err(|e| format!("Ungültiges records_json-Schema: {}", e))?;
    if parsed.is_empty() {
        return Err("records_json muss mindestens einen Datensatz enthalten.".to_string());
    }
    if parsed.len() > 100 {
        return Err("Maximal 100 Datensätze pro Staging-Vorschlag erlaubt.".to_string());
    }
    let normalized_payload = serde_json::to_string(&json!({ "records": parsed }))
        .map_err(|e| e.to_string())?;
    let effective_title = if title.trim().is_empty() {
        format!("Transkriptions-Extrakt ({} Einträge)", parsed.len())
    } else {
        title.trim().to_string()
    };

    insert_proposal(
        conn,
        "extracted_records",
        client_profile_name,
        tier_used,
        None,
        &effective_title,
        rationale,
        &normalized_payload,
    )
}

/// UC-3: Legt einen Feldkorrektur-Vorschlag für ein Personen- oder Familien-Token ab.
pub fn propose_anomaly_fix(
    conn: &Connection,
    client_profile_name: &str,
    tier_used: McpAccessTier,
    target_token: &str,
    field_name: &str,
    proposed_value: &str,
    rationale: &str,
) -> Result<ProposalQueuedDto, String> {
    let trimmed_tok = target_token.trim();
    let trimmed_field = field_name.trim();
    if trimmed_tok.is_empty() {
        return Err("Parameter 'target_token' fehlt.".to_string());
    }

    let (entity_kind, real_id) = if ALLOWED_FAMILY_FIX_FIELDS.contains(&trimmed_field) {
        let rid = resolve_mcp_token(conn, "family", trimmed_tok)?
            .or_else(|| {
                let exists: bool = conn
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM families WHERE id = ?1)",
                        [trimmed_tok],
                        |r| r.get(0),
                    )
                    .unwrap_or(false);
                exists.then(|| trimmed_tok.to_string())
            })
            .ok_or_else(|| format!("Familie '{}' nicht gefunden.", trimmed_tok))?;
        ("family", rid)
    } else if ALLOWED_PERSON_FIX_FIELDS.contains(&trimmed_field) {
        let rid = resolve_mcp_token(conn, "person", trimmed_tok)?
            .or_else(|| {
                let exists: bool = conn
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM individuals WHERE id = ?1)",
                        [trimmed_tok],
                        |r| r.get(0),
                    )
                    .unwrap_or(false);
                exists.then(|| trimmed_tok.to_string())
            })
            .ok_or_else(|| format!("Person '{}' nicht gefunden.", trimmed_tok))?;
        ("person", rid)
    } else {
        return Err(format!(
            "Feld '{}' ist für anomaly_fix nicht zugelassen.",
            trimmed_field
        ));
    };

    let payload = json!({
        "entity_kind": entity_kind,
        "target_token": trimmed_tok,
        "field": trimmed_field,
        "proposed_value": proposed_value.trim(),
    });
    let title = format!("Korrekturvorschlag: {} ({})", trimmed_field, trimmed_tok);

    insert_proposal(
        conn,
        "anomaly_fix",
        client_profile_name,
        tier_used,
        Some(&real_id),
        &title,
        rationale,
        &payload.to_string(),
    )
}

/// UC-3: Meldet ein Dubletten-Kandidatenpaar für den Personen-Merge-Dialog.
pub fn propose_duplicate_pair(
    conn: &Connection,
    client_profile_name: &str,
    tier_used: McpAccessTier,
    person_a_token: &str,
    person_b_token: &str,
    confidence_score: u32,
    rationale: &str,
) -> Result<ProposalQueuedDto, String> {
    let resolve = |tok: &str| -> Result<String, String> {
        let t = tok.trim();
        resolve_mcp_token(conn, "person", t)?
            .or_else(|| {
                let exists: bool = conn
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM individuals WHERE id = ?1)",
                        [t],
                        |r| r.get(0),
                    )
                    .unwrap_or(false);
                exists.then(|| t.to_string())
            })
            .ok_or_else(|| format!("Person '{}' nicht gefunden.", t))
    };

    let real_a = resolve(person_a_token)?;
    let real_b = resolve(person_b_token)?;
    if real_a == real_b {
        return Err("Dubletten-Kandidaten müssen zwei unterschiedliche Personen sein.".to_string());
    }

    let score = confidence_score.min(100);
    let payload = json!({
        "person_a_token": person_a_token.trim(),
        "person_b_token": person_b_token.trim(),
        "person_a_id": real_a,
        "person_b_id": real_b,
        "confidence_score": score,
    });
    let title = format!(
        "Dubletten-Kandidat: {} ↔ {} ({}%)",
        person_a_token.trim(),
        person_b_token.trim(),
        score
    );

    insert_proposal(
        conn,
        "duplicate_pair",
        client_profile_name,
        tier_used,
        Some(&real_a),
        &title,
        rationale,
        &payload.to_string(),
    )
}

/// Legt einen Chronik-/LaTeX-Kapitelentwurf (Stufe 5 UC-4) als `ai_draft` ab.
pub fn propose_chronicle_draft(
    conn: &Connection,
    client_profile_name: &str,
    tier_used: McpAccessTier,
    branch_id: Option<&str>,
    title: &str,
    format: &str,
    content: &str,
    rationale: &str,
) -> Result<ProposalQueuedDto, String> {
    if content.trim().is_empty() {
        return Err("Kapitelentwurf darf nicht leer sein.".to_string());
    }
    let payload = json!({
        "branch_id": branch_id,
        "format": format,
        "content": content,
    });
    insert_proposal(
        conn,
        "chronicle_draft",
        client_profile_name,
        tier_used,
        branch_id,
        title,
        rationale,
        &payload.to_string(),
    )
}

pub fn count_pending_proposals(conn: &Connection) -> Result<usize, String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM ai_staging_proposals WHERE status = 'pending'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    Ok(count.max(0) as usize)
}

fn inspect_target_lock_and_snapshot(
    conn: &Connection,
    proposal_kind: &str,
    target_real_id: Option<&str>,
    payload_json: &str,
) -> (bool, Option<String>) {
    if proposal_kind != "anomaly_fix" {
        return (false, None);
    }
    let Some(real_id) = target_real_id else {
        return (false, None);
    };
    let Ok(payload) = serde_json::from_str::<Value>(payload_json) else {
        return (false, None);
    };
    let entity_kind = payload
        .get("entity_kind")
        .and_then(|v| v.as_str())
        .unwrap_or("person");
    let field = payload.get("field").and_then(|v| v.as_str()).unwrap_or("");

    if entity_kind == "family" {
        let row: Option<(Option<String>, Option<String>, Option<String>)> = conn
            .query_row(
                "SELECT marriage_date, marriage_place, restriction FROM families WHERE id = ?1",
                [real_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .ok()
            .flatten();
        if let Some((md, mp, resn)) = row {
            let locked = has_locked_restriction(resn.as_deref());
            let current = match field {
                "marriage_date" => md,
                "marriage_place" => mp,
                _ => None,
            };
            let snap = json!({ "current_value": current, "restriction": resn });
            return (locked, Some(snap.to_string()));
        }
    } else {
        let row: Option<(
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        )> = conn
            .query_row(
                "SELECT given_name, surname, sex, birth_date, birth_place, death_date, death_place, restriction
                 FROM individuals WHERE id = ?1",
                [real_id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                    ))
                },
            )
            .optional()
            .ok()
            .flatten();
        if let Some((gn, sn, sex, bd, bp, dd, dp, resn)) = row {
            let locked = has_locked_restriction(resn.as_deref());
            let current = match field {
                "given_name" => gn,
                "surname" => sn,
                "sex" => sex,
                "birth_date" => bd,
                "birth_place" => bp,
                "death_date" => dd,
                "death_place" => dp,
                _ => None,
            };
            let snap = json!({ "current_value": current, "restriction": resn });
            return (locked, Some(snap.to_string()));
        }
    }

    (false, None)
}

/// Listet Staging-Vorschläge (optional nach Status und/oder Client-Profil gefiltert).
pub fn list_proposals(
    conn: &Connection,
    status_filter: Option<&str>,
    client_profile_filter: Option<&str>,
    limit: Option<usize>,
) -> Result<Vec<AiStagingProposalDto>, String> {
    let mut sql = String::from(
        "SELECT id, proposal_kind, client_profile_name, tier_used, provenance_flag,
                target_real_id, title, rationale, payload_json, status, created_at, reviewed_at
         FROM ai_staging_proposals
         WHERE 1=1",
    );
    let mut param_vals: Vec<String> = Vec::new();
    if let Some(st) = status_filter.map(str::trim).filter(|s| !s.is_empty()) {
        param_vals.push(st.to_string());
        sql.push_str(&format!(" AND status = ?{}", param_vals.len()));
    }
    if let Some(cp) = client_profile_filter.map(str::trim).filter(|s| !s.is_empty()) {
        param_vals.push(cp.to_string());
        sql.push_str(&format!(" AND client_profile_name = ?{}", param_vals.len()));
    }
    sql.push_str(" ORDER BY created_at DESC, id DESC");
    let eff_limit = limit.unwrap_or(100).clamp(1, 500);
    sql.push_str(&format!(" LIMIT {}", eff_limit));

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<AiStagingProposalDto> {
        Ok(AiStagingProposalDto {
            id: r.get(0)?,
            proposal_kind: r.get(1)?,
            client_profile_name: r.get(2)?,
            tier_used: r.get(3)?,
            provenance_flag: r.get(4)?,
            target_real_id: r.get(5)?,
            title: r.get(6)?,
            rationale: r.get(7)?,
            payload_json: r.get(8)?,
            status: r.get(9)?,
            created_at: r.get(10)?,
            reviewed_at: r.get(11)?,
            target_is_locked: false,
            current_snapshot_json: None,
        })
    };

    let mut items = match param_vals.len() {
        0 => stmt.query_map([], map_row),
        1 => stmt.query_map([&param_vals[0]], map_row),
        _ => stmt.query_map([&param_vals[0], &param_vals[1]], map_row),
    }
    .map_err(|e| e.to_string())?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())?;

    for item in &mut items {
        let (locked, snap) = inspect_target_lock_and_snapshot(
            conn,
            &item.proposal_kind,
            item.target_real_id.as_deref(),
            &item.payload_json,
        );
        item.target_is_locked = locked;
        item.current_snapshot_json = snap;
    }

    Ok(items)
}

/// Übernimmt einen geprüften Vorschlag atomar in die Kerndatenbank.
/// Blockiert hart bei `RESN: LOCKED` und aktualisiert automatisch `CHAN`.
pub fn accept_proposal(
    conn: &mut Connection,
    proposal_id: &str,
) -> Result<ProposalAcceptResultDto, String> {
    let (proposal_kind, target_real_id, payload_json, status): (
        String,
        Option<String>,
        String,
        String,
    ) = conn
        .query_row(
            "SELECT proposal_kind, target_real_id, payload_json, status
             FROM ai_staging_proposals WHERE id = ?1",
            [proposal_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Staging-Vorschlag '{}' nicht gefunden.", proposal_id))?;

    if status != "pending" {
        return Err(format!(
            "Vorschlag '{}' wurde bereits bearbeitet (Status: '{}').",
            proposal_id, status
        ));
    }

    let now = Utc::now().to_rfc3339();
    let mut applied_ids: Vec<String> = Vec::new();
    let chan_val = current_gedcom_chan();

    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    match proposal_kind.as_str() {
        "anomaly_fix" => {
            let real_id = target_real_id
                .ok_or_else(|| "Ziel-ID für anomaly_fix fehlt.".to_string())?;
            let payload: Value = serde_json::from_str(&payload_json)
                .map_err(|e| format!("Ungültiges Payload-JSON: {}", e))?;
            let entity_kind = payload
                .get("entity_kind")
                .and_then(|v| v.as_str())
                .unwrap_or("person");
            let field = payload
                .get("field")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Zielfeld fehlt.".to_string())?;
            let raw_val = payload
                .get("proposed_value")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();

            if entity_kind == "family" {
                if !ALLOWED_FAMILY_FIX_FIELDS.contains(&field) {
                    return Err(format!("Nicht erlaubtes Familienfeld '{}'.", field));
                }
                let (restriction, json_str): (Option<String>, String) = tx
                    .query_row(
                        "SELECT restriction, json_data FROM families WHERE id = ?1",
                        [&real_id],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .map_err(|e| e.to_string())?;
                if has_locked_restriction(restriction.as_deref()) {
                    return Err(format!(
                        "Übernahme blockiert: Familie '{}' ist mit RESN: LOCKED geschützt.",
                        real_id
                    ));
                }
                let final_val = if field == "marriage_date" {
                    gedcom_date::normalize_date_for_storage(Some(raw_val))
                } else if raw_val.is_empty() {
                    None
                } else {
                    Some(raw_val.to_string())
                };
                let mut extra: Value =
                    serde_json::from_str(&json_str).unwrap_or_else(|_| json!({}));
                if let Some(obj) = extra.as_object_mut() {
                    obj.insert("CHAN".to_string(), chan_val.clone());
                }
                let col = match field {
                    "marriage_date" => "marriage_date",
                    "marriage_place" => "marriage_place",
                    _ => unreachable!(),
                };
                tx.execute(
                    &format!("UPDATE families SET {} = ?1, json_data = ?2 WHERE id = ?3", col),
                    params![final_val, extra.to_string(), real_id],
                )
                .map_err(|e| e.to_string())?;
                applied_ids.push(real_id);
            } else {
                if !ALLOWED_PERSON_FIX_FIELDS.contains(&field) {
                    return Err(format!("Nicht erlaubtes Personenfeld '{}'.", field));
                }
                let (restriction, json_str): (Option<String>, String) = tx
                    .query_row(
                        "SELECT restriction, json_data FROM individuals WHERE id = ?1",
                        [&real_id],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .map_err(|e| e.to_string())?;
                if has_locked_restriction(restriction.as_deref()) {
                    return Err(format!(
                        "Übernahme blockiert: Person '{}' ist mit RESN: LOCKED geschützt.",
                        real_id
                    ));
                }
                let final_val = if field == "birth_date" || field == "death_date" {
                    gedcom_date::normalize_date_for_storage(Some(raw_val))
                } else if raw_val.is_empty() {
                    None
                } else {
                    Some(raw_val.to_string())
                };
                let mut extra: Value =
                    serde_json::from_str(&json_str).unwrap_or_else(|_| json!({}));
                if let Some(obj) = extra.as_object_mut() {
                    obj.insert("CHAN".to_string(), chan_val.clone());
                }
                let col = match field {
                    "given_name" => "given_name",
                    "surname" => "surname",
                    "sex" => "sex",
                    "birth_date" => "birth_date",
                    "birth_place" => "birth_place",
                    "death_date" => "death_date",
                    "death_place" => "death_place",
                    _ => unreachable!(),
                };
                tx.execute(
                    &format!("UPDATE individuals SET {} = ?1, json_data = ?2 WHERE id = ?3", col),
                    params![final_val, extra.to_string(), real_id],
                )
                .map_err(|e| e.to_string())?;
                applied_ids.push(real_id);
            }
        }
        "extracted_records" => {
            let wrapper: Value = serde_json::from_str(&payload_json)
                .map_err(|e| format!("Ungültiges Payload-JSON: {}", e))?;
            let records: Vec<ExtractedPersonDelta> = wrapper
                .get("records")
                .cloned()
                .ok_or_else(|| "Feld 'records' fehlt.".to_string())
                .and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))?;

            for rec in records {
                let new_id = get_next_individual_id(&tx)?;
                let xref = format!("@{}@", new_id);
                let mut extra = json!({ "CHAN": chan_val.clone() });
                if let Some(note) = rec.source_note.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                    extra.as_object_mut().unwrap().insert("NOTE".to_string(), json!(note));
                }
                let bdate = gedcom_date::normalize_date_for_storage(rec.birth_date.as_deref());
                let ddate = gedcom_date::normalize_date_for_storage(rec.death_date.as_deref());
                tx.execute(
                    "INSERT INTO individuals (
                        id, xref_id, given_name, surname, sex,
                        birth_date, birth_place, death_date, death_place, json_data
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        new_id,
                        xref,
                        rec.given_name,
                        rec.surname,
                        rec.sex,
                        bdate,
                        rec.birth_place,
                        ddate,
                        rec.death_place,
                        extra.to_string()
                    ],
                )
                .map_err(|e| e.to_string())?;
                applied_ids.push(new_id);
            }
        }
        "duplicate_pair" | "chronicle_draft" => {
            // Merge / Kapiteldatei werden bewusst manuell vom Nutzer abgeschlossen.
        }
        other => {
            return Err(format!("Unbekannter proposal_kind '{}'.", other));
        }
    }

    tx.execute(
        "UPDATE ai_staging_proposals SET status = 'accepted', reviewed_at = ?1 WHERE id = ?2",
        params![now, proposal_id],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;

    Ok(ProposalAcceptResultDto {
        id: proposal_id.to_string(),
        status: "accepted".to_string(),
        applied_entity_ids: applied_ids,
        reviewed_at: now,
    })
}

/// Verwirft einen Staging-Vorschlag, ohne Kerndaten zu berühren.
pub fn reject_proposal(conn: &Connection, proposal_id: &str) -> Result<String, String> {
    let now = Utc::now().to_rfc3339();
    let changed = conn
        .execute(
            "UPDATE ai_staging_proposals SET status = 'rejected', reviewed_at = ?1
             WHERE id = ?2 AND status = 'pending'",
            params![now, proposal_id],
        )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err(format!(
            "Offener Staging-Vorschlag '{}' nicht gefunden.",
            proposal_id
        ));
    }
    Ok(now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_in_memory_database;
    use crate::mcp_data_layer::get_or_create_mcp_token;

    #[test]
    fn test_staging_proposals_never_touch_core_and_enforce_resn_locked() {
        let mut conn = init_in_memory_database().unwrap();
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, restriction, json_data)
            VALUES
                ('I1', '@I1@', 'Johann', 'Weber', 'M', '1840', NULL, '{}'),
                ('I2', '@I2@', 'Gesperrt', 'Weber', 'F', '1845', 'LOCKED', '{}');
            ",
        )
        .unwrap();

        let p1 = get_or_create_mcp_token(&conn, "person", "I1").unwrap();
        let p2 = get_or_create_mcp_token(&conn, "person", "I2").unwrap();

        // 1. Korrekturvorschlag für entsperrte Person -> Kerndaten bleiben bis zur Abnahme unverändert!
        let fix_ok = propose_anomaly_fix(
            &conn,
            "Claude Desktop",
            McpAccessTier::Tier2PseudonymizedDomain,
            &p1,
            "birth_date",
            "12.03.1840",
            "Kirchenbucheintrag bestätigt",
        )
        .unwrap();
        assert_eq!(fix_ok.provenance_flag, "ai_draft");
        assert_eq!(fix_ok.status, "pending");

        let before: String = conn
            .query_row("SELECT birth_date FROM individuals WHERE id = 'I1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(before, "1840", "Kerndaten dürfen durch MCP-Vorschlag nicht geändert werden");

        // 2. Korrekturvorschlag für RESN: LOCKED -> Übernahme muss hart blockiert werden!
        let fix_locked = propose_anomaly_fix(
            &conn,
            "Claude Desktop",
            McpAccessTier::Tier2PseudonymizedDomain,
            &p2,
            "birth_date",
            "01.01.1846",
            "Test Locked",
        )
        .unwrap();
        let listed = list_proposals(&conn, Some("pending"), None, None).unwrap();
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().find(|i| i.id == fix_locked.id).unwrap().target_is_locked);
        assert!(accept_proposal(&mut conn, &fix_locked.id).is_err());

        let locked_date: String = conn
            .query_row("SELECT birth_date FROM individuals WHERE id = 'I2'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(locked_date, "1845");

        // 3. Manuelle Übernahme des entsperrten Vorschlags normalisiert Datum + setzt CHAN!
        let accepted = accept_proposal(&mut conn, &fix_ok.id).unwrap();
        assert_eq!(accepted.status, "accepted");
        let (after_date, after_json): (String, String) = conn
            .query_row(
                "SELECT birth_date, json_data FROM individuals WHERE id = 'I1'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(after_date, "12 MAR 1840");
        assert!(after_json.contains("\"CHAN\""));

        // 4. Transkriptions-Extrakt -> erst nach Accept neue Person in DB
        let ext = propose_extracted_records(
            &conn,
            "Ollama Local",
            McpAccessTier::Tier3FullLocal,
            "Kirchenbuch 1872",
            "Taufeintrag",
            r#"[{"given_name":"Karl","surname":"Weber","sex":"M","birth_date":"04.05.1872","birth_place":"Münster"}]"#,
        )
        .unwrap();
        let count_before: i64 = conn
            .query_row("SELECT COUNT(*) FROM individuals", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count_before, 2);
        let ext_acc = accept_proposal(&mut conn, &ext.id).unwrap();
        assert_eq!(ext_acc.applied_entity_ids.len(), 1);
        let count_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM individuals", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count_after, 3);

        // 5. Verwerfen berührt Kerndaten nicht
        let dup = propose_duplicate_pair(
            &conn,
            "Claude Desktop",
            McpAccessTier::Tier2PseudonymizedDomain,
            &p1,
            &p2,
            82,
            "Ähnlicher Zeitraum",
        )
        .unwrap();
        reject_proposal(&conn, &dup.id).unwrap();
        assert_eq!(count_pending_proposals(&conn).unwrap(), 1); // nur fix_locked noch pending
    }
}
