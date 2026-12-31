//! Stufe 4: Human-in-the-Loop Staging-Korb (`ai_staging_proposals`) & `ai_draft`-Provenienz.
//!
//! Kerndaten (`individuals`, `families`, `events`, `parent_child`) sind über MCP niemals
//! direkt beschreibbar. Sämtliche Extraktions-, Korrektur-, Dubletten- und Chronik-Vorschläge
//! landen ausschließlich mit `status = 'pending'` und `provenance_flag = 'ai_draft'` im
//! Staging-Korb und können erst nach expliziter Nutzer-Freigabe (inkl. harter
//! `RESN: LOCKED`-Prüfung und `CHAN`-Aktualisierung) atomar übernommen werden.

use base64::Engine as _;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;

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
    if proposal_kind.starts_with("guest_") {
        let Some(real_id) = target_real_id else {
            return (false, None);
        };
        let row: Option<(
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
        )> = conn
            .query_row(
                "SELECT given_name, surname, sex, birth_date, birth_place, death_date, death_place, restriction, json_data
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
                        r.get(8)?,
                    ))
                },
            )
            .optional()
            .ok()
            .flatten();
        if let Some((gn, sn, sex, bd, bp, dd, dp, resn, json_str)) = row {
            let locked = has_locked_restriction(resn.as_deref());
            let extra: Value = serde_json::from_str(&json_str).unwrap_or_else(|_| json!({}));
            let read_sub = |tag: &str, sub: &str| -> Option<String> {
                match extra.get(tag) {
                    Some(Value::String(s)) if sub == "_val" => Some(s.clone()),
                    Some(Value::Object(m)) => m.get(sub).and_then(|v| v.as_str()).map(|s| s.to_string()),
                    _ => None,
                }
            };
            let snap = json!({
                "given_name": gn,
                "surname": sn,
                "sex": sex,
                "birth_date": bd,
                "birth_place": bp,
                "death_date": dd,
                "death_place": dp,
                "baptism_date": read_sub("CHR", "DATE"),
                "baptism_place": read_sub("CHR", "PLAC"),
                "occupation": read_sub("OCCU", "_val"),
                "residence": read_sub("RESI", "_val").or_else(|| read_sub("RESI", "PLAC")),
                "notes": read_sub("NOTE", "_val"),
                "restriction": resn,
            });
            return (locked, Some(snap.to_string()));
        }
        return (false, None);
    }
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
        "guest_person_update" => {
            let real_id = target_real_id
                .ok_or_else(|| "Ziel-ID für guest_person_update fehlt.".to_string())?;
            let ticket: GuestTicketDto = serde_json::from_str(&payload_json)
                .map_err(|e| format!("Ungültiges Guest-Ticket-JSON: {}", e))?;
            apply_guest_person_update(&tx, &real_id, &ticket, &chan_val)?;
            applied_ids.push(real_id);
        }
        "guest_spouse_update" => {
            let real_id = target_real_id
                .ok_or_else(|| "Ziel-ID für guest_spouse_update fehlt.".to_string())?;
            let ticket: GuestTicketDto = serde_json::from_str(&payload_json)
                .map_err(|e| format!("Ungültiges Guest-Ticket-JSON: {}", e))?;
            let ids = apply_guest_spouse_update(&tx, &real_id, &ticket, &chan_val)?;
            applied_ids.extend(ids);
        }
        "guest_child_add" => {
            let real_id = target_real_id
                .ok_or_else(|| "Ziel-ID für guest_child_add fehlt.".to_string())?;
            let ticket: GuestTicketDto = serde_json::from_str(&payload_json)
                .map_err(|e| format!("Ungültiges Guest-Ticket-JSON: {}", e))?;
            let child_id = apply_guest_child_add(&tx, &real_id, &ticket, &chan_val)?;
            applied_ids.push(child_id);
        }
        "guest_parents_add" => {
            let real_id = target_real_id
                .ok_or_else(|| "Ziel-ID für guest_parents_add fehlt.".to_string())?;
            let ticket: GuestTicketDto = serde_json::from_str(&payload_json)
                .map_err(|e| format!("Ungültiges Guest-Ticket-JSON: {}", e))?;
            let ids = apply_guest_parents_add(&tx, &real_id, &ticket, &chan_val)?;
            applied_ids.extend(ids);
        }
        "guest_note" => {
            let ticket: GuestTicketDto = serde_json::from_str(&payload_json)
                .map_err(|e| format!("Ungültiges Guest-Ticket-JSON: {}", e))?;
            if let Some(real_id) = target_real_id {
                apply_guest_note(&tx, &real_id, &ticket, &chan_val)?;
                applied_ids.push(real_id);
            }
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

pub const LGPATCH_MAGIC: &str = "LGPATCH1";
pub const LGPATCH_BEGIN: &str = "--- LGPATCH1-BEGIN ---";
pub const LGPATCH_END: &str = "--- LGPATCH1-END ---";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuestTicketFieldChange {
    #[serde(default)]
    pub old: Option<String>,
    #[serde(default)]
    pub next: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuestTicketDto {
    pub ticket_id: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub tree_id: String,
    #[serde(default)]
    pub export_date_iso: String,
    #[serde(default)]
    pub target_person_id: Option<String>,
    pub target_henry_code: String,
    pub target_display_name: String,
    #[serde(default)]
    pub target_snapshot_hash: String,
    pub kind: String,
    #[serde(default)]
    pub changes: HashMap<String, GuestTicketFieldChange>,
    #[serde(default)]
    pub new_entity: Option<HashMap<String, String>>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub sender_name: Option<String>,
    #[serde(default)]
    pub sender_contact: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuestPatchBundleDto {
    pub magic: String,
    pub version: u32,
    #[serde(default)]
    pub tree_id: String,
    #[serde(default)]
    pub exported_at: String,
    pub tickets: Vec<GuestTicketDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuestPatchImportResultDto {
    pub imported_count: usize,
    pub duplicate_count: usize,
    pub invalid_count: usize,
    pub imported_ids: Vec<String>,
}

fn decode_base64_flexible(raw: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(&cleaned)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(&cleaned))
        .or_else(|_| base64::engine::general_purpose::STANDARD.decode(&cleaned))
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(&cleaned))
        .map_err(|e| format!("Ungültige Base64-Kodierung: {}", e))
}

pub fn parse_guest_tickets_from_input(raw: &str) -> Result<(Vec<GuestTicketDto>, usize), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Eingabe ist leer.".to_string());
    }

    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        if let Ok(bundle) = serde_json::from_str::<GuestPatchBundleDto>(trimmed) {
            if bundle.magic == LGPATCH_MAGIC {
                return Ok((bundle.tickets, 0));
            }
        }
        if let Ok(single) = serde_json::from_str::<GuestTicketDto>(trimmed) {
            return Ok((vec![single], 0));
        }
        if let Ok(list) = serde_json::from_str::<Vec<GuestTicketDto>>(trimmed) {
            return Ok((list, 0));
        }
    }

    let mut tickets = Vec::new();
    let mut invalid = 0usize;
    let mut rest = trimmed;
    while let Some(b_idx) = rest.find(LGPATCH_BEGIN) {
        let after_begin = &rest[b_idx + LGPATCH_BEGIN.len()..];
        let Some(e_idx) = after_begin.find(LGPATCH_END) else {
            invalid += 1;
            break;
        };
        let encoded = &after_begin[..e_idx];
        rest = &after_begin[e_idx + LGPATCH_END.len()..];
        match decode_base64_flexible(encoded)
            .and_then(|bytes| String::from_utf8(bytes).map_err(|e| e.to_string()))
            .and_then(|s| serde_json::from_str::<GuestTicketDto>(&s).map_err(|e| e.to_string()))
        {
            Ok(tk) => tickets.push(tk),
            Err(_) => invalid += 1,
        }
    }

    if tickets.is_empty() && invalid == 0 {
        return Err("Keine gültigen .lgpatch-Daten oder LGPATCH1-Blöcke gefunden.".to_string());
    }
    Ok((tickets, invalid))
}

fn resolve_person_id_in_db(conn: &Connection, candidate: Option<&str>) -> Option<String> {
    let raw = candidate?.trim();
    if raw.is_empty() {
        return None;
    }
    let stripped = raw.trim_matches('@');
    for try_id in [raw, stripped, &format!("@{}@", stripped)] {
        let found: Option<String> = conn
            .query_row("SELECT id FROM individuals WHERE id = ?1", [try_id], |r| r.get(0))
            .optional()
            .ok()
            .flatten();
        if found.is_some() {
            return found;
        }
    }
    None
}

fn get_next_family_id(conn: &Connection) -> Result<String, String> {
    let mut stmt = conn
        .prepare("SELECT id FROM families")
        .map_err(|e| e.to_string())?;
    let mut max_num: u64 = 0;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    for row in rows.flatten() {
        let cleaned = row.trim().trim_matches('@');
        if let Some(rest) = cleaned.strip_prefix('F').or_else(|| cleaned.strip_prefix('f')) {
            if let Ok(n) = rest.parse::<u64>() {
                if n > max_num {
                    max_num = n;
                }
            }
        }
    }
    let mut next = max_num + 1;
    loop {
        let cand = format!("F{}", next);
        let exists: bool = conn
            .query_row("SELECT EXISTS(SELECT 1 FROM families WHERE id = ?1)", [&cand], |r| r.get(0))
            .unwrap_or(false);
        if !exists {
            return Ok(cand);
        }
        next += 1;
    }
}

fn set_json_sub(obj: &mut serde_json::Map<String, Value>, tag: &str, sub: &str, val: &str) {
    let trimmed = val.trim();
    if sub == "_val" {
        if trimmed.is_empty() {
            obj.remove(tag);
        } else {
            obj.insert(tag.to_string(), json!(trimmed));
        }
        return;
    }
    let entry = obj.entry(tag.to_string()).or_insert_with(|| json!({}));
    if !entry.is_object() {
        *entry = json!({});
    }
    if let Some(m) = entry.as_object_mut() {
        if trimmed.is_empty() {
            m.remove(sub);
        } else {
            m.insert(sub.to_string(), json!(trimmed));
        }
    }
}

fn ensure_person_unlocked(tx: &Connection, person_id: &str) -> Result<String, String> {
    let (restriction, json_str): (Option<String>, String) = tx
        .query_row(
            "SELECT restriction, json_data FROM individuals WHERE id = ?1",
            [person_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| format!("Person '{}' nicht gefunden: {}", person_id, e))?;
    if has_locked_restriction(restriction.as_deref()) {
        return Err(format!(
            "Übernahme blockiert: Person '{}' ist mit RESN: LOCKED geschützt.",
            person_id
        ));
    }
    Ok(json_str)
}

fn split_display_name(full: &str) -> (Option<String>, Option<String>) {
    let parts: Vec<&str> = full.split_whitespace().collect();
    if parts.is_empty() {
        return (None, None);
    }
    if parts.len() == 1 {
        return (Some(parts[0].to_string()), None);
    }
    let last = parts.last().unwrap().to_string();
    let given = parts[..parts.len() - 1].join(" ");
    (Some(given), Some(last))
}

fn apply_guest_person_update(
    tx: &Connection,
    person_id: &str,
    ticket: &GuestTicketDto,
    chan_val: &Value,
) -> Result<(), String> {
    let json_str = ensure_person_unlocked(tx, person_id)?;
    let mut extra: Value = serde_json::from_str(&json_str).unwrap_or_else(|_| json!({}));
    let obj = extra.as_object_mut().ok_or("json_data ist kein Objekt")?;

    for (field, ch) in &ticket.changes {
        let val = ch.next.trim();
        match field.as_str() {
            "given_name" | "surname" | "sex" | "birth_place" | "death_place" => {
                let db_val = if val.is_empty() { None } else { Some(val.to_string()) };
                tx.execute(
                    &format!("UPDATE individuals SET {} = ?1 WHERE id = ?2", field),
                    params![db_val, person_id],
                )
                .map_err(|e| e.to_string())?;
            }
            "birth_date" | "death_date" => {
                let norm = gedcom_date::normalize_date_for_storage(Some(val));
                tx.execute(
                    &format!("UPDATE individuals SET {} = ?1 WHERE id = ?2", field),
                    params![norm, person_id],
                )
                .map_err(|e| e.to_string())?;
            }
            "baptism_date" => set_json_sub(obj, "CHR", "DATE", val),
            "baptism_place" => set_json_sub(obj, "CHR", "PLAC", val),
            "occupation" => set_json_sub(obj, "OCCU", "_val", val),
            "residence" => set_json_sub(obj, "RESI", "_val", val),
            "notes" => set_json_sub(obj, "NOTE", "_val", val),
            _ => {}
        }
    }
    obj.insert("CHAN".to_string(), chan_val.clone());
    tx.execute(
        "UPDATE individuals SET json_data = ?1 WHERE id = ?2",
        params![extra.to_string(), person_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn apply_guest_spouse_update(
    tx: &Connection,
    target_id: &str,
    ticket: &GuestTicketDto,
    chan_val: &Value,
) -> Result<Vec<String>, String> {
    let _ = ensure_person_unlocked(tx, target_id)?;
    let mut applied = Vec::new();
    let new_ent = ticket.new_entity.as_ref();

    let existing_sp_id = new_ent
        .and_then(|m| m.get("spouse_person_id"))
        .and_then(|id| resolve_person_id_in_db(tx, Some(id.as_str())));

    if let Some(sp_id) = existing_sp_id {
        let sp_json = ensure_person_unlocked(tx, &sp_id)?;
        let mut sp_extra: Value = serde_json::from_str(&sp_json).unwrap_or_else(|_| json!({}));
        let sp_obj = sp_extra.as_object_mut().ok_or("json_data ist kein Objekt")?;

        let fam_row: Option<(String, Option<String>, String)> = tx
            .query_row(
                "SELECT id, restriction, json_data FROM families
                 WHERE (husband_id = ?1 AND wife_id = ?2) OR (husband_id = ?2 AND wife_id = ?1)
                 LIMIT 1",
                params![target_id, sp_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        let (fam_id, fam_json) = if let Some((fid, fresn, fj)) = fam_row {
            if has_locked_restriction(fresn.as_deref()) {
                return Err(format!(
                    "Übernahme blockiert: Familie '{}' ist mit RESN: LOCKED geschützt.",
                    fid
                ));
            }
            (Some(fid), fj)
        } else {
            (None, "{}".to_string())
        };
        let mut fam_extra: Value = serde_json::from_str(&fam_json).unwrap_or_else(|_| json!({}));

        for (field, ch) in &ticket.changes {
            let val = ch.next.trim();
            match field.as_str() {
                "birth_date" | "death_date" => {
                    let norm = gedcom_date::normalize_date_for_storage(Some(val));
                    tx.execute(
                        &format!("UPDATE individuals SET {} = ?1 WHERE id = ?2", field),
                        params![norm, sp_id],
                    )
                    .map_err(|e| e.to_string())?;
                }
                "birth_place" | "death_place" => {
                    let db_val = if val.is_empty() { None } else { Some(val.to_string()) };
                    tx.execute(
                        &format!("UPDATE individuals SET {} = ?1 WHERE id = ?2", field),
                        params![db_val, sp_id],
                    )
                    .map_err(|e| e.to_string())?;
                }
                "marriage_date" | "divorce_date" => {
                    if let Some(fid) = &fam_id {
                        let norm = gedcom_date::normalize_date_for_storage(Some(val));
                        tx.execute(
                            &format!("UPDATE families SET {} = ?1 WHERE id = ?2", field),
                            params![norm, fid],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
                "marriage_place" => {
                    if let Some(fid) = &fam_id {
                        let db_val = if val.is_empty() { None } else { Some(val.to_string()) };
                        tx.execute(
                            "UPDATE families SET marriage_place = ?1 WHERE id = ?2",
                            params![db_val, fid],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
                _ => {}
            }
        }
        sp_obj.insert("CHAN".to_string(), chan_val.clone());
        tx.execute(
            "UPDATE individuals SET json_data = ?1 WHERE id = ?2",
            params![sp_extra.to_string(), sp_id],
        )
        .map_err(|e| e.to_string())?;
        if let Some(fid) = fam_id {
            if let Some(fo) = fam_extra.as_object_mut() {
                fo.insert("CHAN".to_string(), chan_val.clone());
            }
            tx.execute(
                "UPDATE families SET json_data = ?1 WHERE id = ?2",
                params![fam_extra.to_string(), fid],
            )
            .map_err(|e| e.to_string())?;
            applied.push(fid);
        }
        applied.push(sp_id);
        return Ok(applied);
    }

    let sp_name = new_ent
        .and_then(|m| m.get("spouse_name"))
        .map(String::as_str)
        .unwrap_or("Unbekannt");
    let (given, surname) = split_display_name(sp_name);
    let sp_id = get_next_individual_id(tx)?;
    let sp_xref = format!("@{}@", sp_id);
    let bdate = gedcom_date::normalize_date_for_storage(
        new_ent.and_then(|m| m.get("birth_date")).map(String::as_str),
    );
    let ddate = gedcom_date::normalize_date_for_storage(
        new_ent.and_then(|m| m.get("death_date")).map(String::as_str),
    );
    let mut sp_extra = json!({ "CHAN": chan_val.clone() });
    if let Some(note) = ticket.note.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        sp_extra.as_object_mut().unwrap().insert("NOTE".to_string(), json!(note));
    }
    tx.execute(
        "INSERT INTO individuals (id, xref_id, given_name, surname, birth_date, birth_place, death_date, death_place, json_data)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            sp_id,
            sp_xref,
            given,
            surname,
            bdate,
            new_ent.and_then(|m| m.get("birth_place")),
            ddate,
            new_ent.and_then(|m| m.get("death_place")),
            sp_extra.to_string()
        ],
    )
    .map_err(|e| e.to_string())?;

    let fam_id = get_next_family_id(tx)?;
    let fam_xref = format!("@{}@", fam_id);
    let mdate = gedcom_date::normalize_date_for_storage(
        new_ent.and_then(|m| m.get("marriage_date")).map(String::as_str),
    );
    let fam_extra = json!({ "CHAN": chan_val.clone() });
    tx.execute(
        "INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, marriage_place, is_divorced, json_data)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)",
        params![
            fam_id,
            fam_xref,
            target_id,
            sp_id,
            mdate,
            new_ent.and_then(|m| m.get("marriage_place")),
            fam_extra.to_string()
        ],
    )
    .map_err(|e| e.to_string())?;
    applied.push(sp_id);
    applied.push(fam_id);
    Ok(applied)
}

fn apply_guest_child_add(
    tx: &Connection,
    parent_id: &str,
    ticket: &GuestTicketDto,
    chan_val: &Value,
) -> Result<String, String> {
    let _ = ensure_person_unlocked(tx, parent_id)?;
    let new_ent = ticket.new_entity.as_ref();
    let child_id = get_next_individual_id(tx)?;
    let child_xref = format!("@{}@", child_id);
    let mut extra = json!({ "CHAN": chan_val.clone() });
    if let Some(note) = ticket.note.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        extra.as_object_mut().unwrap().insert("NOTE".to_string(), json!(note));
    }
    let bdate = gedcom_date::normalize_date_for_storage(
        new_ent.and_then(|m| m.get("birth_date")).map(String::as_str),
    );
    tx.execute(
        "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, json_data)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            child_id,
            child_xref,
            new_ent.and_then(|m| m.get("given_name")),
            new_ent.and_then(|m| m.get("surname")),
            new_ent.and_then(|m| m.get("sex")),
            bdate,
            new_ent.and_then(|m| m.get("birth_place")),
            extra.to_string()
        ],
    )
    .map_err(|e| e.to_string())?;

    let existing_fam: Option<String> = tx
        .query_row(
            "SELECT id FROM families WHERE husband_id = ?1 OR wife_id = ?1 LIMIT 1",
            [parent_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;

    let fam_id = match existing_fam {
        Some(fid) => fid,
        None => {
            let fid = get_next_family_id(tx)?;
            let fxref = format!("@{}@", fid);
            let psex: Option<String> = tx
                .query_row("SELECT sex FROM individuals WHERE id = ?1", [parent_id], |r| r.get(0))
                .optional()
                .ok()
                .flatten()
                .flatten();
            let (h_id, w_id) = if psex.as_deref() == Some("F") {
                (None, Some(parent_id))
            } else {
                (Some(parent_id), None)
            };
            tx.execute(
                "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data)
                 VALUES (?1, ?2, ?3, ?4, 0, ?5)",
                params![fid, fxref, h_id, w_id, json!({ "CHAN": chan_val.clone() }).to_string()],
            )
            .map_err(|e| e.to_string())?;
            fid
        }
    };

    tx.execute(
        "INSERT OR IGNORE INTO parent_child (family_id, child_id) VALUES (?1, ?2)",
        params![fam_id, child_id],
    )
    .map_err(|e| e.to_string())?;

    Ok(child_id)
}

fn apply_guest_parents_add(
    tx: &Connection,
    child_id: &str,
    ticket: &GuestTicketDto,
    chan_val: &Value,
) -> Result<Vec<String>, String> {
    let _ = ensure_person_unlocked(tx, child_id)?;
    let Some(new_ent) = ticket.new_entity.as_ref() else {
        return Err("Eltern-Daten fehlen im Ticket.".to_string());
    };
    let mut created = Vec::new();
    let get_ne = |k: &str| -> Option<&str> {
        new_ent.get(k).map(String::as_str).map(str::trim).filter(|s| !s.is_empty())
    };

    let has_father = get_ne("father_first_name").is_some() || get_ne("father_last_name").is_some();
    let has_mother = get_ne("mother_first_name").is_some() || get_ne("mother_last_name").is_some();
    if !has_father && !has_mother {
        return Err("Mindestens Vater oder Mutter muss angegeben werden.".to_string());
    }

    let father_id = if has_father {
        let id = get_next_individual_id(tx)?;
        let xref = format!("@{}@", id);
        let bdate = gedcom_date::normalize_date_for_storage(get_ne("father_birth_date"));
        let ddate = gedcom_date::normalize_date_for_storage(get_ne("father_death_date"));
        tx.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, json_data)
             VALUES (?1, ?2, ?3, ?4, 'M', ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                xref,
                get_ne("father_first_name"),
                get_ne("father_last_name"),
                bdate,
                get_ne("father_birth_place"),
                ddate,
                get_ne("father_death_place"),
                json!({ "CHAN": chan_val.clone() }).to_string()
            ],
        )
        .map_err(|e| e.to_string())?;
        created.push(id.clone());
        Some(id)
    } else {
        None
    };

    let mother_id = if has_mother {
        let id = get_next_individual_id(tx)?;
        let xref = format!("@{}@", id);
        let bdate = gedcom_date::normalize_date_for_storage(get_ne("mother_birth_date"));
        let ddate = gedcom_date::normalize_date_for_storage(get_ne("mother_death_date"));
        tx.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, json_data)
             VALUES (?1, ?2, ?3, ?4, 'F', ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                xref,
                get_ne("mother_first_name"),
                get_ne("mother_last_name"),
                bdate,
                get_ne("mother_birth_place"),
                ddate,
                get_ne("mother_death_place"),
                json!({ "CHAN": chan_val.clone() }).to_string()
            ],
        )
        .map_err(|e| e.to_string())?;
        created.push(id.clone());
        Some(id)
    } else {
        None
    };

    let fam_id = get_next_family_id(tx)?;
    let fam_xref = format!("@{}@", fam_id);
    let mdate = gedcom_date::normalize_date_for_storage(get_ne("marriage_date"));
    let mut fam_extra = json!({ "CHAN": chan_val.clone() });
    if let Some(note) = ticket.note.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        fam_extra.as_object_mut().unwrap().insert("NOTE".to_string(), json!(note));
    }
    tx.execute(
        "INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, marriage_place, is_divorced, json_data)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)",
        params![
            fam_id,
            fam_xref,
            father_id,
            mother_id,
            mdate,
            get_ne("marriage_place"),
            fam_extra.to_string()
        ],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT OR IGNORE INTO parent_child (family_id, child_id) VALUES (?1, ?2)",
        params![fam_id, child_id],
    )
    .map_err(|e| e.to_string())?;
    created.push(fam_id);
    Ok(created)
}

fn apply_guest_note(
    tx: &Connection,
    person_id: &str,
    ticket: &GuestTicketDto,
    chan_val: &Value,
) -> Result<(), String> {
    let json_str = ensure_person_unlocked(tx, person_id)?;
    let note_add = ticket.note.as_deref().map(str::trim).unwrap_or("");
    if note_add.is_empty() {
        return Ok(());
    }
    let mut extra: Value = serde_json::from_str(&json_str).unwrap_or_else(|_| json!({}));
    let obj = extra.as_object_mut().ok_or("json_data ist kein Objekt")?;
    let existing = obj.get("NOTE").and_then(|v| v.as_str()).unwrap_or("").trim();
    let merged = if existing.is_empty() {
        note_add.to_string()
    } else {
        format!("{}\n{}", existing, note_add)
    };
    obj.insert("NOTE".to_string(), json!(merged));
    obj.insert("CHAN".to_string(), chan_val.clone());
    tx.execute(
        "UPDATE individuals SET json_data = ?1 WHERE id = ?2",
        params![extra.to_string(), person_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn import_guest_patch_input(
    conn: &Connection,
    raw_input: &str,
) -> Result<GuestPatchImportResultDto, String> {
    let (tickets, invalid_count) = parse_guest_tickets_from_input(raw_input)?;
    let mut imported_count = 0usize;
    let mut duplicate_count = 0usize;
    let mut imported_ids = Vec::new();
    let now = Utc::now().to_rfc3339();

    for tk in tickets {
        let proposal_id = format!("ticket_{}", tk.ticket_id.trim());
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM ai_staging_proposals WHERE id = ?1)",
                [&proposal_id],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if exists {
            duplicate_count += 1;
            continue;
        }

        let proposal_kind = match tk.kind.as_str() {
            "person" => "guest_person_update",
            "spouse" => "guest_spouse_update",
            "child" => "guest_child_add",
            "parents_gap" => "guest_parents_add",
            "note" => "guest_note",
            _ => continue,
        };

        let target_real_id = resolve_person_id_in_db(conn, tk.target_person_id.as_deref());
        let sender_label = tk
            .sender_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(if tk.source == "kiosk_local" { "Kiosk" } else { "Gast" });
        let tier_label = if tk.source == "kiosk_local" {
            "kiosk_local"
        } else {
            "pwa_mobile"
        };
        let kind_title = match tk.kind.as_str() {
            "person" => "Personendaten",
            "spouse" => "Partner / Ehe",
            "child" => "Kind ergänzen",
            "parents_gap" => "Eltern / Lücke",
            _ => "Notiz",
        };
        let title = format!("[{}] {} — {}", tk.target_henry_code, tk.target_display_name, kind_title);
        let rationale = tk
            .note
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("")
            .to_string();
        let payload_json = serde_json::to_string(&tk).map_err(|e| e.to_string())?;

        conn.execute(
            "INSERT INTO ai_staging_proposals (
                id, proposal_kind, client_profile_name, tier_used, provenance_flag,
                target_real_id, title, rationale, payload_json, status, created_at
             ) VALUES (?1, ?2, ?3, ?4, 'guest_ticket', ?5, ?6, ?7, ?8, 'pending', ?9)",
            params![
                proposal_id,
                proposal_kind,
                sender_label,
                tier_label,
                target_real_id,
                title,
                rationale,
                payload_json,
                now
            ],
        )
        .map_err(|e| format!("Gäste-Ticket konnte nicht gespeichert werden: {}", e))?;

        imported_count += 1;
        imported_ids.push(proposal_id);
    }

    Ok(GuestPatchImportResultDto {
        imported_count,
        duplicate_count,
        invalid_count,
        imported_ids,
    })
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

    #[test]
    fn test_guest_patch_import_dedup_and_whatsapp_blocks() {
        let conn = init_in_memory_database().unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
             VALUES ('I1', '@I1@', 'Anna', 'Test', 'F', '{}')",
            [],
        )
        .unwrap();

        let tk = GuestTicketDto {
            ticket_id: "uuid-123".to_string(),
            created_at: "2026-09-12T10:00:00Z".to_string(),
            source: "pwa_mobile".to_string(),
            tree_id: "lg_1".to_string(),
            export_date_iso: "2026-09-01".to_string(),
            target_person_id: Some("@I1@".to_string()),
            target_henry_code: "1".to_string(),
            target_display_name: "Anna Test".to_string(),
            target_snapshot_hash: "abcd1234".to_string(),
            kind: "person".to_string(),
            changes: HashMap::from([(
                "birth_place".to_string(),
                GuestTicketFieldChange {
                    old: None,
                    next: "Münster".to_string(),
                },
            )]),
            new_entity: None,
            note: Some("Aus Kirchenbuch".to_string()),
            sender_name: Some("Onkel Karl".to_string()),
            sender_contact: None,
        };
        let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(serde_json::to_string(&tk).unwrap());
        let pasted = format!(
            "Hallo! Hier meine Änderung:\n{}\n{}\n{}\nDanke!",
            LGPATCH_BEGIN, encoded, LGPATCH_END
        );

        let res1 = import_guest_patch_input(&conn, &pasted).unwrap();
        assert_eq!(res1.imported_count, 1);
        assert_eq!(res1.duplicate_count, 0);

        let res2 = import_guest_patch_input(&conn, &pasted).unwrap();
        assert_eq!(res2.imported_count, 0);
        assert_eq!(res2.duplicate_count, 1);
    }

    #[test]
    fn test_guest_ticket_accept_all_five_kinds_and_resn_locked() {
        let mut conn = init_in_memory_database().unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
             VALUES ('I1', '@I1@', 'Johann', 'Ahnherr', 'M', '{}')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, restriction, json_data)
             VALUES ('I2', '@I2@', 'Gesperrt', 'Test', 'F', 'LOCKED', '{}')",
            [],
        )
        .unwrap();

        let bundle = GuestPatchBundleDto {
            magic: LGPATCH_MAGIC.to_string(),
            version: 1,
            tree_id: "lg_1".to_string(),
            exported_at: "2026-09-12T18:00:00Z".to_string(),
            tickets: vec![
                GuestTicketDto {
                    ticket_id: "t-person".into(),
                    created_at: "2026-09-12T10:00:00Z".into(),
                    source: "kiosk_local".into(),
                    tree_id: "lg_1".into(),
                    export_date_iso: "2026-09-01".into(),
                    target_person_id: Some("I1".into()),
                    target_henry_code: "1".into(),
                    target_display_name: "Johann Ahnherr".into(),
                    target_snapshot_hash: "0".into(),
                    kind: "person".into(),
                    changes: HashMap::from([(
                        "birth_place".into(),
                        GuestTicketFieldChange { old: None, next: "Warendorf".into() },
                    )]),
                    new_entity: None,
                    note: None,
                    sender_name: None,
                    sender_contact: None,
                },
                GuestTicketDto {
                    ticket_id: "t-spouse".into(),
                    created_at: "2026-09-12T10:01:00Z".into(),
                    source: "kiosk_local".into(),
                    tree_id: "lg_1".into(),
                    export_date_iso: "2026-09-01".into(),
                    target_person_id: Some("I1".into()),
                    target_henry_code: "1".into(),
                    target_display_name: "Johann Ahnherr".into(),
                    target_snapshot_hash: "0".into(),
                    kind: "spouse".into(),
                    changes: HashMap::new(),
                    new_entity: Some(HashMap::from([
                        ("spouse_name".into(), "Clara Meier".into()),
                        ("marriage_place".into(), "Osnabrück".into()),
                    ])),
                    note: None,
                    sender_name: None,
                    sender_contact: None,
                },
                GuestTicketDto {
                    ticket_id: "t-child".into(),
                    created_at: "2026-09-12T10:02:00Z".into(),
                    source: "kiosk_local".into(),
                    tree_id: "lg_1".into(),
                    export_date_iso: "2026-09-01".into(),
                    target_person_id: Some("I1".into()),
                    target_henry_code: "1".into(),
                    target_display_name: "Johann Ahnherr".into(),
                    target_snapshot_hash: "0".into(),
                    kind: "child".into(),
                    changes: HashMap::new(),
                    new_entity: Some(HashMap::from([
                        ("given_name".into(), "Peter".into()),
                        ("surname".into(), "Ahnherr".into()),
                    ])),
                    note: None,
                    sender_name: None,
                    sender_contact: None,
                },
                GuestTicketDto {
                    ticket_id: "t-parents".into(),
                    created_at: "2026-09-12T10:03:00Z".into(),
                    source: "kiosk_local".into(),
                    tree_id: "lg_1".into(),
                    export_date_iso: "2026-09-01".into(),
                    target_person_id: Some("I1".into()),
                    target_henry_code: "1".into(),
                    target_display_name: "Johann Ahnherr".into(),
                    target_snapshot_hash: "0".into(),
                    kind: "parents_gap".into(),
                    changes: HashMap::new(),
                    new_entity: Some(HashMap::from([
                        ("father_first_name".into(), "Bernhard".into()),
                        ("father_last_name".into(), "Ahnherr".into()),
                    ])),
                    note: None,
                    sender_name: None,
                    sender_contact: None,
                },
                GuestTicketDto {
                    ticket_id: "t-note".into(),
                    created_at: "2026-09-12T10:04:00Z".into(),
                    source: "kiosk_local".into(),
                    tree_id: "lg_1".into(),
                    export_date_iso: "2026-09-01".into(),
                    target_person_id: Some("I1".into()),
                    target_henry_code: "1".into(),
                    target_display_name: "Johann Ahnherr".into(),
                    target_snapshot_hash: "0".into(),
                    kind: "note".into(),
                    changes: HashMap::new(),
                    new_entity: None,
                    note: Some("Geklärt auf dem Treffen".into()),
                    sender_name: None,
                    sender_contact: None,
                },
                GuestTicketDto {
                    ticket_id: "t-locked".into(),
                    created_at: "2026-09-12T10:05:00Z".into(),
                    source: "kiosk_local".into(),
                    tree_id: "lg_1".into(),
                    export_date_iso: "2026-09-01".into(),
                    target_person_id: Some("I2".into()),
                    target_henry_code: "2".into(),
                    target_display_name: "Gesperrt Test".into(),
                    target_snapshot_hash: "0".into(),
                    kind: "person".into(),
                    changes: HashMap::from([(
                        "birth_place".into(),
                        GuestTicketFieldChange { old: None, next: "Berlin".into() },
                    )]),
                    new_entity: None,
                    note: None,
                    sender_name: None,
                    sender_contact: None,
                },
            ],
        };

        let imp = import_guest_patch_input(&conn, &serde_json::to_string(&bundle).unwrap()).unwrap();
        assert_eq!(imp.imported_count, 6);

        for id in ["ticket_t-person", "ticket_t-spouse", "ticket_t-child", "ticket_t-parents", "ticket_t-note"] {
            accept_proposal(&mut conn, id).unwrap();
        }
        let locked_err = accept_proposal(&mut conn, "ticket_t-locked").unwrap_err();
        assert!(locked_err.contains("RESN: LOCKED"));

        let bp: Option<String> = conn
            .query_row("SELECT birth_place FROM individuals WHERE id = 'I1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(bp.as_deref(), Some("Warendorf"));
        let total_persons: i64 = conn
            .query_row("SELECT COUNT(*) FROM individuals", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total_persons, 5);
    }
}
