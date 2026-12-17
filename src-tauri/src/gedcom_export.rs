use chrono::{Datelike, Timelike};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum GedcomExportScope {
    All,
    Descendants {
        person_id: String,
        include_spouses: bool,
    },
    Ancestors {
        person_id: String,
    },
    SpecificList {
        person_ids: Vec<String>,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GedcomExportPreview {
    pub total_persons: usize,
    pub total_families: usize,
    pub preview_text: String,
    pub full_content: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GedcomExportResult {
    pub total_persons: usize,
    pub total_families: usize,
    pub file_path: String,
}

struct IndRecord {
    id: String,
    given_name: Option<String>,
    surname: Option<String>,
    sex: Option<String>,
    birth_date: Option<String>,
    birth_place: Option<String>,
    death_date: Option<String>,
    death_place: Option<String>,
    restriction: Option<String>,
    json_data: String,
}

struct FamRecord {
    id: String,
    husband_id: Option<String>,
    wife_id: Option<String>,
    marriage_date: Option<String>,
    marriage_place: Option<String>,
    marriage_type: Option<String>,
    divorce_date: Option<String>,
    is_divorced: bool,
    is_unmarried: bool,
    is_separated: bool,
    separation_date: Option<String>,
    restriction: Option<String>,
    json_data: String,
}

struct NameRow {
    person_id: String,
    is_primary: bool,
    full_value: Option<String>,
    name_type: Option<String>,
    type_phrase: Option<String>,
    given_name: Option<String>,
    surname: Option<String>,
    prefix: Option<String>,
    nickname: Option<String>,
    surname_prefix: Option<String>,
    suffix: Option<String>,
    lang: Option<String>,
}

struct EventRow {
    id: String,
    owner_id: String,
    owner_type: String,
    tag: String,
    event_kind: String,
    event_type: Option<String>,
    value_text: Option<String>,
    date_str: Option<String>,
    sort_date: Option<String>,
    date_time: Option<String>,
    place: Option<String>,
    place_lat: Option<f64>,
    place_lng: Option<f64>,
    cause: Option<String>,
    age: Option<String>,
    agency: Option<String>,
    restriction: Option<String>,
    json_data: String,
}

struct AssoRow {
    owner_id: String,
    event_id: Option<String>,
    target_person_id: Option<String>,
    target_phrase: Option<String>,
    role: Option<String>,
    role_phrase: Option<String>,
    notes: Option<String>,
}

struct ExtIdRow {
    owner_id: String,
    kind: String,
    value: String,
    type_uri: Option<String>,
}

struct FamcRow {
    family_id: String,
    pedigree: Option<String>,
    pedigree_phrase: Option<String>,
    status: Option<String>,
}

pub fn generate_gedcom(
    conn: &Connection,
    scope: &GedcomExportScope,
) -> Result<(String, usize, usize), String> {
    // 1. Zu exportierende Personen gemäß Scope ermitteln
    let selected_person_ids = resolve_scope_person_ids(conn, scope)?;

    // 2. Familien und Eltern-Kind-Verbindungen laden
    let mut fam_stmt = conn
        .prepare("SELECT id, husband_id, wife_id, marriage_date, marriage_place, marriage_type, divorce_date, is_divorced, is_unmarried, is_separated, separation_date, restriction, json_data FROM families")
        .map_err(|e| e.to_string())?;
    let fam_iter = fam_stmt
        .query_map([], |r| {
            Ok(FamRecord {
                id: r.get(0)?,
                husband_id: r.get(1)?,
                wife_id: r.get(2)?,
                marriage_date: r.get(3)?,
                marriage_place: r.get(4)?,
                marriage_type: r.get(5)?,
                divorce_date: r.get(6)?,
                is_divorced: r.get(7)?,
                is_unmarried: r.get(8)?,
                is_separated: r.get(9)?,
                separation_date: r.get(10)?,
                restriction: r.get(11)?,
                json_data: r.get(12)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut families: Vec<FamRecord> = Vec::new();
    for f in fam_iter {
        families.push(f.map_err(|e| e.to_string())?);
    }

    let mut pc_stmt = conn
        .prepare("SELECT family_id, child_id, pedigree, pedigree_phrase, status FROM parent_child")
        .map_err(|e| e.to_string())?;
    let pc_iter = pc_stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut family_children: HashMap<String, Vec<String>> = HashMap::new();
    let mut person_fams: HashMap<String, Vec<String>> = HashMap::new();
    let mut person_famc: HashMap<String, Vec<FamcRow>> = HashMap::new();

    for f in &families {
        if let Some(ref h) = f.husband_id {
            person_fams.entry(h.clone()).or_default().push(f.id.clone());
        }
        if let Some(ref w) = f.wife_id {
            person_fams.entry(w.clone()).or_default().push(f.id.clone());
        }
    }

    for res in pc_iter {
        let (fam_id, child_id, pedigree, pedigree_phrase, status) = res.map_err(|e| e.to_string())?;
        family_children
            .entry(fam_id.clone())
            .or_default()
            .push(child_id.clone());
        person_famc.entry(child_id).or_default().push(FamcRow {
            family_id: fam_id,
            pedigree,
            pedigree_phrase,
            status,
        });
    }

    // Strukturierte GEDCOM-7.0-Tabellen vorladen
    let mut names_by_person: HashMap<String, Vec<NameRow>> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT person_id, is_primary, full_value, name_type, type_phrase, given_name, surname, prefix, nickname, surname_prefix, suffix, lang
         FROM person_names ORDER BY is_primary DESC, sort_order ASC",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok(NameRow {
                person_id: r.get(0)?,
                is_primary: r.get::<_, i64>(1)? != 0,
                full_value: r.get(2)?,
                name_type: r.get(3)?,
                type_phrase: r.get(4)?,
                given_name: r.get(5)?,
                surname: r.get(6)?,
                prefix: r.get(7)?,
                nickname: r.get(8)?,
                surname_prefix: r.get(9)?,
                suffix: r.get(10)?,
                lang: r.get(11)?,
            })
        }) {
            for row in rows.flatten() {
                names_by_person
                    .entry(row.person_id.clone())
                    .or_default()
                    .push(row);
            }
        }
    }

    let mut indi_events: HashMap<String, Vec<EventRow>> = HashMap::new();
    let mut fam_events: HashMap<String, Vec<EventRow>> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT id, owner_id, owner_type, tag, event_kind, event_type, value_text, date_str, sort_date, date_time, place, place_lat, place_lng, cause, age, agency, restriction, json_data
         FROM events ORDER BY sort_order ASC, id ASC",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok(EventRow {
                id: r.get(0)?,
                owner_id: r.get(1)?,
                owner_type: r.get(2)?,
                tag: r.get(3)?,
                event_kind: r.get(4)?,
                event_type: r.get(5)?,
                value_text: r.get(6)?,
                date_str: r.get(7)?,
                sort_date: r.get(8)?,
                date_time: r.get(9)?,
                place: r.get(10)?,
                place_lat: r.get(11)?,
                place_lng: r.get(12)?,
                cause: r.get(13)?,
                age: r.get(14)?,
                agency: r.get(15)?,
                restriction: r.get(16)?,
                json_data: r.get(17)?,
            })
        }) {
            for row in rows.flatten() {
                if row.owner_type == "FAM" {
                    fam_events.entry(row.owner_id.clone()).or_default().push(row);
                } else {
                    indi_events
                        .entry(row.owner_id.clone())
                        .or_default()
                        .push(row);
                }
            }
        }
    }

    let mut indi_assos: HashMap<String, Vec<AssoRow>> = HashMap::new();
    let mut event_assos: HashMap<String, Vec<AssoRow>> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT owner_id, event_id, target_person_id, target_phrase, role, role_phrase, notes FROM associations",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok(AssoRow {
                owner_id: r.get(0)?,
                event_id: r.get(1)?,
                target_person_id: r.get(2)?,
                target_phrase: r.get(3)?,
                role: r.get(4)?,
                role_phrase: r.get(5)?,
                notes: r.get(6)?,
            })
        }) {
            for row in rows.flatten() {
                if let Some(ref eid) = row.event_id {
                    event_assos.entry(eid.clone()).or_default().push(row);
                } else {
                    indi_assos
                        .entry(row.owner_id.clone())
                        .or_default()
                        .push(row);
                }
            }
        }
    }

    let mut ext_ids_by_person: HashMap<String, Vec<ExtIdRow>> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT owner_id, kind, value, type_uri FROM external_ids WHERE owner_type = 'INDI'",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok(ExtIdRow {
                owner_id: r.get(0)?,
                kind: r.get(1)?,
                value: r.get(2)?,
                type_uri: r.get(3)?,
            })
        }) {
            for row in rows.flatten() {
                ext_ids_by_person
                    .entry(row.owner_id.clone())
                    .or_default()
                    .push(row);
            }
        }
    }

    // Eine Familie wird exportiert, wenn mindestens ein Beteiligter in den exportierten Personen ist
    let mut selected_family_ids = HashSet::new();
    for f in &families {
        let h_in = f
            .husband_id
            .as_ref()
            .is_some_and(|h| selected_person_ids.contains(h));
        let w_in = f
            .wife_id
            .as_ref()
            .is_some_and(|w| selected_person_ids.contains(w));
        let mut child_in = false;
        if let Some(children) = family_children.get(&f.id) {
            child_in = children.iter().any(|c| selected_person_ids.contains(c));
        }

        if h_in || w_in || child_in {
            selected_family_ids.insert(f.id.clone());
        }
    }

    // 3. Personen laden und sortieren
    let mut ind_stmt = conn
        .prepare("SELECT id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, restriction, json_data FROM individuals ORDER BY surname, given_name, id")
        .map_err(|e| e.to_string())?;
    let ind_iter = ind_stmt
        .query_map([], |r| {
            Ok(IndRecord {
                id: r.get(0)?,
                given_name: r.get(1)?,
                surname: r.get(2)?,
                sex: r.get(3)?,
                birth_date: r.get(4)?,
                birth_place: r.get(5)?,
                death_date: r.get(6)?,
                death_place: r.get(7)?,
                restriction: r.get(8)?,
                json_data: r.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut individuals: Vec<IndRecord> = Vec::new();
    for ind in ind_iter {
        let record = ind.map_err(|e| e.to_string())?;
        if selected_person_ids.contains(&record.id) {
            individuals.push(record);
        }
    }

    // 4. GEDCOM String zusammenbauen
    let mut out = String::with_capacity(64 * 1024);

    // 4.1 Header
    let now = chrono::Local::now();
    let month_str = match now.month() {
        1 => "JAN",
        2 => "FEB",
        3 => "MAR",
        4 => "APR",
        5 => "MAY",
        6 => "JUN",
        7 => "JUL",
        8 => "AUG",
        9 => "SEP",
        10 => "OCT",
        11 => "NOV",
        12 => "DEC",
        _ => "JAN",
    };
    let date_str = format!("{} {} {}", now.day(), month_str, now.year());
    let time_str = format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second());

    out.push_str("0 HEAD\n");
    out.push_str("1 GEDC\n");
    out.push_str("2 VERS 7.0\n");
    out.push_str("1 SOUR LINEAGEGRAPH\n");
    out.push_str(&format!("2 VERS {}\n", env!("CARGO_PKG_VERSION")));
    out.push_str("2 NAME LineageGraph\n");
    out.push_str(&format!("1 DATE {}\n", date_str));
    out.push_str(&format!("2 TIME {}\n", time_str));

    // Erweiterungs-Tags (_...) für 1 SCHMA sammeln
    let mut ext_tags = BTreeSet::new();
    for ind in &individuals {
        collect_extension_tags(&ind.json_data, false, &mut ext_tags);
    }
    for f in &families {
        if selected_family_ids.contains(&f.id) {
            collect_extension_tags(&f.json_data, true, &mut ext_tags);
        }
    }
    if !ext_tags.is_empty() {
        out.push_str("1 SCHMA\n");
        for tag in ext_tags {
            out.push_str(&format!(
                "2 TAG {} https://lineagegraph.app/gedcom/ext/{}\n",
                tag, tag
            ));
        }
    }

    // 4.2 Individuals
    for ind in &individuals {
        out.push_str(&format!("0 @{}@ INDI\n", ind.id));

        if let Some(ref resn) = ind.restriction {
            if !resn.trim().is_empty() {
                push_gedcom7_line(&mut out, 1, "RESN", resn.trim());
            }
        }

        // Namen: aus person_names (mehrfach + TYPE/Teile) oder Fallback aus Spalten
        let emit_primary_from_columns = |out: &mut String, ind: &IndRecord| {
            let given = ind.given_name.as_deref().unwrap_or("").trim();
            let surname = ind.surname.as_deref().unwrap_or("").trim();
            if !given.is_empty() || !surname.is_empty() {
                let full_name = format!("{} /{}/", given, surname);
                push_gedcom7_line(out, 1, "NAME", &full_name);
                if !given.is_empty() {
                    push_gedcom7_line(out, 2, "GIVN", given);
                }
                if !surname.is_empty() {
                    push_gedcom7_line(out, 2, "SURN", surname);
                }
            }
        };

        if let Some(p_names) = names_by_person.get(&ind.id) {
            if !p_names.iter().any(|nm| nm.is_primary) {
                emit_primary_from_columns(&mut out, ind);
            }
            for nm in p_names {
                let g = nm.given_name.as_deref().unwrap_or("").trim();
                let s = nm.surname.as_deref().unwrap_or("").trim();
                let full = nm
                    .full_value
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .map(String::from)
                    .unwrap_or_else(|| format!("{} /{}/", g, s));
                push_gedcom7_line(&mut out, 1, "NAME", &full);
                if let Some(ref nt) = nm.name_type {
                    push_gedcom7_line(&mut out, 2, "TYPE", nt);
                    if let Some(ref tp) = nm.type_phrase {
                        push_gedcom7_line(&mut out, 3, "PHRASE", tp);
                    }
                }
                if let Some(ref v) = nm.prefix {
                    push_gedcom7_line(&mut out, 2, "NPFX", v);
                }
                if !g.is_empty() {
                    push_gedcom7_line(&mut out, 2, "GIVN", g);
                }
                if let Some(ref v) = nm.nickname {
                    push_gedcom7_line(&mut out, 2, "NICK", v);
                }
                if let Some(ref v) = nm.surname_prefix {
                    push_gedcom7_line(&mut out, 2, "SPFX", v);
                }
                if !s.is_empty() {
                    push_gedcom7_line(&mut out, 2, "SURN", s);
                }
                if let Some(ref v) = nm.suffix {
                    push_gedcom7_line(&mut out, 2, "NSFX", v);
                }
                if let Some(ref v) = nm.lang {
                    push_gedcom7_line(&mut out, 2, "LANG", v);
                }
            }
        } else {
            emit_primary_from_columns(&mut out, ind);
        }

        if let Some(ref sex) = ind.sex {
            let s = sex.trim().to_ascii_uppercase();
            if matches!(s.as_str(), "M" | "F" | "X" | "U") {
                out.push_str(&format!("1 SEX {}\n", s));
            }
        }

        // Strukturierte Ereignisse, Attribute & NO-Aussagen
        let mut emitted_event_tags: HashSet<String> = HashSet::new();
        if let Some(evs) = indi_events.get(&ind.id) {
            let has_birt = evs.iter().any(|e| e.event_kind == "event" && e.tag == "BIRT");
            let has_deat = evs.iter().any(|e| e.event_kind == "event" && e.tag == "DEAT");
            if !has_birt && (ind.birth_date.is_some() || ind.birth_place.is_some()) {
                out.push_str("1 BIRT\n");
                if let Some(ref d) = ind.birth_date {
                    push_gedcom7_date(&mut out, 2, d);
                }
                if let Some(ref p) = ind.birth_place {
                    if !p.trim().is_empty() {
                        push_gedcom7_line(&mut out, 2, "PLAC", p.trim());
                    }
                }
            }
            if !has_deat && (ind.death_date.is_some() || ind.death_place.is_some()) {
                out.push_str("1 DEAT\n");
                if let Some(ref d) = ind.death_date {
                    push_gedcom7_date(&mut out, 2, d);
                }
                if let Some(ref p) = ind.death_place {
                    if !p.trim().is_empty() {
                        push_gedcom7_line(&mut out, 2, "PLAC", p.trim());
                    }
                }
            }
            for ev in evs {
                emit_structured_event(&mut out, ev, &event_assos, &selected_person_ids);
                if ev.event_kind == "non_event" {
                    emitted_event_tags.insert("NO".to_string());
                } else {
                    emitted_event_tags.insert(ev.tag.to_uppercase());
                }
            }
        } else {
            if ind.birth_date.is_some() || ind.birth_place.is_some() {
                out.push_str("1 BIRT\n");
                if let Some(ref d) = ind.birth_date {
                    push_gedcom7_date(&mut out, 2, d);
                }
                if let Some(ref p) = ind.birth_place {
                    if !p.trim().is_empty() {
                        push_gedcom7_line(&mut out, 2, "PLAC", p.trim());
                    }
                }
            }
            if ind.death_date.is_some() || ind.death_place.is_some() {
                out.push_str("1 DEAT\n");
                if let Some(ref d) = ind.death_date {
                    push_gedcom7_date(&mut out, 2, d);
                }
                if let Some(ref p) = ind.death_place {
                    if !p.trim().is_empty() {
                        push_gedcom7_line(&mut out, 2, "PLAC", p.trim());
                    }
                }
            }
        }

        // Personen-Assoziationen (ASSO + ROLE)
        if let Some(assos) = indi_assos.get(&ind.id) {
            emitted_event_tags.insert("ASSO".to_string());
            for a in assos {
                emit_association(&mut out, 1, a, &selected_person_ids);
            }
        }

        // Externe IDs (EXID, REFN, UID)
        if let Some(exts) = ext_ids_by_person.get(&ind.id) {
            for ext in exts {
                match ext.kind.as_str() {
                    "EXID" => {
                        emitted_event_tags.insert("EXID".to_string());
                        push_gedcom7_line(&mut out, 1, "EXID", &ext.value);
                        if let Some(ref uri) = ext.type_uri {
                            push_gedcom7_line(&mut out, 2, "TYPE", uri);
                        }
                    }
                    "REFN" => {
                        emitted_event_tags.insert("REFN".to_string());
                        push_gedcom7_line(&mut out, 1, "REFN", &ext.value);
                        if let Some(ref uri) = ext.type_uri {
                            push_gedcom7_line(&mut out, 2, "TYPE", uri);
                        }
                    }
                    "UID" => {
                        if let Ok(parsed_uuid) = uuid::Uuid::parse_str(ext.value.trim()) {
                            emitted_event_tags.insert("UID".to_string());
                            emitted_event_tags.insert("_UID".to_string());
                            out.push_str(&format!("1 UID {}\n", parsed_uuid.hyphenated()));
                        }
                    }
                    _ => {}
                }
            }
        }

        // FAMS Links
        if let Some(fams) = person_fams.get(&ind.id) {
            for fid in fams {
                if selected_family_ids.contains(fid) {
                    out.push_str(&format!("1 FAMS @{}@\n", fid));
                }
            }
        }

        // FAMC Links inkl. PEDI & STAT
        if let Some(famc) = person_famc.get(&ind.id) {
            for link in famc {
                if selected_family_ids.contains(&link.family_id) {
                    out.push_str(&format!("1 FAMC @{}@\n", link.family_id));
                    if let Some(ref pedi) = link.pedigree {
                        if !pedi.is_empty() && pedi != "BIRTH" {
                            push_gedcom7_line(&mut out, 2, "PEDI", pedi);
                            if let Some(ref phr) = link.pedigree_phrase {
                                push_gedcom7_line(&mut out, 3, "PHRASE", phr);
                            }
                        }
                    }
                    if let Some(ref st) = link.status {
                        if !st.is_empty() {
                            push_gedcom7_line(&mut out, 2, "STAT", st);
                        }
                    }
                }
            }
        }

        // Zusätzliche GEDCOM-Tags aus json_data exportieren (ohne Duplikate aus strukturierten Tabellen)
        emitted_event_tags.insert("RESN".to_string());
        append_json_extra_tags(&mut out, &ind.json_data, false, &emitted_event_tags);
    }

    // 4.3 Families
    for f in &families {
        if !selected_family_ids.contains(&f.id) {
            continue;
        }

        out.push_str(&format!("0 @{}@ FAM\n", f.id));

        if let Some(ref resn) = f.restriction {
            if !resn.trim().is_empty() {
                push_gedcom7_line(&mut out, 1, "RESN", resn.trim());
            }
        }

        if let Some(ref h) = f.husband_id {
            if selected_person_ids.contains(h) {
                out.push_str(&format!("1 HUSB @{}@\n", h));
            }
        }

        if let Some(ref w) = f.wife_id {
            if selected_person_ids.contains(w) {
                out.push_str(&format!("1 WIFE @{}@\n", w));
            }
        }

        if let Some(children) = family_children.get(&f.id) {
            for cid in children {
                if selected_person_ids.contains(cid) {
                    out.push_str(&format!("1 CHIL @{}@\n", cid));
                }
            }
        }

        let mut emitted_fam_tags: HashSet<String> = HashSet::new();
        emitted_fam_tags.insert("RESN".to_string());

        let has_marr_ev = fam_events
            .get(&f.id)
            .is_some_and(|evs| evs.iter().any(|e| e.event_kind == "event" && e.tag == "MARR"));
        let has_div_ev = fam_events
            .get(&f.id)
            .is_some_and(|evs| evs.iter().any(|e| e.event_kind == "event" && e.tag == "DIV"));
        let has_no_marr_ev = fam_events
            .get(&f.id)
            .is_some_and(|evs| evs.iter().any(|e| e.event_kind == "non_event" && e.tag.eq_ignore_ascii_case("MARR")));
        let has_sep_ev = fam_events.get(&f.id).is_some_and(|evs| {
            evs.iter().any(|e| {
                e.event_kind == "event"
                    && e.tag.eq_ignore_ascii_case("EVEN")
                    && e.event_type.as_deref().is_some_and(|t| {
                        t.eq_ignore_ascii_case("separation") || t.eq_ignore_ascii_case("trennung")
                    })
            })
        });

        if f.is_unmarried {
            // Nicht-eheliche Verbindung: 1 NO MARR (kein 1 MARR, kein 1 DIV)
            if !has_no_marr_ev {
                out.push_str("1 NO MARR\n");
            }
            emitted_fam_tags.insert("NO".to_string());
            emitted_fam_tags.insert("MARR".to_string());
            emitted_fam_tags.insert("DIV".to_string());
        } else {
            if !has_marr_ev
                && (f.marriage_date.is_some()
                    || f.marriage_place.is_some()
                    || f.marriage_type.is_some())
            {
                out.push_str("1 MARR\n");
                if let Some(ref mt) = f.marriage_type {
                    if !mt.trim().is_empty() {
                        push_gedcom7_line(&mut out, 2, "TYPE", mt.trim());
                    }
                }
                if let Some(ref m_date) = f.marriage_date {
                    if !m_date.trim().is_empty() {
                        push_gedcom7_date(&mut out, 2, m_date);
                    }
                }
                if let Some(ref mp) = f.marriage_place {
                    if !mp.trim().is_empty() {
                        push_gedcom7_line(&mut out, 2, "PLAC", mp.trim());
                    }
                }
            }

            if !has_div_ev && (f.is_divorced || f.divorce_date.is_some()) {
                out.push_str("1 DIV\n");
                if let Some(ref d_date) = f.divorce_date {
                    if !d_date.trim().is_empty() {
                        push_gedcom7_date(&mut out, 2, d_date);
                    }
                }
            }
        }

        if (f.is_separated || f.separation_date.is_some()) && !has_sep_ev {
            out.push_str("1 EVEN\n");
            out.push_str("2 TYPE Separation\n");
            if let Some(ref s_date) = f.separation_date {
                if !s_date.trim().is_empty() {
                    push_gedcom7_date(&mut out, 2, s_date);
                }
            }
            emitted_fam_tags.insert("EVEN".to_string());
        }

        if let Some(evs) = fam_events.get(&f.id) {
            for ev in evs {
                if f.is_unmarried
                    && ev.event_kind == "event"
                    && (ev.tag.eq_ignore_ascii_case("MARR") || ev.tag.eq_ignore_ascii_case("DIV"))
                {
                    continue;
                }
                if !f.is_unmarried
                    && ev.event_kind == "non_event"
                    && ev.tag.eq_ignore_ascii_case("MARR")
                {
                    continue;
                }
                emit_structured_event(&mut out, ev, &event_assos, &selected_person_ids);
                if ev.event_kind == "non_event" {
                    emitted_fam_tags.insert("NO".to_string());
                } else {
                    emitted_fam_tags.insert(ev.tag.to_uppercase());
                }
            }
        }

        // Zusätzliche Tags der Familie aus json_data exportieren
        append_json_extra_tags(&mut out, &f.json_data, true, &emitted_fam_tags);
    }

    // 4.4 Trailer
    out.push_str("0 TRLR\n");

    let count_persons = individuals.len();
    let count_families = selected_family_ids.len();

    Ok((out, count_persons, count_families))
}

fn escape_gedcom7_value(val: &str) -> String {
    if val.starts_with('@') {
        format!("@{}", val)
    } else {
        val.to_string()
    }
}

fn push_gedcom7_line(out: &mut String, level: u8, tag: &str, value: &str) {
    let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = normalized.split('\n');
    let first = lines.next().unwrap_or("");
    if first.is_empty() {
        out.push_str(&format!("{} {}\n", level, tag));
    } else {
        out.push_str(&format!("{} {} {}\n", level, tag, escape_gedcom7_value(first)));
    }
    for cont_line in lines {
        if cont_line.is_empty() {
            out.push_str(&format!("{} CONT\n", level + 1));
        } else {
            out.push_str(&format!(
                "{} CONT {}\n",
                level + 1,
                escape_gedcom7_value(cont_line)
            ));
        }
    }
}

fn push_gedcom7_date(out: &mut String, level: u8, raw_date: &str) {
    let g7 = crate::gedcom_date::format_for_gedcom7_export(raw_date);
    match (g7.date_value, g7.phrase) {
        (Some(d), Some(p)) => {
            out.push_str(&format!("{} DATE {}\n", level, d));
            push_gedcom7_line(out, level + 1, "PHRASE", &p);
        }
        (Some(d), None) => {
            out.push_str(&format!("{} DATE {}\n", level, d));
        }
        (None, Some(p)) => {
            out.push_str(&format!("{} DATE\n", level));
            push_gedcom7_line(out, level + 1, "PHRASE", &p);
        }
        (None, None) => {}
    }
}

fn extract_uid_str(subval: &serde_json::Value) -> Option<String> {
    subval
        .get("_val")
        .and_then(|v| v.as_str())
        .or_else(|| subval.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn collect_extension_tags(json_str: &str, is_family: bool, out_tags: &mut BTreeSet<String>) {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str) else {
        return;
    };
    let Some(map) = val.as_object() else {
        return;
    };
    let ignored_tags: &[&str] = if is_family {
        &["HUSB", "WIFE", "CHIL", "MARR", "DIV", "ID", "XREF"]
    } else {
        &[
            "NAME", "GIVN", "SURN", "SEX", "BIRT", "DEAT", "FAMS", "FAMC", "ID", "XREF",
        ]
    };

    for (tag, subval) in map {
        let tag_upper = tag.to_uppercase();
        if ignored_tags.contains(&tag_upper.as_str()) {
            continue;
        }
        if tag_upper == "_UID" || tag_upper == "UID" {
            if let Some(u) = extract_uid_str(subval) {
                if uuid::Uuid::parse_str(&u).is_err() {
                    out_tags.insert("_UID".to_string());
                }
            }
            continue;
        }
        if tag_upper.starts_with('_') {
            out_tags.insert(tag_upper.clone());
        }
        if let Some(submap) = subval.as_object() {
            for subtag in submap.keys() {
                if subtag != "_val" {
                    let sub_upper = subtag.to_uppercase();
                    if sub_upper.starts_with('_') {
                        out_tags.insert(sub_upper);
                    }
                }
            }
        }
    }
}

fn format_gedcom_lat(lat: f64) -> String {
    if lat >= 0.0 {
        format!("N{:.6}", lat)
    } else {
        format!("S{:.6}", lat.abs())
    }
}

fn format_gedcom_lng(lng: f64) -> String {
    if lng >= 0.0 {
        format!("E{:.6}", lng)
    } else {
        format!("W{:.6}", lng.abs())
    }
}

fn emit_association(
    out: &mut String,
    level: u8,
    a: &AssoRow,
    selected_person_ids: &HashSet<String>,
) {
    if let Some(ref tid) = a.target_person_id {
        if selected_person_ids.contains(tid) {
            out.push_str(&format!("{} ASSO @{}@\n", level, tid));
        } else {
            out.push_str(&format!("{} ASSO @VOID@\n", level));
        }
    } else {
        out.push_str(&format!("{} ASSO @VOID@\n", level));
    }
    if let Some(ref phr) = a.target_phrase {
        if !phr.trim().is_empty() {
            push_gedcom7_line(out, level + 1, "PHRASE", phr.trim());
        }
    }
    if let Some(ref role) = a.role {
        if !role.trim().is_empty() {
            push_gedcom7_line(out, level + 1, "ROLE", role.trim());
            if let Some(ref rphr) = a.role_phrase {
                if !rphr.trim().is_empty() {
                    push_gedcom7_line(out, level + 2, "PHRASE", rphr.trim());
                }
            }
        }
    }
    if let Some(ref notes) = a.notes {
        if !notes.trim().is_empty() {
            push_gedcom7_line(out, level + 1, "NOTE", notes.trim());
        }
    }
}

fn emit_structured_event(
    out: &mut String,
    ev: &EventRow,
    event_assos: &HashMap<String, Vec<AssoRow>>,
    selected_person_ids: &HashSet<String>,
) {
    if ev.event_kind == "non_event" {
        push_gedcom7_line(out, 1, "NO", &ev.tag.to_uppercase());
    } else if let Some(ref val) = ev.value_text {
        if !val.trim().is_empty() {
            push_gedcom7_line(out, 1, &ev.tag.to_uppercase(), val.trim());
        } else {
            out.push_str(&format!("1 {}\n", ev.tag.to_uppercase()));
        }
    } else {
        out.push_str(&format!("1 {}\n", ev.tag.to_uppercase()));
    }

    if let Some(ref et) = ev.event_type {
        if !et.trim().is_empty() {
            push_gedcom7_line(out, 2, "TYPE", et.trim());
        }
    }
    if let Some(ref d) = ev.date_str {
        if !d.trim().is_empty() {
            push_gedcom7_date(out, 2, d);
            if let Some(ref t) = ev.date_time {
                if !t.trim().is_empty() {
                    push_gedcom7_line(out, 3, "TIME", t.trim());
                }
            }
        }
    }
    if let Some(ref sd) = ev.sort_date {
        if !sd.trim().is_empty() {
            push_gedcom7_line(out, 2, "SDATE", sd.trim());
        }
    }
    if ev.place.is_some() || (ev.place_lat.is_some() && ev.place_lng.is_some()) {
        if let Some(ref p) = ev.place {
            push_gedcom7_line(out, 2, "PLAC", p.trim());
        } else {
            out.push_str("2 PLAC\n");
        }
        if let (Some(lat), Some(lng)) = (ev.place_lat, ev.place_lng) {
            out.push_str("3 MAP\n");
            out.push_str(&format!("4 LATI {}\n", format_gedcom_lat(lat)));
            out.push_str(&format!("4 LONG {}\n", format_gedcom_lng(lng)));
        }
    }
    if let Some(ref c) = ev.cause {
        if !c.trim().is_empty() {
            push_gedcom7_line(out, 2, "CAUS", c.trim());
        }
    }
    if let Some(ref age) = ev.age {
        if !age.trim().is_empty() {
            push_gedcom7_line(out, 2, "AGE", age.trim());
        }
    }
    if let Some(ref agnc) = ev.agency {
        if !agnc.trim().is_empty() {
            push_gedcom7_line(out, 2, "AGNC", agnc.trim());
        }
    }
    if let Some(ref r) = ev.restriction {
        if !r.trim().is_empty() {
            push_gedcom7_line(out, 2, "RESN", r.trim());
        }
    }
    if let Ok(ev_json) = serde_json::from_str::<serde_json::Value>(&ev.json_data) {
        if let Some(note_str) = ev_json.get("notes").and_then(|v| v.as_str()) {
            if !note_str.trim().is_empty() {
                push_gedcom7_line(out, 2, "NOTE", note_str.trim());
            }
        }
    }
    if let Some(assos) = event_assos.get(&ev.id) {
        for a in assos {
            emit_association(out, 2, a, selected_person_ids);
        }
    }
}

fn append_json_extra_tags(
    out: &mut String,
    json_str: &str,
    is_family: bool,
    already_emitted: &HashSet<String>,
) {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str) else {
        return;
    };
    let Some(map) = val.as_object() else {
        return;
    };

    let ignored_tags: &[&str] = if is_family {
        &["HUSB", "WIFE", "CHIL", "MARR", "DIV", "ID", "XREF"]
    } else {
        &[
            "NAME", "GIVN", "SURN", "SEX", "BIRT", "DEAT", "FAMS", "FAMC", "ID", "XREF",
        ]
    };

    let mut uid_emitted = already_emitted.contains("UID");

    for (tag, subval) in map {
        let tag_upper = tag.to_uppercase();
        if ignored_tags.contains(&tag_upper.as_str()) || already_emitted.contains(&tag_upper) {
            continue;
        }

        if tag_upper == "CHAN" {
            if let Some(chan_obj) = subval.as_object() {
                out.push_str("1 CHAN\n");
                if let Some(d) = chan_obj.get("DATE").and_then(|v| v.as_str()) {
                    out.push_str(&format!("2 DATE {}\n", d));
                }
                if let Some(t) = chan_obj.get("TIME").and_then(|v| v.as_str()) {
                    out.push_str(&format!("3 TIME {}\n", t));
                }
            }
            continue;
        }

        if tag_upper == "_UID" || tag_upper == "UID" {
            if uid_emitted {
                continue;
            }
            if let Some(u) = extract_uid_str(subval) {
                uid_emitted = true;
                if let Ok(parsed_uuid) = uuid::Uuid::parse_str(&u) {
                    out.push_str(&format!("1 UID {}\n", parsed_uuid.hyphenated()));
                } else {
                    push_gedcom7_line(out, 1, "_UID", &u);
                }
            }
            continue;
        }

        if let Some(submap) = subval.as_object() {
            let l1_val = submap.get("_val").and_then(|v| v.as_str()).unwrap_or("");
            if !l1_val.trim().is_empty() {
                push_gedcom7_line(out, 1, &tag_upper, l1_val.trim());
            } else {
                out.push_str(&format!("1 {}\n", tag_upper));
            }

            for (subtag, leaf) in submap {
                if subtag == "_val" {
                    continue;
                }
                if let Some(leaf_str) = leaf.as_str() {
                    if !leaf_str.trim().is_empty() {
                        let subtag_upper = subtag.to_uppercase();
                        if subtag_upper == "DATE" {
                            push_gedcom7_date(out, 2, leaf_str);
                        } else {
                            push_gedcom7_line(out, 2, &subtag_upper, leaf_str.trim());
                        }
                    }
                }
            }
        } else if let Some(s) = subval.as_str() {
            if !s.trim().is_empty() {
                push_gedcom7_line(out, 1, &tag_upper, s.trim());
            }
        }
    }
}

pub fn resolve_scope_person_ids(
    conn: &Connection,
    scope: &GedcomExportScope,
) -> Result<HashSet<String>, String> {
    match scope {
        GedcomExportScope::All => {
            let mut stmt = conn
                .prepare("SELECT id FROM individuals")
                .map_err(|e| e.to_string())?;
            let ids: Vec<String> = stmt
                .query_map([], |r| r.get(0))
                .map_err(|e| e.to_string())?
                .filter_map(Result::ok)
                .collect();
            Ok(ids.into_iter().collect())
        }
        GedcomExportScope::Descendants {
            person_id,
            include_spouses,
        } => {
            let mut selected = HashSet::new();
            let mut queue = VecDeque::new();

            let exists: bool = conn
                .query_row(
                    "SELECT 1 FROM individuals WHERE id = ?1",
                    [person_id],
                    |_| Ok(true),
                )
                .unwrap_or(false);

            if exists {
                selected.insert(person_id.clone());
                queue.push_back(person_id.clone());
            }

            while let Some(current_id) = queue.pop_front() {
                let mut stmt = conn
                    .prepare(
                        "SELECT pc.child_id FROM parent_child pc 
                         JOIN families f ON pc.family_id = f.id 
                         WHERE f.husband_id = ?1 OR f.wife_id = ?1",
                    )
                    .map_err(|e| e.to_string())?;
                let children: Vec<String> = stmt
                    .query_map([&current_id], |r| r.get(0))
                    .map_err(|e| e.to_string())?
                    .filter_map(Result::ok)
                    .collect();

                for cid in children {
                    if selected.insert(cid.clone()) {
                        queue.push_back(cid);
                    }
                }
            }

            if *include_spouses {
                let mut spouse_ids = Vec::new();
                for pid in &selected {
                    let mut stmt = conn
                        .prepare(
                            "SELECT husband_id, wife_id FROM families WHERE husband_id = ?1 OR wife_id = ?1",
                        )
                        .map_err(|e| e.to_string())?;
                    let pairs = stmt
                        .query_map([pid], |r| {
                            Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?))
                        })
                        .map_err(|e| e.to_string())?;

                    for p in pairs.flatten() {
                        if let (Some(h), Some(w)) = p {
                            if &h == pid && !selected.contains(&w) {
                                spouse_ids.push(w);
                            } else if &w == pid && !selected.contains(&h) {
                                spouse_ids.push(h);
                            }
                        }
                    }
                }
                for sid in spouse_ids {
                    selected.insert(sid);
                }
            }

            Ok(selected)
        }
        GedcomExportScope::Ancestors { person_id } => {
            let mut selected = HashSet::new();
            let mut queue = VecDeque::new();

            let exists: bool = conn
                .query_row(
                    "SELECT 1 FROM individuals WHERE id = ?1",
                    [person_id],
                    |_| Ok(true),
                )
                .unwrap_or(false);

            if exists {
                selected.insert(person_id.clone());
                queue.push_back(person_id.clone());
            }

            while let Some(current_id) = queue.pop_front() {
                let mut stmt = conn
                    .prepare(
                        "SELECT f.husband_id, f.wife_id FROM families f 
                         JOIN parent_child pc ON f.id = pc.family_id 
                         WHERE pc.child_id = ?1",
                    )
                    .map_err(|e| e.to_string())?;
                let parents = stmt
                    .query_map([&current_id], |r| {
                        Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?))
                    })
                    .map_err(|e| e.to_string())?;

                for p in parents.flatten() {
                    for parent_opt in [p.0, p.1] {
                        if let Some(par) = parent_opt {
                            if selected.insert(par.clone()) {
                                queue.push_back(par);
                            }
                        }
                    }
                }
            }

            Ok(selected)
        }
        GedcomExportScope::SpecificList { person_ids } => {
            let mut selected = HashSet::new();
            for pid in person_ids {
                let exists: bool = conn
                    .query_row(
                        "SELECT 1 FROM individuals WHERE id = ?1",
                        [pid],
                        |_| Ok(true),
                    )
                    .unwrap_or(false);
                if exists {
                    selected.insert(pid.clone());
                }
            }
            Ok(selected)
        }
    }
}

pub fn build_gedzip_bytes(gedcom_content: &str) -> Result<Vec<u8>, String> {
    let cursor = Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("gedcom.ged", options)
        .map_err(|e| format!("Fehler beim Erstellen von gedcom.ged im GEDZIP-Archiv: {}", e))?;
    zip.write_all(gedcom_content.as_bytes())
        .map_err(|e| format!("Fehler beim Schreiben in das GEDZIP-Archiv: {}", e))?;
    let finished = zip
        .finish()
        .map_err(|e| format!("Fehler beim Finalisieren des GEDZIP-Archivs: {}", e))?;
    Ok(finished.into_inner())
}

pub fn export_gedcom_to_file(
    conn: &Connection,
    file_path: &Path,
    scope: &GedcomExportScope,
) -> Result<GedcomExportResult, String> {
    let (content, total_persons, total_families) = generate_gedcom(conn, scope)?;
    let is_gdz = file_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("gdz"));
    if is_gdz {
        let zip_bytes = build_gedzip_bytes(&content)?;
        fs::write(file_path, zip_bytes)
            .map_err(|e| format!("Fehler beim Schreiben der GEDZIP-Datei: {}", e))?;
    } else {
        fs::write(file_path, content.as_bytes())
            .map_err(|e| format!("Fehler beim Schreiben der Datei: {}", e))?;
    }
    Ok(GedcomExportResult {
        total_persons,
        total_families,
        file_path: file_path.to_string_lossy().to_string(),
    })
}

