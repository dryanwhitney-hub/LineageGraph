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
    json_data: String,
}

struct FamRecord {
    id: String,
    husband_id: Option<String>,
    wife_id: Option<String>,
    marriage_date: Option<String>,
    divorce_date: Option<String>,
    is_divorced: bool,
    json_data: String,
}

pub fn generate_gedcom(
    conn: &Connection,
    scope: &GedcomExportScope,
) -> Result<(String, usize, usize), String> {
    // 1. Zu exportierende Personen gemäß Scope ermitteln
    let selected_person_ids = resolve_scope_person_ids(conn, scope)?;

    // 2. Familien und Eltern-Kind-Verbindungen laden
    let mut fam_stmt = conn
        .prepare("SELECT id, husband_id, wife_id, marriage_date, divorce_date, is_divorced, json_data FROM families")
        .map_err(|e| e.to_string())?;
    let fam_iter = fam_stmt
        .query_map([], |r| {
            Ok(FamRecord {
                id: r.get(0)?,
                husband_id: r.get(1)?,
                wife_id: r.get(2)?,
                marriage_date: r.get(3)?,
                divorce_date: r.get(4)?,
                is_divorced: r.get(5)?,
                json_data: r.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut families: Vec<FamRecord> = Vec::new();
    for f in fam_iter {
        families.push(f.map_err(|e| e.to_string())?);
    }

    let mut pc_stmt = conn
        .prepare("SELECT family_id, child_id FROM parent_child")
        .map_err(|e| e.to_string())?;
    let pc_iter = pc_stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?;

    let mut family_children: HashMap<String, Vec<String>> = HashMap::new();
    let mut person_fams: HashMap<String, Vec<String>> = HashMap::new();
    let mut person_famc: HashMap<String, Vec<String>> = HashMap::new();

    for f in &families {
        if let Some(ref h) = f.husband_id {
            person_fams.entry(h.clone()).or_default().push(f.id.clone());
        }
        if let Some(ref w) = f.wife_id {
            person_fams.entry(w.clone()).or_default().push(f.id.clone());
        }
    }

    for res in pc_iter {
        let (fam_id, child_id) = res.map_err(|e| e.to_string())?;
        family_children
            .entry(fam_id.clone())
            .or_default()
            .push(child_id.clone());
        person_famc
            .entry(child_id)
            .or_default()
            .push(fam_id);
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
        .prepare("SELECT id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, json_data FROM individuals ORDER BY surname, given_name, id")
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
                json_data: r.get(8)?,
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

        let given = ind.given_name.as_deref().unwrap_or("").trim();
        let surname = ind.surname.as_deref().unwrap_or("").trim();
        if !given.is_empty() || !surname.is_empty() {
            let full_name = format!("{} /{}/", given, surname);
            push_gedcom7_line(&mut out, 1, "NAME", &full_name);
            if !given.is_empty() {
                push_gedcom7_line(&mut out, 2, "GIVN", given);
            }
            if !surname.is_empty() {
                push_gedcom7_line(&mut out, 2, "SURN", surname);
            }
        }

        if let Some(ref sex) = ind.sex {
            let s = sex.trim().to_ascii_uppercase();
            if matches!(s.as_str(), "M" | "F" | "X" | "U") {
                out.push_str(&format!("1 SEX {}\n", s));
            }
        }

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

        // FAMS Links
        if let Some(fams) = person_fams.get(&ind.id) {
            for fid in fams {
                if selected_family_ids.contains(fid) {
                    out.push_str(&format!("1 FAMS @{}@\n", fid));
                }
            }
        }

        // FAMC Links
        if let Some(famc) = person_famc.get(&ind.id) {
            for fid in famc {
                if selected_family_ids.contains(fid) {
                    out.push_str(&format!("1 FAMC @{}@\n", fid));
                }
            }
        }

        // Zusätzliche GEDCOM-Tags aus json_data exportieren
        append_json_extra_tags(&mut out, &ind.json_data, false);
    }

    // 4.3 Families
    for f in &families {
        if !selected_family_ids.contains(&f.id) {
            continue;
        }

        out.push_str(&format!("0 @{}@ FAM\n", f.id));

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

        if let Some(ref m_date) = f.marriage_date {
            if !m_date.trim().is_empty() {
                out.push_str("1 MARR\n");
                push_gedcom7_date(&mut out, 2, m_date);
            }
        }

        if f.is_divorced || f.divorce_date.is_some() {
            out.push_str("1 DIV\n");
            if let Some(ref d_date) = f.divorce_date {
                if !d_date.trim().is_empty() {
                    push_gedcom7_date(&mut out, 2, d_date);
                }
            }
        }

        // Zusätzliche Tags der Familie aus json_data exportieren
        append_json_extra_tags(&mut out, &f.json_data, true);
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

fn append_json_extra_tags(out: &mut String, json_str: &str, is_family: bool) {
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

    let mut uid_emitted = false;

    for (tag, subval) in map {
        let tag_upper = tag.to_uppercase();
        if ignored_tags.contains(&tag_upper.as_str()) {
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

