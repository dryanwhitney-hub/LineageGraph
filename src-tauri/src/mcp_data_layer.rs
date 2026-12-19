//! Datenschutz-Schichtenmodell (`ScopedDataFacade`), PStG-§-5-/`RESN`-Gatekeeper,
//! baumweiter Pseudonym-Tresor (`mcp_token_map`) und lokales Audit-Log (`mcp_audit_log`).
//!
//! Stufe 1 des DSGVO- & PStG-konformen MCP-Servers: reines Rust-/SQLite-Fundament
//! ohne HTTP-Listener oder Netzwerk-Abhängigkeiten.

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

use crate::gedcom_date::{self, GedcomDateExpr, SimpleDate};
use crate::{get_all_persons_internal, Person};

/// Konservative PStG-§-5-Schutzfristen (in vollen Jahren, strikt `>` geprüft).
pub const PSTG_BIRTH_YEARS: i32 = 110;
pub const PSTG_MARRIAGE_YEARS: i32 = 80;
pub const PSTG_DEATH_YEARS: i32 = 30;

/// Verbindliche Zugriffsmatrix der Daten-Schichten für MCP-Clients.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpAccessTier {
    Tier0ZeroPii,
    Tier1AnonymizedAnalytics,
    Tier2PseudonymizedDomain,
    Tier2bHistoricalPublic,
    Tier3FullLocal,
}

impl McpAccessTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            McpAccessTier::Tier0ZeroPii => "tier0_zero_pii",
            McpAccessTier::Tier1AnonymizedAnalytics => "tier1_anonymized_analytics",
            McpAccessTier::Tier2PseudonymizedDomain => "tier2_pseudonymized_domain",
            McpAccessTier::Tier2bHistoricalPublic => "tier2b_historical_public",
            McpAccessTier::Tier3FullLocal => "tier3_full_local",
        }
    }
}

/// Konservative Datenschutz-Klassifikation einer Person nach `RESN` & § 5 PStG.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyClassification {
    /// `RESN` enthält `PRIVACY` oder `CONFIDENTIAL`.
    ProtectedResn,
    /// Lebend, innerhalb der PStG-Schutzfristen oder fehlende/unscharfe Datenlage.
    ProtectedLivingOrUnknown,
    /// Belegt `> 30` J. verstorben ODER `> 110` J. seit Geburt (ohne `RESN`-Sperre).
    HistoricallyPublic,
}

/// Wrapper für Antworten aus `ScopedDataFacade`, inkl. Audit-Zählern.
#[derive(Debug, Clone)]
pub struct ScopedResult<T> {
    pub data: T,
    pub records_returned: usize,
    pub redacted_living_count: usize,
    pub redacted_resn_count: usize,
}

// ============================================================================
// PStG-§-5- & RESN-Gatekeeper
// ============================================================================

/// Prüft, ob ein `RESN`-Wert eine Datenschutzsperre (`PRIVACY` oder `CONFIDENTIAL`) enthält.
/// `LOCKED` alleine ist eine Bearbeitungssperre und keine Datenschutzsperre.
pub fn has_privacy_restriction(restriction: Option<&str>) -> bool {
    let Some(raw) = restriction else {
        return false;
    };
    raw.split(|c: char| c == ',' || c.is_whitespace())
        .any(|part| matches!(part.trim().to_ascii_uppercase().as_str(), "PRIVACY" | "CONFIDENTIAL"))
}

fn gedcom_extra_has_privacy_restriction(gedcom_extra: &serde_json::Value) -> bool {
    let Some(resn_val) = gedcom_extra.get("RESN") else {
        return false;
    };
    if let Some(s) = resn_val.as_str() {
        return has_privacy_restriction(Some(s));
    }
    if let Some(obj) = resn_val.as_object() {
        if let Some(s) = obj.get("_val").and_then(|v| v.as_str()) {
            return has_privacy_restriction(Some(s));
        }
    }
    false
}

fn signed_year(d: &SimpleDate) -> i32 {
    if d.is_bce {
        -d.year
    } else {
        d.year
    }
}

/// Liefert konservativ das *jüngste* (späteste) mögliche Jahr eines GEDCOM-Datumsausdrucks.
///
/// - `Exact(d)` / `Approx(d)` / `Interpreted(d)`: Jahr von `d`.
/// - `RangeSingle(BEF | TO, d)`: garantierte Obergrenze → Jahr von `d`.
/// - `RangeSingle(AFT | FROM, _)`: nach oben offen → `None` (konservativ geschützt).
/// - `Between(start, end)` / `Period(start, end)`: `max(start, end)`.
/// - `Phrase(_)` / leer / unparsebarer Freitext: `None` (konservativ geschützt).
pub fn latest_possible_year(date_str: Option<&str>) -> Option<i32> {
    let raw = date_str?.trim();
    if raw.is_empty() {
        return None;
    }
    let expr = gedcom_date::parse_date_expr(raw)?;
    match expr {
        GedcomDateExpr::Exact(d) => Some(signed_year(&d)),
        GedcomDateExpr::Approx { date, .. } => Some(signed_year(&date)),
        GedcomDateExpr::RangeSingle { qualifier, date } => match qualifier {
            "BEF" | "TO" => Some(signed_year(&date)),
            _ => None,
        },
        GedcomDateExpr::Between { start, end } | GedcomDateExpr::Period { start, end } => {
            Some(signed_year(&start).max(signed_year(&end)))
        }
        GedcomDateExpr::Interpreted { date, .. } => Some(signed_year(&date)),
        GedcomDateExpr::Phrase(_) => None,
    }
}

/// Konservative PStG-§-5-Einstufung anhand von `RESN`, Geburts- und Sterbedatum.
pub fn classify_person_fields_privacy(
    restriction: Option<&str>,
    birth_date: Option<&str>,
    death_date: Option<&str>,
    current_year: i32,
) -> PrivacyClassification {
    if has_privacy_restriction(restriction) {
        return PrivacyClassification::ProtectedResn;
    }
    if let Some(death_year) = latest_possible_year(death_date) {
        if current_year - death_year > PSTG_DEATH_YEARS {
            return PrivacyClassification::HistoricallyPublic;
        }
    }
    if let Some(birth_year) = latest_possible_year(birth_date) {
        if current_year - birth_year > PSTG_BIRTH_YEARS {
            return PrivacyClassification::HistoricallyPublic;
        }
    }
    PrivacyClassification::ProtectedLivingOrUnknown
}

/// Klassifiziert eine Person inklusive eventueller `RESN`-Einträge in `gedcom_extra`.
pub fn classify_person_privacy(person: &Person, current_year: i32) -> PrivacyClassification {
    if has_privacy_restriction(person.restriction.as_deref())
        || gedcom_extra_has_privacy_restriction(&person.gedcom_extra)
    {
        return PrivacyClassification::ProtectedResn;
    }
    classify_person_fields_privacy(
        None,
        person.birth_date.as_deref(),
        person.death_date.as_deref(),
        current_year,
    )
}

/// Prüft, ob Ehedaten einer Familie in `Tier 2b` freigegeben werden dürfen:
/// Nur wenn keine `RESN`-Sperre auf der Familie liegt, BEIDE Partner
/// `HistoricallyPublic` sind und das Ehedatum belegt `> 80` Jahre zurückliegt.
pub fn classify_family_marriage_public(
    partner_a: Option<PrivacyClassification>,
    partner_b: Option<PrivacyClassification>,
    marriage_date: Option<&str>,
    family_restriction: Option<&str>,
    current_year: i32,
) -> bool {
    if has_privacy_restriction(family_restriction) {
        return false;
    }
    if partner_a != Some(PrivacyClassification::HistoricallyPublic)
        || partner_b != Some(PrivacyClassification::HistoricallyPublic)
    {
        return false;
    }
    match latest_possible_year(marriage_date) {
        Some(marriage_year) => current_year - marriage_year > PSTG_MARRIAGE_YEARS,
        None => false,
    }
}

fn decade_label(year: i32) -> String {
    if year < 0 {
        format!("{}s BCE", ((-year) / 10) * 10)
    } else {
        format!("{}s", (year / 10) * 10)
    }
}

/// Extrahiert für `Tier 2` konservativ nur die gröbste Region (letztes Komma-Segment
/// ohne Ziffern, damit keine Straßen, Hausnummern oder Postleitzahlen abfließen).
fn extract_coarse_region(place: Option<&str>) -> Option<String> {
    let raw = place?.trim();
    if raw.is_empty() {
        return None;
    }
    let last_segment = raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .next_back()?;
    if last_segment.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(last_segment.to_string())
}

// ============================================================================
// Baumweiter Pseudonym-Tresor (SQLite: mcp_token_map)
// ============================================================================

/// Liefert das feste Token-Präfix je Entitätsart (`p`, `f`, `b`, `t`).
pub fn mcp_token_prefix(entity_kind: &str) -> Result<&'static str, String> {
    match entity_kind {
        "person" => Ok("p"),
        "family" => Ok("f"),
        "branch" => Ok("b"),
        "task" => Ok("t"),
        other => Err(format!("Unbekannte MCP-Token-Entitätsart: '{}'", other)),
    }
}

/// Sucht ein bestehendes Token für `(entity_kind, real_id)`, ohne ein neues anzulegen.
pub fn lookup_mcp_token(
    conn: &Connection,
    entity_kind: &str,
    real_id: &str,
) -> Result<Option<String>, String> {
    let _ = mcp_token_prefix(entity_kind)?;
    conn.query_row(
        "SELECT token_id FROM mcp_token_map WHERE entity_kind = ?1 AND real_id = ?2",
        params![entity_kind, real_id],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .map_err(|e| e.to_string())
}

/// Löst ein Pseudonym-Token wieder in die interne `real_id` auf.
pub fn resolve_mcp_token(
    conn: &Connection,
    entity_kind: &str,
    token_id: &str,
) -> Result<Option<String>, String> {
    let _ = mcp_token_prefix(entity_kind)?;
    conn.query_row(
        "SELECT real_id FROM mcp_token_map WHERE entity_kind = ?1 AND token_id = ?2",
        params![entity_kind, token_id],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .map_err(|e| e.to_string())
}

/// Gibt das stabile baumweite Pseudonym-Token zurück oder legt das nächste freie an
/// (`p1..pN`, `f1..fM`, `b1..bK`, `t1..tR`).
pub fn get_or_create_mcp_token(
    conn: &Connection,
    entity_kind: &str,
    real_id: &str,
) -> Result<String, String> {
    let prefix = mcp_token_prefix(entity_kind)?;
    if let Some(existing) = lookup_mcp_token(conn, entity_kind, real_id)? {
        return Ok(existing);
    }

    let mut stmt = conn
        .prepare("SELECT token_id FROM mcp_token_map WHERE entity_kind = ?1")
        .map_err(|e| e.to_string())?;
    let existing_tokens: Vec<String> = stmt
        .query_map([entity_kind], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();

    let mut max_num: u64 = 0;
    for tok in existing_tokens {
        if let Some(rest) = tok.strip_prefix(prefix) {
            if let Ok(num) = rest.parse::<u64>() {
                if num > max_num {
                    max_num = num;
                }
            }
        }
    }

    let token_id = format!("{}{}", prefix, max_num + 1);
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO mcp_token_map (entity_kind, real_id, token_id, created_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![entity_kind, real_id, token_id, now],
    )
    .map_err(|e| format!("MCP-Token-Zuordnung konnte nicht gespeichert werden: {}", e))?;

    Ok(token_id)
}

// ============================================================================
// Strikt getrennte Compile-Time-Allowlist-DTOs pro Tier
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrivacyBreakdownDto {
    pub historically_public: usize,
    pub protected_living_or_unknown: usize,
    pub protected_resn: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tier1PersonGapDto {
    pub person_token: String,
    pub gap_type: String,
}

/// Tier 1 – Aggregierte Kennzahlen ohne Namen, Orte, exakte Daten, Notizen, EXID oder Medien.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tier1TreeStatsDto {
    pub total_individuals: usize,
    pub total_families: usize,
    pub total_events: usize,
    pub total_research_tasks_open: usize,
    pub total_roots: usize,
    pub total_branches: usize,
    pub privacy_breakdown: PrivacyBreakdownDto,
    pub generation_distribution: BTreeMap<i32, usize>,
    pub sex_counts: BTreeMap<String, usize>,
    pub gap_type_counts: BTreeMap<String, usize>,
    pub anonymized_person_gaps: Vec<Tier1PersonGapDto>,
}

/// Tier 2 – Pseudonymisierte Domänensicht ohne Klarnamen, exakte Tagesdaten,
/// `NOTE`-Freitexte, `EXID` oder `media_assets`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tier2PseudoPersonDto {
    pub person_token: String,
    pub privacy_class: PrivacyClassification,
    pub sex: Option<String>,
    pub birth_year: Option<i32>,
    pub birth_decade: Option<String>,
    pub death_year: Option<i32>,
    pub death_decade: Option<String>,
    pub birth_region: Option<String>,
    pub death_region: Option<String>,
    pub parent_tokens: Vec<String>,
    pub spouse_tokens: Vec<String>,
    pub child_tokens: Vec<String>,
    pub anomaly_codes: Vec<String>,
}

/// Verwandtenreferenz in `Tier 2b`: Klardaten ausschließlich für `HistoricallyPublic`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "visibility", rename_all = "snake_case")]
pub enum Tier2bRelativeRef {
    Public {
        person_token: String,
        given_name: Option<String>,
        surname: Option<String>,
        birth_year: Option<i32>,
        death_year: Option<i32>,
    },
    Masked {
        person_token: String,
        display: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tier2bSpouseRef {
    pub family_token: String,
    pub partner: Tier2bRelativeRef,
    pub marriage_date: Option<String>,
    pub marriage_place: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tier2bHistoricalEventDto {
    pub tag: String,
    pub event_kind: String,
    pub event_type: Option<String>,
    pub date_str: Option<String>,
    pub place: Option<String>,
}

/// Tier 2b – Historische Klardaten ausschließlich für `HistoricallyPublic`.
/// Enthält bewusst keine `NOTE`-Freitexte, `EXID` oder `media_assets`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tier2bHistoricalPersonDto {
    pub person_token: String,
    pub privacy_class: PrivacyClassification,
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub sex: Option<String>,
    pub birth_date: Option<String>,
    pub birth_place: Option<String>,
    pub death_date: Option<String>,
    pub death_place: Option<String>,
    pub parents: Vec<Tier2bRelativeRef>,
    pub spouses: Vec<Tier2bSpouseRef>,
    pub children: Vec<Tier2bRelativeRef>,
    pub events: Vec<Tier2bHistoricalEventDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tier3EventDto {
    pub id: String,
    pub tag: String,
    pub event_kind: String,
    pub event_type: Option<String>,
    pub value_text: Option<String>,
    pub date_str: Option<String>,
    pub place: Option<String>,
    pub restriction: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tier3ExternalIdDto {
    pub id: String,
    pub kind: String,
    pub value: String,
    pub type_uri: Option<String>,
}

/// Tier 3 – Lokaler Vollzugriff (nur für `LocalOnlyOllama`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tier3FullPersonDto {
    pub person_token: String,
    pub real_id: String,
    pub privacy_class: PrivacyClassification,
    pub restriction: Option<String>,
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub sex: Option<String>,
    pub birth_date: Option<String>,
    pub birth_place: Option<String>,
    pub death_date: Option<String>,
    pub death_place: Option<String>,
    pub notes: Vec<String>,
    pub events: Vec<Tier3EventDto>,
    pub external_ids: Vec<Tier3ExternalIdDto>,
    pub parent_ids: Vec<String>,
    pub spouse_ids: Vec<String>,
    pub child_ids: Vec<String>,
}

// ============================================================================
// Audit-Protokoll (SQLite: mcp_audit_log)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct McpAuditEntryDto {
    pub id: i64,
    pub timestamp: String,
    pub client_profile_id: String,
    pub client_profile_name: String,
    pub tool_name: String,
    pub tier_used: String,
    pub records_returned: i64,
    pub redacted_living_count: i64,
    pub redacted_resn_count: i64,
    pub status: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NewMcpAuditEntry<'a> {
    pub client_profile_id: &'a str,
    pub client_profile_name: &'a str,
    pub tool_name: &'a str,
    pub tier_used: McpAccessTier,
    pub records_returned: usize,
    pub redacted_living_count: usize,
    pub redacted_resn_count: usize,
    pub status: &'a str,
    pub detail: Option<&'a str>,
}

/// Schreibt einen lokalen Audit-Eintrag in `mcp_audit_log` und gibt die neue `id` zurück.
pub fn record_mcp_audit_entry(
    conn: &Connection,
    entry: &NewMcpAuditEntry<'_>,
) -> Result<i64, String> {
    let ts = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO mcp_audit_log (
            timestamp, client_profile_id, client_profile_name, tool_name, tier_used,
            records_returned, redacted_living_count, redacted_resn_count, status, detail
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            ts,
            entry.client_profile_id,
            entry.client_profile_name,
            entry.tool_name,
            entry.tier_used.as_str(),
            entry.records_returned as i64,
            entry.redacted_living_count as i64,
            entry.redacted_resn_count as i64,
            entry.status,
            entry.detail,
        ],
    )
    .map_err(|e| format!("Audit-Eintrag konnte nicht gespeichert werden: {}", e))?;
    Ok(conn.last_insert_rowid())
}

/// Liest die jüngsten Einträge aus `mcp_audit_log` (neueste zuerst).
pub fn list_mcp_audit_entries(
    conn: &Connection,
    limit: Option<usize>,
) -> Result<Vec<McpAuditEntryDto>, String> {
    let sql = match limit {
        Some(_) => {
            "SELECT id, timestamp, client_profile_id, client_profile_name, tool_name, tier_used,
                    records_returned, redacted_living_count, redacted_resn_count, status, detail
             FROM mcp_audit_log
             ORDER BY id DESC
             LIMIT ?1"
        }
        None => {
            "SELECT id, timestamp, client_profile_id, client_profile_name, tool_name, tier_used,
                    records_returned, redacted_living_count, redacted_resn_count, status, detail
             FROM mcp_audit_log
             ORDER BY id DESC"
        }
    };
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let map_row = |r: &rusqlite::Row<'_>| {
        Ok(McpAuditEntryDto {
            id: r.get(0)?,
            timestamp: r.get(1)?,
            client_profile_id: r.get(2)?,
            client_profile_name: r.get(3)?,
            tool_name: r.get(4)?,
            tier_used: r.get(5)?,
            records_returned: r.get(6)?,
            redacted_living_count: r.get(7)?,
            redacted_resn_count: r.get(8)?,
            status: r.get(9)?,
            detail: r.get(10)?,
        })
    };
    let rows = match limit {
        Some(lim) => stmt
            .query_map([lim as i64], map_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?,
        None => stmt
            .query_map([], map_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?,
    };
    Ok(rows)
}

/// Exportiert das Audit-Protokoll als formatiertes JSON.
pub fn export_mcp_audit_log_json(conn: &Connection, limit: Option<usize>) -> Result<String, String> {
    let entries = list_mcp_audit_entries(conn, limit)?;
    serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())
}

fn escape_csv_cell(val: &str) -> String {
    if val.contains(',') || val.contains('"') || val.contains('\n') || val.contains('\r') {
        format!("\"{}\"", val.replace('"', "\"\""))
    } else {
        val.to_string()
    }
}

/// Exportiert das Audit-Protokoll als RFC-4180-CSV.
pub fn export_mcp_audit_log_csv(conn: &Connection, limit: Option<usize>) -> Result<String, String> {
    let entries = list_mcp_audit_entries(conn, limit)?;
    let mut out = String::from(
        "id,timestamp,client_profile_id,client_profile_name,tool_name,tier_used,records_returned,redacted_living_count,redacted_resn_count,status,detail\n",
    );
    for e in entries {
        let fields = [
            e.id.to_string(),
            e.timestamp,
            e.client_profile_id,
            e.client_profile_name,
            e.tool_name,
            e.tier_used,
            e.records_returned.to_string(),
            e.redacted_living_count.to_string(),
            e.redacted_resn_count.to_string(),
            e.status,
            e.detail.unwrap_or_default(),
        ];
        let line = fields
            .iter()
            .map(|f| escape_csv_cell(f))
            .collect::<Vec<_>>()
            .join(",");
        out.push_str(&line);
        out.push('\n');
    }
    Ok(out)
}

/// Löscht alle Einträge aus dem lokalen `mcp_audit_log` und gibt die gelöschte Anzahl zurück.
pub fn clear_mcp_audit_log(conn: &Connection) -> Result<usize, String> {
    conn.execute("DELETE FROM mcp_audit_log", [])
        .map_err(|e| format!("Audit-Log konnte nicht geleert werden: {}", e))
}

// ============================================================================
// ScopedDataFacade (Single Point of Enforcement)
// ============================================================================

/// Zentraler Gatekeeper für sämtliche MCP-Lesezugriffe auf den aktiven Stammbaum.
pub struct ScopedDataFacade<'a> {
    conn: &'a Connection,
    max_tier: McpAccessTier,
    current_year: i32,
    allow_resn_in_tier3: bool,
}

impl<'a> ScopedDataFacade<'a> {
    pub fn new(conn: &'a Connection, max_tier: McpAccessTier, current_year: i32) -> Self {
        Self {
            conn,
            max_tier,
            current_year,
            allow_resn_in_tier3: false,
        }
    }

    pub fn with_allow_resn_in_tier3(mut self, allow: bool) -> Self {
        self.allow_resn_in_tier3 = allow;
        self
    }

    pub fn max_tier(&self) -> McpAccessTier {
        self.max_tier
    }

    fn require_tier(&self, required: McpAccessTier) -> Result<(), String> {
        if self.max_tier < required {
            return Err(format!(
                "Zugriff verweigert: Tier '{}' erfordert mindestens '{}'.",
                self.max_tier.as_str(),
                required.as_str()
            ));
        }
        Ok(())
    }

    fn load_family_restrictions(&self) -> HashMap<String, Option<String>> {
        let mut map = HashMap::new();
        if let Ok(mut stmt) = self.conn.prepare("SELECT id, restriction FROM families") {
            if let Ok(rows) =
                stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)))
            {
                for row in rows.flatten() {
                    map.insert(row.0, row.1);
                }
            }
        }
        map
    }

    fn extract_person_notes(&self, real_id: &str) -> Vec<String> {
        let json_str: Option<String> = self
            .conn
            .query_row(
                "SELECT json_data FROM individuals WHERE id = ?1",
                [real_id],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten();
        let Some(raw) = json_str else {
            return Vec::new();
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
            return Vec::new();
        };
        let mut notes = Vec::new();
        if let Some(note_val) = val.get("NOTE") {
            if let Some(s) = note_val.as_str() {
                notes.push(s.to_string());
            } else if let Some(obj) = note_val.as_object() {
                if let Some(s) = obj.get("_val").and_then(|v| v.as_str()) {
                    notes.push(s.to_string());
                }
            } else if let Some(arr) = note_val.as_array() {
                for item in arr {
                    if let Some(s) = item.as_str() {
                        notes.push(s.to_string());
                    } else if let Some(s) = item.get("_val").and_then(|v| v.as_str()) {
                        notes.push(s.to_string());
                    }
                }
            }
        }
        notes
    }

    /// Tier 1: Aggregierte Baum-Statistiken ohne Personen-Klardaten.
    pub fn get_tier1_tree_stats(&self) -> Result<ScopedResult<Tier1TreeStatsDto>, String> {
        self.require_tier(McpAccessTier::Tier1AnonymizedAnalytics)?;
        let persons = get_all_persons_internal(self.conn)?;

        let mut privacy_breakdown = PrivacyBreakdownDto {
            historically_public: 0,
            protected_living_or_unknown: 0,
            protected_resn: 0,
        };
        let mut generation_distribution: BTreeMap<i32, usize> = BTreeMap::new();
        let mut sex_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut gap_type_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut anonymized_person_gaps: Vec<Tier1PersonGapDto> = Vec::new();

        for p in &persons {
            let class = classify_person_privacy(p, self.current_year);
            match class {
                PrivacyClassification::HistoricallyPublic => privacy_breakdown.historically_public += 1,
                PrivacyClassification::ProtectedLivingOrUnknown => {
                    privacy_breakdown.protected_living_or_unknown += 1
                }
                PrivacyClassification::ProtectedResn => privacy_breakdown.protected_resn += 1,
            }

            if let Some(min_gen) = p.proband_data.values().map(|d| d.generation).min() {
                *generation_distribution.entry(min_gen).or_insert(0) += 1;
            }

            let sex_key = match p.sex.as_deref().map(str::trim) {
                Some("M") | Some("m") => "M",
                Some("F") | Some("f") => "F",
                Some("X") | Some("x") => "X",
                _ => "U",
            }
            .to_string();
            *sex_counts.entry(sex_key).or_insert(0) += 1;

            let token = get_or_create_mcp_token(self.conn, "person", &p.id)?;
            if p.birth_date.as_deref().map(str::trim).unwrap_or("").is_empty() {
                *gap_type_counts.entry("MISSING_BIRTH".to_string()).or_insert(0) += 1;
                anonymized_person_gaps.push(Tier1PersonGapDto {
                    person_token: token.clone(),
                    gap_type: "MISSING_BIRTH".to_string(),
                });
            }
            if class == PrivacyClassification::HistoricallyPublic
                && p.death_date.as_deref().map(str::trim).unwrap_or("").is_empty()
            {
                *gap_type_counts.entry("MISSING_DEATH".to_string()).or_insert(0) += 1;
                anonymized_person_gaps.push(Tier1PersonGapDto {
                    person_token: token.clone(),
                    gap_type: "MISSING_DEATH".to_string(),
                });
            }
            if p.parent_ids.is_empty() {
                *gap_type_counts.entry("MISSING_PARENTS".to_string()).or_insert(0) += 1;
                anonymized_person_gaps.push(Tier1PersonGapDto {
                    person_token: token,
                    gap_type: "MISSING_PARENTS".to_string(),
                });
            }
        }

        let total_families: usize = self
            .conn
            .query_row("SELECT COUNT(*) FROM families", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as usize;
        let total_events: usize = self
            .conn
            .query_row("SELECT COUNT(*) FROM events", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as usize;
        let total_research_tasks_open: usize = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM research_tasks WHERE status = 'open'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0) as usize;
        let total_roots: usize = self
            .conn
            .query_row("SELECT COUNT(*) FROM root_ancestors", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as usize;
        let total_branches: usize = self
            .conn
            .query_row("SELECT COUNT(*) FROM lineage_branches", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as usize;

        let redacted_living = privacy_breakdown.protected_living_or_unknown;
        let redacted_resn = privacy_breakdown.protected_resn;

        Ok(ScopedResult {
            data: Tier1TreeStatsDto {
                total_individuals: persons.len(),
                total_families,
                total_events,
                total_research_tasks_open,
                total_roots,
                total_branches,
                privacy_breakdown,
                generation_distribution,
                sex_counts,
                gap_type_counts,
                anonymized_person_gaps,
            },
            records_returned: 1,
            redacted_living_count: redacted_living,
            redacted_resn_count: redacted_resn,
        })
    }

    fn build_tier2_person(&self, person: &Person) -> Result<(Tier2PseudoPersonDto, PrivacyClassification), String> {
        let class = classify_person_privacy(person, self.current_year);
        let person_token = get_or_create_mcp_token(self.conn, "person", &person.id)?;

        let mut parent_tokens = Vec::with_capacity(person.parent_ids.len());
        for pid in &person.parent_ids {
            parent_tokens.push(get_or_create_mcp_token(self.conn, "person", pid)?);
        }
        let mut spouse_tokens = Vec::with_capacity(person.spouses.len());
        for sp in &person.spouses {
            spouse_tokens.push(get_or_create_mcp_token(self.conn, "person", &sp.id)?);
        }
        let mut child_tokens = Vec::with_capacity(person.children_ids.len());
        for cid in &person.children_ids {
            child_tokens.push(get_or_create_mcp_token(self.conn, "person", cid)?);
        }

        let mut anomaly_codes = Vec::new();
        let birth_y = latest_possible_year(person.birth_date.as_deref());
        let death_y = latest_possible_year(person.death_date.as_deref());

        let (sex, birth_year, birth_decade, death_year, death_decade, birth_region, death_region) =
            match class {
                PrivacyClassification::ProtectedResn => {
                    anomaly_codes.push("RESN_PROTECTED".to_string());
                    (None, None, None, None, None, None, None)
                }
                PrivacyClassification::ProtectedLivingOrUnknown => {
                    if let (Some(b), Some(d)) = (birth_y, death_y) {
                        if d < b {
                            anomaly_codes.push("DEATH_BEFORE_BIRTH".to_string());
                        }
                    }
                    if person.birth_date.as_deref().map(str::trim).unwrap_or("").is_empty() {
                        anomaly_codes.push("MISSING_BIRTH".to_string());
                    }
                    (
                        person.sex.clone(),
                        None,
                        birth_y.map(decade_label),
                        None,
                        death_y.map(decade_label),
                        extract_coarse_region(person.birth_place.as_deref()),
                        extract_coarse_region(person.death_place.as_deref()),
                    )
                }
                PrivacyClassification::HistoricallyPublic => {
                    if let (Some(b), Some(d)) = (birth_y, death_y) {
                        if d < b {
                            anomaly_codes.push("DEATH_BEFORE_BIRTH".to_string());
                        }
                    }
                    if person.birth_date.as_deref().map(str::trim).unwrap_or("").is_empty() {
                        anomaly_codes.push("MISSING_BIRTH".to_string());
                    }
                    if person.death_date.as_deref().map(str::trim).unwrap_or("").is_empty() {
                        anomaly_codes.push("MISSING_DEATH".to_string());
                    }
                    (
                        person.sex.clone(),
                        birth_y,
                        None,
                        death_y,
                        None,
                        extract_coarse_region(person.birth_place.as_deref()),
                        extract_coarse_region(person.death_place.as_deref()),
                    )
                }
            };

        Ok((
            Tier2PseudoPersonDto {
                person_token,
                privacy_class: class,
                sex,
                birth_year,
                birth_decade,
                death_year,
                death_decade,
                birth_region,
                death_region,
                parent_tokens,
                spouse_tokens,
                child_tokens,
                anomaly_codes,
            },
            class,
        ))
    }

    /// Tier 2: Gibt eine einzelne Person als pseudonymisiertes DTO zurück.
    pub fn get_tier2_person(&self, real_id: &str) -> Result<ScopedResult<Option<Tier2PseudoPersonDto>>, String> {
        self.require_tier(McpAccessTier::Tier2PseudonymizedDomain)?;
        let persons = get_all_persons_internal(self.conn)?;
        let Some(person) = persons.iter().find(|p| p.id == real_id) else {
            return Ok(ScopedResult {
                data: None,
                records_returned: 0,
                redacted_living_count: 0,
                redacted_resn_count: 0,
            });
        };
        let (dto, class) = self.build_tier2_person(person)?;
        Ok(ScopedResult {
            data: Some(dto),
            records_returned: 1,
            redacted_living_count: usize::from(class == PrivacyClassification::ProtectedLivingOrUnknown),
            redacted_resn_count: usize::from(class == PrivacyClassification::ProtectedResn),
        })
    }

    /// Tier 2: Listet alle Personen als pseudonymisierte DTOs.
    pub fn list_tier2_persons(&self) -> Result<ScopedResult<Vec<Tier2PseudoPersonDto>>, String> {
        self.require_tier(McpAccessTier::Tier2PseudonymizedDomain)?;
        let persons = get_all_persons_internal(self.conn)?;
        let mut out = Vec::with_capacity(persons.len());
        let mut redacted_living = 0usize;
        let mut redacted_resn = 0usize;
        for p in &persons {
            let (dto, class) = self.build_tier2_person(p)?;
            match class {
                PrivacyClassification::ProtectedLivingOrUnknown => redacted_living += 1,
                PrivacyClassification::ProtectedResn => redacted_resn += 1,
                PrivacyClassification::HistoricallyPublic => {}
            }
            out.push(dto);
        }
        Ok(ScopedResult {
            records_returned: out.len(),
            data: out,
            redacted_living_count: redacted_living,
            redacted_resn_count: redacted_resn,
        })
    }

    fn build_tier2b_relative_ref(
        &self,
        rel_id: &str,
        by_id: &HashMap<&str, &Person>,
        classes: &HashMap<&str, PrivacyClassification>,
    ) -> Result<(Tier2bRelativeRef, PrivacyClassification), String> {
        let token = get_or_create_mcp_token(self.conn, "person", rel_id)?;
        let class = classes
            .get(rel_id)
            .copied()
            .unwrap_or(PrivacyClassification::ProtectedLivingOrUnknown);
        if class == PrivacyClassification::HistoricallyPublic {
            if let Some(p) = by_id.get(rel_id) {
                return Ok((
                    Tier2bRelativeRef::Public {
                        person_token: token,
                        given_name: p.given_name.clone(),
                        surname: p.surname.clone(),
                        birth_year: latest_possible_year(p.birth_date.as_deref()),
                        death_year: latest_possible_year(p.death_date.as_deref()),
                    },
                    class,
                ));
            }
        }
        Ok((
            Tier2bRelativeRef::Masked {
                display: format!("[Geschützt: {}]", token),
                person_token: token,
            },
            class,
        ))
    }

    fn build_tier2b_historical_person(
        &self,
        person: &Person,
        by_id: &HashMap<&str, &Person>,
        classes: &HashMap<&str, PrivacyClassification>,
        family_restrictions: &HashMap<String, Option<String>>,
    ) -> Result<(Tier2bHistoricalPersonDto, usize, usize), String> {
        let person_token = get_or_create_mcp_token(self.conn, "person", &person.id)?;
        let mut redacted_living = 0usize;
        let mut redacted_resn = 0usize;

        let mut parents = Vec::with_capacity(person.parent_ids.len());
        for pid in &person.parent_ids {
            let (r, cls) = self.build_tier2b_relative_ref(pid, by_id, classes)?;
            match cls {
                PrivacyClassification::ProtectedLivingOrUnknown => redacted_living += 1,
                PrivacyClassification::ProtectedResn => redacted_resn += 1,
                PrivacyClassification::HistoricallyPublic => {}
            }
            parents.push(r);
        }

        let mut spouses = Vec::with_capacity(person.spouses.len());
        for sp in &person.spouses {
            let fam_key = sp.family_id.as_deref().unwrap_or(&sp.id);
            let family_token = get_or_create_mcp_token(self.conn, "family", fam_key)?;
            let (partner_ref, partner_cls) = self.build_tier2b_relative_ref(&sp.id, by_id, classes)?;
            match partner_cls {
                PrivacyClassification::ProtectedLivingOrUnknown => redacted_living += 1,
                PrivacyClassification::ProtectedResn => redacted_resn += 1,
                PrivacyClassification::HistoricallyPublic => {}
            }
            let fam_resn = sp
                .family_id
                .as_ref()
                .and_then(|fid| family_restrictions.get(fid))
                .and_then(|opt| opt.as_deref());
            let marriage_public = classify_family_marriage_public(
                Some(PrivacyClassification::HistoricallyPublic),
                Some(partner_cls),
                sp.date.as_deref(),
                fam_resn,
                self.current_year,
            );
            spouses.push(Tier2bSpouseRef {
                family_token,
                partner: partner_ref,
                marriage_date: if marriage_public { sp.date.clone() } else { None },
                marriage_place: if marriage_public { sp.place.clone() } else { None },
            });
        }

        let mut children = Vec::with_capacity(person.children_ids.len());
        for cid in &person.children_ids {
            let (r, cls) = self.build_tier2b_relative_ref(cid, by_id, classes)?;
            match cls {
                PrivacyClassification::ProtectedLivingOrUnknown => redacted_living += 1,
                PrivacyClassification::ProtectedResn => redacted_resn += 1,
                PrivacyClassification::HistoricallyPublic => {}
            }
            children.push(r);
        }

        // Bewusst KEINE NOTE-Freitexte laden/serialisieren (Schutz vor Drittpersonen-Leaks)
        let mut events = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare(
            "SELECT tag, event_kind, event_type, date_str, place, restriction
             FROM events
             WHERE owner_id = ?1 AND owner_type = 'INDI'
             ORDER BY sort_order ASC, id ASC",
        ) {
            if let Ok(rows) = stmt.query_map([&person.id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                ))
            }) {
                for row in rows.flatten() {
                    if has_privacy_restriction(row.5.as_deref()) {
                        redacted_resn += 1;
                        continue;
                    }
                    events.push(Tier2bHistoricalEventDto {
                        tag: row.0,
                        event_kind: row.1,
                        event_type: row.2,
                        date_str: row.3,
                        place: row.4,
                    });
                }
            }
        }

        Ok((
            Tier2bHistoricalPersonDto {
                person_token,
                privacy_class: PrivacyClassification::HistoricallyPublic,
                given_name: person.given_name.clone(),
                surname: person.surname.clone(),
                sex: person.sex.clone(),
                birth_date: person.birth_date.clone(),
                birth_place: person.birth_place.clone(),
                death_date: person.death_date.clone(),
                death_place: person.death_place.clone(),
                parents,
                spouses,
                children,
                events,
            },
            redacted_living,
            redacted_resn,
        ))
    }

    /// Tier 2b: Gibt Klardaten einer Person ausschließlich dann zurück, wenn sie
    /// `HistoricallyPublic` ist. Geschützte Personen werden mit `Ok(data: None)` verdeckt.
    pub fn get_tier2b_historical_person(
        &self,
        real_id: &str,
    ) -> Result<ScopedResult<Option<Tier2bHistoricalPersonDto>>, String> {
        self.require_tier(McpAccessTier::Tier2bHistoricalPublic)?;
        let persons = get_all_persons_internal(self.conn)?;
        let by_id: HashMap<&str, &Person> = persons.iter().map(|p| (p.id.as_str(), p)).collect();
        let classes: HashMap<&str, PrivacyClassification> = persons
            .iter()
            .map(|p| (p.id.as_str(), classify_person_privacy(p, self.current_year)))
            .collect();

        let Some(person) = by_id.get(real_id).copied() else {
            return Ok(ScopedResult {
                data: None,
                records_returned: 0,
                redacted_living_count: 0,
                redacted_resn_count: 0,
            });
        };

        let class = classes[real_id];
        if class != PrivacyClassification::HistoricallyPublic {
            return Ok(ScopedResult {
                data: None,
                records_returned: 0,
                redacted_living_count: usize::from(
                    class == PrivacyClassification::ProtectedLivingOrUnknown,
                ),
                redacted_resn_count: usize::from(class == PrivacyClassification::ProtectedResn),
            });
        }

        let family_restrictions = self.load_family_restrictions();
        let (dto, redacted_living, redacted_resn) =
            self.build_tier2b_historical_person(person, &by_id, &classes, &family_restrictions)?;
        Ok(ScopedResult {
            data: Some(dto),
            records_returned: 1,
            redacted_living_count: redacted_living,
            redacted_resn_count: redacted_resn,
        })
    }

    /// Tier 2b: Listet ausschließlich `HistoricallyPublic`-Personen; geschützte
    /// Personen werden gezählt und ausgelassen, `NOTE`-Freitexte bleiben ausgeschlossen.
    pub fn list_tier2b_historical_persons(
        &self,
    ) -> Result<ScopedResult<Vec<Tier2bHistoricalPersonDto>>, String> {
        self.require_tier(McpAccessTier::Tier2bHistoricalPublic)?;
        let persons = get_all_persons_internal(self.conn)?;
        let by_id: HashMap<&str, &Person> = persons.iter().map(|p| (p.id.as_str(), p)).collect();
        let classes: HashMap<&str, PrivacyClassification> = persons
            .iter()
            .map(|p| (p.id.as_str(), classify_person_privacy(p, self.current_year)))
            .collect();
        let family_restrictions = self.load_family_restrictions();

        let mut out = Vec::new();
        let mut redacted_living = 0usize;
        let mut redacted_resn = 0usize;

        for p in &persons {
            match classes[p.id.as_str()] {
                PrivacyClassification::ProtectedLivingOrUnknown => {
                    redacted_living += 1;
                }
                PrivacyClassification::ProtectedResn => {
                    redacted_resn += 1;
                }
                PrivacyClassification::HistoricallyPublic => {
                    let (dto, _rel_living, _rel_resn) = self.build_tier2b_historical_person(
                        p,
                        &by_id,
                        &classes,
                        &family_restrictions,
                    )?;
                    out.push(dto);
                }
            }
        }

        Ok(ScopedResult {
            records_returned: out.len(),
            data: out,
            redacted_living_count: redacted_living,
            redacted_resn_count: redacted_resn,
        })
    }

    /// Tier 3: Vollständiger lokaler Lesezugriff (nur für `LocalOnlyOllama`).
    /// `RESN: PRIVACY`/`CONFIDENTIAL` bleibt standardmäßig geschützt, sofern
    /// `with_allow_resn_in_tier3(true)` nicht explizit gesetzt wurde.
    pub fn get_tier3_full_person(
        &self,
        real_id: &str,
    ) -> Result<ScopedResult<Option<Tier3FullPersonDto>>, String> {
        self.require_tier(McpAccessTier::Tier3FullLocal)?;
        let persons = get_all_persons_internal(self.conn)?;
        let Some(person) = persons.iter().find(|p| p.id == real_id) else {
            return Ok(ScopedResult {
                data: None,
                records_returned: 0,
                redacted_living_count: 0,
                redacted_resn_count: 0,
            });
        };

        let class = classify_person_privacy(person, self.current_year);
        if class == PrivacyClassification::ProtectedResn && !self.allow_resn_in_tier3 {
            return Ok(ScopedResult {
                data: None,
                records_returned: 0,
                redacted_living_count: 0,
                redacted_resn_count: 1,
            });
        }

        let person_token = get_or_create_mcp_token(self.conn, "person", &person.id)?;
        let notes = self.extract_person_notes(&person.id);

        let mut events = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, tag, event_kind, event_type, value_text, date_str, place, restriction, json_data
             FROM events
             WHERE owner_id = ?1 AND owner_type = 'INDI'
             ORDER BY sort_order ASC, id ASC",
        ) {
            if let Ok(rows) = stmt.query_map([&person.id], |r| {
                let json_str: String = r.get(8)?;
                let note = serde_json::from_str::<serde_json::Value>(&json_str)
                    .ok()
                    .and_then(|v| {
                        v.get("NOTE").and_then(|n| {
                            n.as_str()
                                .map(str::to_string)
                                .or_else(|| n.get("_val").and_then(|x| x.as_str()).map(str::to_string))
                        })
                    });
                Ok(Tier3EventDto {
                    id: r.get(0)?,
                    tag: r.get(1)?,
                    event_kind: r.get(2)?,
                    event_type: r.get(3)?,
                    value_text: r.get(4)?,
                    date_str: r.get(5)?,
                    place: r.get(6)?,
                    restriction: r.get(7)?,
                    notes: note,
                })
            }) {
                for ev in rows.flatten() {
                    if !self.allow_resn_in_tier3 && has_privacy_restriction(ev.restriction.as_deref()) {
                        continue;
                    }
                    events.push(ev);
                }
            }
        }

        let mut external_ids = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare(
            "SELECT id, kind, value, type_uri
             FROM external_ids
             WHERE owner_id = ?1 AND owner_type = 'INDI'
             ORDER BY id ASC",
        ) {
            if let Ok(rows) = stmt.query_map([&person.id], |r| {
                Ok(Tier3ExternalIdDto {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    value: r.get(2)?,
                    type_uri: r.get(3)?,
                })
            }) {
                for exid in rows.flatten() {
                    external_ids.push(exid);
                }
            }
        }

        Ok(ScopedResult {
            data: Some(Tier3FullPersonDto {
                person_token,
                real_id: person.id.clone(),
                privacy_class: class,
                restriction: person.restriction.clone(),
                given_name: person.given_name.clone(),
                surname: person.surname.clone(),
                sex: person.sex.clone(),
                birth_date: person.birth_date.clone(),
                birth_place: person.birth_place.clone(),
                death_date: person.death_date.clone(),
                death_place: person.death_place.clone(),
                notes,
                events,
                external_ids,
                parent_ids: person.parent_ids.clone(),
                spouse_ids: person.spouses.iter().map(|s| s.id.clone()).collect(),
                child_ids: person.children_ids.clone(),
            }),
            records_returned: 1,
            redacted_living_count: 0,
            redacted_resn_count: 0,
        })
    }
}

// ============================================================================
// Security-, Canary-, PStG- & Audit-Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_in_memory_database;

    fn seed_canary_db() -> Connection {
        let conn = init_in_memory_database().unwrap();
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, restriction, json_data)
            VALUES
                -- Lebende Person mit sensitiver NOTE und EXID
                ('I_LIVING', 'I_LIVING', 'KlaraCanary', 'LebendNachname', 'F',
                 '14 MAY 1990', 'Geheimstraße 7, 48143 Münster, Deutschland', NULL, NULL, NULL,
                 '{\"NOTE\": \"SENSITIVE_LIVING_NOTE_CANARY\"}'),
                -- RESN: PRIVACY Person (selbst mit historischem Datum muss sie gesperrt bleiben!)
                ('I_RESN', 'I_RESN', 'ViktorResn', 'GesperrtNachname', 'M',
                 '01 JAN 1850', 'Archivgasse 1, Berlin, Deutschland', '02 FEB 1910', 'Berlin, Deutschland', 'PRIVACY',
                 '{\"NOTE\": \"SENSITIVE_RESN_NOTE_CANARY\"}'),
                -- Person ohne jegliches Datum (immer konservativ geschützt)
                ('I_NODATE', 'I_NODATE', 'UnbekanntCanary', 'OhneDatum', 'M',
                 NULL, 'Unbekanntort', NULL, NULL, NULL,
                 '{\"NOTE\": \"SENSITIVE_NODATE_NOTE_CANARY\"}'),
                -- Historischer Vorfahr (* 1840 / † 1905) mit NOTE
                ('I_HIST', 'I_HIST', 'JohannHistorisch', 'Altvorfahr', 'M',
                 '12 MAR 1840', 'Münster, Deutschland', '19 NOV 1905', 'Münster, Deutschland', NULL,
                 '{\"NOTE\": \"HISTORICAL_NOTE_CANARY_MUST_STAY_OUT_OF_2B\"}'),
                -- Zweiter historischer Vorfahr (Ehepartner, > 80 J. Ehe)
                ('I_HIST_WIFE', 'I_HIST_WIFE', 'AnnaHistorisch', 'Altvorfahr', 'F',
                 '05 JUN 1842', 'Münster, Deutschland', '20 APR 1912', 'Münster, Deutschland', NULL,
                 '{}');

            -- Historische Ehe (1865 -> > 80 J.)
            INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, marriage_place, is_divorced, json_data)
            VALUES
                ('F_HIST', 'F_HIST', 'I_HIST', 'I_HIST_WIFE', '10 MAY 1865', 'Münster, Deutschland', 0, '{}'),
                -- Familie zwischen historischem Vorfahr und lebender Person (Kind)
                ('F_MIXED', 'F_MIXED', 'I_HIST', 'I_LIVING', '10 MAY 1995', 'Münster, Deutschland', 0, '{}');

            -- Lebende Person als Kind des historischen Vorfahren (darf in Tier 2b nur maskiert erscheinen)
            INSERT INTO parent_child (family_id, child_id)
            VALUES ('F_HIST', 'I_LIVING');

            INSERT INTO events (id, owner_id, owner_type, tag, event_kind, date_str, place, json_data)
            VALUES
                ('EV_HIST_OCC', 'I_HIST', 'INDI', 'OCCU', 'attribute', '1875', 'Münster', '{\"NOTE\": \"EVENT_NOTE_CANARY\"}'),
                ('EV_HIST_RESN', 'I_HIST', 'INDI', 'BURI', 'event', '22 NOV 1905', 'Geheimfriedhof', '{}');
            UPDATE events SET restriction = 'CONFIDENTIAL' WHERE id = 'EV_HIST_RESN';

            INSERT INTO external_ids (id, owner_id, owner_type, kind, value, type_uri)
            VALUES ('EX_LIVING', 'I_LIVING', 'INDI', 'EXID', 'CANARY-EXID-99999', 'https://example.org');
            ",
        )
        .unwrap();
        conn
    }

    #[test]
    fn test_zero_pii_and_tier_canary_assertions() {
        let conn = seed_canary_db();
        let current_year = 2026;

        let forbidden_all_cloud = [
            "KlaraCanary",
            "LebendNachname",
            "14 MAY 1990",
            "Geheimstraße 7",
            "SENSITIVE_LIVING_NOTE_CANARY",
            "ViktorResn",
            "GesperrtNachname",
            "01 JAN 1850",
            "02 FEB 1910",
            "SENSITIVE_RESN_NOTE_CANARY",
            "UnbekanntCanary",
            "OhneDatum",
            "SENSITIVE_NODATE_NOTE_CANARY",
            "CANARY-EXID-99999",
            "EVENT_NOTE_CANARY",
        ];

        // --- Tier 1: Zero-PII aggregierte Statistiken ---
        let tier1_res = ScopedDataFacade::new(&conn, McpAccessTier::Tier1AnonymizedAnalytics, current_year)
            .get_tier1_tree_stats()
            .unwrap();
        let tier1_json = serde_json::to_string(&tier1_res.data).unwrap();
        for needle in forbidden_all_cloud {
            assert!(!tier1_json.contains(needle), "Tier 1 leak detected: {}", needle);
        }
        assert!(!tier1_json.contains("JohannHistorisch"));
        assert!(!tier1_json.contains("Altvorfahr"));
        assert!(!tier1_json.contains("1840"));
        assert!(!tier1_json.contains("HISTORICAL_NOTE_CANARY_MUST_STAY_OUT_OF_2B"));
        assert_eq!(tier1_res.data.total_individuals, 5);
        assert_eq!(tier1_res.data.privacy_breakdown.historically_public, 2);
        assert_eq!(tier1_res.data.privacy_breakdown.protected_living_or_unknown, 2);
        assert_eq!(tier1_res.data.privacy_breakdown.protected_resn, 1);

        // --- Tier 2: Pseudonymisierte Domänensicht ---
        let tier2_res = ScopedDataFacade::new(&conn, McpAccessTier::Tier2PseudonymizedDomain, current_year)
            .list_tier2_persons()
            .unwrap();
        let tier2_json = serde_json::to_string(&tier2_res.data).unwrap();
        for needle in forbidden_all_cloud {
            assert!(!tier2_json.contains(needle), "Tier 2 leak detected: {}", needle);
        }
        assert!(!tier2_json.contains("JohannHistorisch"));
        assert!(!tier2_json.contains("Altvorfahr"));
        assert!(!tier2_json.contains("12 MAR 1840"));
        assert!(!tier2_json.contains("19 NOV 1905"));
        assert!(!tier2_json.contains("HISTORICAL_NOTE_CANARY_MUST_STAY_OUT_OF_2B"));
        assert_eq!(tier2_res.records_returned, 5);
        assert_eq!(tier2_res.redacted_living_count, 2);
        assert_eq!(tier2_res.redacted_resn_count, 1);

        // Lebende Person hat nur Jahrzehnt (kein exaktes Jahr, keine Straße), RESN gar kein Datum/Region
        let living_t2 = ScopedDataFacade::new(&conn, McpAccessTier::Tier2PseudonymizedDomain, current_year)
            .get_tier2_person("I_LIVING")
            .unwrap()
            .data
            .unwrap();
        assert_eq!(living_t2.birth_year, None);
        assert_eq!(living_t2.birth_decade.as_deref(), Some("1990s"));
        assert_eq!(living_t2.birth_region.as_deref(), Some("Deutschland"));

        let resn_t2 = ScopedDataFacade::new(&conn, McpAccessTier::Tier2PseudonymizedDomain, current_year)
            .get_tier2_person("I_RESN")
            .unwrap()
            .data
            .unwrap();
        assert_eq!(resn_t2.privacy_class, PrivacyClassification::ProtectedResn);
        assert_eq!(resn_t2.birth_year, None);
        assert_eq!(resn_t2.birth_decade, None);
        assert_eq!(resn_t2.birth_region, None);
        assert_eq!(resn_t2.sex, None);

        // --- Tier 2b: Nur HistoricallyPublic, lebende Verwandte maskiert, KEINE NOTEs ---
        let tier2b_res = ScopedDataFacade::new(&conn, McpAccessTier::Tier2bHistoricalPublic, current_year)
            .list_tier2b_historical_persons()
            .unwrap();
        let tier2b_json = serde_json::to_string(&tier2b_res.data).unwrap();
        for needle in forbidden_all_cloud {
            assert!(!tier2b_json.contains(needle), "Tier 2b leak detected: {}", needle);
        }
        assert!(
            !tier2b_json.contains("HISTORICAL_NOTE_CANARY_MUST_STAY_OUT_OF_2B"),
            "Tier 2b darf keine NOTE-Freitexte enthalten"
        );
        assert!(
            !tier2b_json.contains("Geheimfriedhof"),
            "Tier 2b darf keine CONFIDENTIAL-Ereignisse enthalten"
        );
        assert!(tier2b_json.contains("JohannHistorisch"));
        assert!(tier2b_json.contains("AnnaHistorisch"));
        assert!(tier2b_json.contains("10 MAY 1865"));
        assert!(tier2b_json.contains("[Geschützt: p"));
        assert_eq!(tier2b_res.records_returned, 2);
        assert_eq!(tier2b_res.redacted_living_count, 2);
        assert_eq!(tier2b_res.redacted_resn_count, 1);

        // Ehe mit lebender Person darf in Tier 2b keine Ehedaten freigeben
        let hist_dto = tier2b_res
            .data
            .iter()
            .find(|p| p.given_name.as_deref() == Some("JohannHistorisch"))
            .unwrap();
        assert_eq!(hist_dto.events.len(), 1);
        assert_eq!(hist_dto.events[0].tag, "OCCU");
        assert!(hist_dto.children.iter().any(|c| matches!(c, Tier2bRelativeRef::Masked { .. })));
        let public_spouse = hist_dto
            .spouses
            .iter()
            .find(|s| matches!(s.partner, Tier2bRelativeRef::Public { .. }))
            .unwrap();
        assert_eq!(public_spouse.marriage_date.as_deref(), Some("10 MAY 1865"));
        let masked_spouse = hist_dto
            .spouses
            .iter()
            .find(|s| matches!(s.partner, Tier2bRelativeRef::Masked { .. }))
            .unwrap();
        assert_eq!(masked_spouse.marriage_date, None);
        assert_eq!(masked_spouse.marriage_place, None);

        // --- Tier-Durchsetzung: Tier 0 darf keine Tier 1/2/2b/3 Daten lesen ---
        assert!(ScopedDataFacade::new(&conn, McpAccessTier::Tier0ZeroPii, current_year)
            .get_tier1_tree_stats()
            .is_err());
        assert!(ScopedDataFacade::new(&conn, McpAccessTier::Tier1AnonymizedAnalytics, current_year)
            .list_tier2_persons()
            .is_err());
        assert!(ScopedDataFacade::new(&conn, McpAccessTier::Tier2PseudonymizedDomain, current_year)
            .list_tier2b_historical_persons()
            .is_err());
        assert!(ScopedDataFacade::new(&conn, McpAccessTier::Tier2bHistoricalPublic, current_year)
            .get_tier3_full_person("I_LIVING")
            .is_err());

        // --- Tier 3: Lokaler Vollzugriff respektiert RESN ohne explizite Freigabe ---
        let t3_resn_blocked = ScopedDataFacade::new(&conn, McpAccessTier::Tier3FullLocal, current_year)
            .get_tier3_full_person("I_RESN")
            .unwrap();
        assert!(t3_resn_blocked.data.is_none());
        assert_eq!(t3_resn_blocked.redacted_resn_count, 1);

        let t3_living = ScopedDataFacade::new(&conn, McpAccessTier::Tier3FullLocal, current_year)
            .get_tier3_full_person("I_LIVING")
            .unwrap()
            .data
            .unwrap();
        assert_eq!(t3_living.notes, vec!["SENSITIVE_LIVING_NOTE_CANARY"]);
        assert_eq!(t3_living.external_ids.len(), 1);
    }

    #[test]
    fn test_pstg_boundary_and_date_expression_edge_cases() {
        let now = 2026;

        // Exakte Tod-Frist: > 30 Jahre
        assert_eq!(
            classify_person_fields_privacy(None, None, Some("1996"), now),
            PrivacyClassification::ProtectedLivingOrUnknown,
            "exakt 30 J. Tod ist noch geschützt"
        );
        assert_eq!(
            classify_person_fields_privacy(None, None, Some("1995"), now),
            PrivacyClassification::HistoricallyPublic,
            "31 J. Tod ist frei"
        );

        // Exakte Geburt-Frist: > 110 Jahre
        assert_eq!(
            classify_person_fields_privacy(None, Some("1916"), None, now),
            PrivacyClassification::ProtectedLivingOrUnknown,
            "exakt 110 J. Geburt ist noch geschützt"
        );
        assert_eq!(
            classify_person_fields_privacy(None, Some("1915"), None, now),
            PrivacyClassification::HistoricallyPublic,
            "111 J. Geburt ist frei"
        );

        // Exakte Ehe-Frist: > 80 Jahre (beide Partner HistoricallyPublic)
        let pub_c = Some(PrivacyClassification::HistoricallyPublic);
        assert!(
            !classify_family_marriage_public(pub_c, pub_c, Some("1946"), None, now),
            "exakt 80 J. Ehe ist noch geschützt"
        );
        assert!(
            classify_family_marriage_public(pub_c, pub_c, Some("1945"), None, now),
            "81 J. Ehe ist frei"
        );
        assert!(
            !classify_family_marriage_public(
                pub_c,
                Some(PrivacyClassification::ProtectedLivingOrUnknown),
                Some("1900"),
                None,
                now
            ),
            "Ehe mit geschütztem Partner bleibt gesperrt"
        );
        assert!(
            !classify_family_marriage_public(pub_c, pub_c, Some("1900"), Some("PRIVACY"), now),
            "Familie mit RESN PRIVACY bleibt gesperrt"
        );

        // ABT / BET / AFT / BEF / Freitext / leer
        assert_eq!(
            classify_person_fields_privacy(None, Some("ABT 1915"), None, now),
            PrivacyClassification::HistoricallyPublic
        );
        assert_eq!(
            classify_person_fields_privacy(None, Some("ABT 1916"), None, now),
            PrivacyClassification::ProtectedLivingOrUnknown
        );
        assert_eq!(
            classify_person_fields_privacy(None, None, Some("BET 1880 AND 1998"), now),
            PrivacyClassification::ProtectedLivingOrUnknown,
            "BET muss anhand des jüngsten Jahres (1998) geprüft werden"
        );
        assert_eq!(
            classify_person_fields_privacy(None, None, Some("BET 1880 AND 1995"), now),
            PrivacyClassification::HistoricallyPublic
        );
        assert_eq!(
            classify_person_fields_privacy(None, Some("AFT 1880"), None, now),
            PrivacyClassification::ProtectedLivingOrUnknown,
            "AFT ist nach oben offen und immer geschützt"
        );
        assert_eq!(
            classify_person_fields_privacy(None, None, Some("AFT 1900"), now),
            PrivacyClassification::ProtectedLivingOrUnknown
        );
        assert_eq!(
            classify_person_fields_privacy(None, Some("BEF 1915"), None, now),
            PrivacyClassification::HistoricallyPublic
        );
        assert_eq!(
            classify_person_fields_privacy(None, Some("Sommer 1920"), None, now),
            PrivacyClassification::ProtectedLivingOrUnknown,
            "Freitext-Datum ist konservativ geschützt"
        );
        assert_eq!(
            classify_person_fields_privacy(None, Some("(ca. 1890)"), None, now),
            PrivacyClassification::ProtectedLivingOrUnknown,
            "GEDCOM-Phrase ist konservativ geschützt"
        );
        assert_eq!(
            classify_person_fields_privacy(None, None, None, now),
            PrivacyClassification::ProtectedLivingOrUnknown
        );
        assert_eq!(
            classify_person_fields_privacy(None, Some(""), Some("   "), now),
            PrivacyClassification::ProtectedLivingOrUnknown
        );

        // RESN: PRIVACY / CONFIDENTIAL vs. LOCKED
        assert_eq!(
            classify_person_fields_privacy(Some("PRIVACY"), Some("1800"), Some("1860"), now),
            PrivacyClassification::ProtectedResn
        );
        assert_eq!(
            classify_person_fields_privacy(Some("LOCKED, CONFIDENTIAL"), Some("1800"), Some("1860"), now),
            PrivacyClassification::ProtectedResn
        );
        assert_eq!(
            classify_person_fields_privacy(Some("LOCKED"), Some("1800"), Some("1860"), now),
            PrivacyClassification::HistoricallyPublic,
            "LOCKED allein ist keine Datenschutzsperre"
        );
    }

    #[test]
    fn test_mcp_token_vault_stability_and_resolution() {
        let conn = init_in_memory_database().unwrap();
        let p1 = get_or_create_mcp_token(&conn, "person", "I1").unwrap();
        let p1_again = get_or_create_mcp_token(&conn, "person", "I1").unwrap();
        let p2 = get_or_create_mcp_token(&conn, "person", "I2").unwrap();
        let f1 = get_or_create_mcp_token(&conn, "family", "F1").unwrap();
        let b1 = get_or_create_mcp_token(&conn, "branch", "B1").unwrap();
        let t1 = get_or_create_mcp_token(&conn, "task", "T1").unwrap();

        assert_eq!(p1, "p1");
        assert_eq!(p1_again, "p1");
        assert_eq!(p2, "p2");
        assert_eq!(f1, "f1");
        assert_eq!(b1, "b1");
        assert_eq!(t1, "t1");
        assert_eq!(resolve_mcp_token(&conn, "person", "p2").unwrap().as_deref(), Some("I2"));
        assert_eq!(lookup_mcp_token(&conn, "person", "UNKNOWN").unwrap(), None);
        assert!(get_or_create_mcp_token(&conn, "invalid", "X1").is_err());
    }

    #[test]
    fn test_audit_log_roundtrip_and_exports() {
        let conn = init_in_memory_database().unwrap();
        let id1 = record_mcp_audit_entry(
            &conn,
            &NewMcpAuditEntry {
                client_profile_id: "prof_1",
                client_profile_name: "Claude Desktop",
                tool_name: "tree_get_anonymized_overview",
                tier_used: McpAccessTier::Tier1AnonymizedAnalytics,
                records_returned: 1,
                redacted_living_count: 14,
                redacted_resn_count: 2,
                status: "ok",
                detail: Some("Abruf, mit \"Anführungszeichen\""),
            },
        )
        .unwrap();
        let id2 = record_mcp_audit_entry(
            &conn,
            &NewMcpAuditEntry {
                client_profile_id: "prof_1",
                client_profile_name: "Claude Desktop",
                tool_name: "media_get_local_asset_base64",
                tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                records_returned: 0,
                redacted_living_count: 0,
                redacted_resn_count: 0,
                status: "denied_tier",
                detail: None,
            },
        )
        .unwrap();
        assert!(id2 > id1);

        let all = list_mcp_audit_entries(&conn, None).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].id, id2);
        assert_eq!(all[0].status, "denied_tier");
        assert_eq!(all[1].redacted_living_count, 14);
        assert_eq!(all[1].redacted_resn_count, 2);

        let limited = list_mcp_audit_entries(&conn, Some(1)).unwrap();
        assert_eq!(limited.len(), 1);
        assert_eq!(limited[0].id, id2);

        let json_out = export_mcp_audit_log_json(&conn, None).unwrap();
        let parsed: Vec<McpAuditEntryDto> = serde_json::from_str(&json_out).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[1].tool_name, "tree_get_anonymized_overview");

        let csv_out = export_mcp_audit_log_csv(&conn, None).unwrap();
        assert!(csv_out.starts_with("id,timestamp,client_profile_id,client_profile_name,"));
        assert!(csv_out.contains("denied_tier"));
        assert!(csv_out.contains("\"Abruf, mit \"\"Anführungszeichen\"\"\""));

        let deleted = clear_mcp_audit_log(&conn).unwrap();
        assert_eq!(deleted, 2);
        assert!(list_mcp_audit_entries(&conn, None).unwrap().is_empty());
    }
}
