use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::gedcom_export::{self, GedcomExportScope};
use crate::{get_all_persons_internal, Person};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CsvExportPreview {
    pub total_persons: usize,
    pub preview_text: String,
    pub full_content: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CsvExportResult {
    pub total_persons: usize,
    pub file_path: String,
}

fn escape_csv_field(val: &str, delimiter: char) -> String {
    if val.contains(delimiter) || val.contains('"') || val.contains('\n') || val.contains('\r') {
        let escaped = val.replace('"', "\"\"");
        format!("\"{}\"", escaped)
    } else {
        val.to_string()
    }
}

pub fn generate_csv(
    conn: &Connection,
    scope: &GedcomExportScope,
    delimiter: char,
    include_bom: bool,
) -> Result<(String, usize), String> {
    let selected_ids = gedcom_export::resolve_scope_person_ids(conn, scope)?;
    let all_persons = get_all_persons_internal(conn)?;

    let name_map: HashMap<String, String> = all_persons
        .iter()
        .map(|p| {
            let sur = p.surname.as_deref().unwrap_or("N.N.");
            let giv = p.given_name.as_deref().unwrap_or("N.N.");
            (p.id.clone(), format!("{}, {}", sur, giv))
        })
        .collect();

    let filtered_persons: Vec<&Person> = all_persons
        .iter()
        .filter(|p| selected_ids.contains(&p.id))
        .collect();

    let total_persons = filtered_persons.len();

    let mut out = String::new();
    if include_bom {
        out.push('\u{FEFF}');
    }

    // Header-Zeile
    let headers = [
        "ID",
        "Nachname",
        "Vorname",
        "Geschlecht",
        "Geburtsdatum",
        "Geburtsort",
        "Sterbedatum",
        "Sterbeort",
        "Vater_ID",
        "Vater_Name",
        "Mutter_ID",
        "Mutter_Name",
        "Ehepartner",
        "Kinder",
        "Henry_Code",
        "Generation",
    ];

    let header_line = headers
        .iter()
        .map(|h| escape_csv_field(h, delimiter))
        .collect::<Vec<String>>()
        .join(&delimiter.to_string());

    out.push_str(&header_line);
    out.push('\n');

    // Pick deterministic reference proband ID for partner-code derivation:
    // If exporting descendants of a root ancestor with Henry codes, prefer that proband;
    // otherwise use the lexicographically first available proband ID.
    let ref_proband_id: Option<String> = match scope {
        GedcomExportScope::Descendants { person_id, .. }
            if all_persons
                .iter()
                .any(|p| p.proband_data.contains_key(person_id)) =>
        {
            Some(person_id.clone())
        }
        _ => {
            let mut probands = BTreeSet::new();
            for p in &all_persons {
                for pid in p.proband_data.keys() {
                    probands.insert(pid.clone());
                }
            }
            probands.into_iter().next()
        }
    };

    // Build deterministic canonical partner codes (`<Henry>-<Order>`) for married-in spouses
    // who do not have their own Henry code under the reference proband (implex partners keep their own).
    let mut partner_code_map: HashMap<String, String> = HashMap::new();
    if let Some(ref ref_pid) = ref_proband_id {
        let descendant_ids: HashSet<&str> = all_persons
            .iter()
            .filter(|p| p.proband_data.contains_key(ref_pid))
            .map(|p| p.id.as_str())
            .collect();

        let mut descendants: Vec<(&Person, &str)> = all_persons
            .iter()
            .filter_map(|p| {
                p.proband_data
                    .get(ref_pid)
                    .map(|pd| (p, pd.henry_code.as_str()))
            })
            .filter(|(_, code)| !code.trim().is_empty())
            .collect();

        descendants.sort_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.id.cmp(&b.0.id)));

        for (desc, h_code) in descendants {
            for (idx, sp) in desc.spouses.iter().enumerate() {
                if !descendant_ids.contains(sp.id.as_str()) {
                    let partner_code = format!("{}-{}", h_code.trim(), idx + 1);
                    partner_code_map.entry(sp.id.clone()).or_insert(partner_code);
                }
            }
        }
    }

    for p in filtered_persons {
        let father_id = p.father_id.as_deref().unwrap_or("");
        let father_name = p
            .father_id
            .as_ref()
            .and_then(|id| name_map.get(id))
            .map(|s| s.as_str())
            .unwrap_or("");

        let mother_id = p.mother_id.as_deref().unwrap_or("");
        let mother_name = p
            .mother_id
            .as_ref()
            .and_then(|id| name_map.get(id))
            .map(|s| s.as_str())
            .unwrap_or("");

        // Ehepartner formatieren: Name (ID)
        let spouses_str = p
            .spouses
            .iter()
            .map(|sp| {
                let s_name = name_map.get(&sp.id).map(|s| s.as_str()).unwrap_or("N.N.");
                format!("{} ({})", s_name, sp.id)
            })
            .collect::<Vec<String>>()
            .join("; ");

        // Kinder formatieren: Name (ID)
        let children_str = p
            .children_ids
            .iter()
            .map(|cid| {
                let c_name = name_map.get(cid).map(|s| s.as_str()).unwrap_or("N.N.");
                format!("{} ({})", c_name, cid)
            })
            .collect::<Vec<String>>()
            .join("; ");

        // Henry Code & Generation (implex partners & descendants keep own Henry code;
        // married-in spouses receive canonical `<Partner-Henry>-<Order>` code)
        let own_proband = ref_proband_id
            .as_ref()
            .and_then(|pid| p.proband_data.get(pid))
            .or_else(|| p.proband_data.values().next());
        let (henry, generation_str) = if let Some(pd) = own_proband {
            (pd.henry_code.clone(), pd.generation.to_string())
        } else if let Some(p_code) = partner_code_map.get(&p.id) {
            (p_code.clone(), String::new())
        } else {
            (String::new(), String::new())
        };

        let row = [
            escape_csv_field(&p.id, delimiter),
            escape_csv_field(p.surname.as_deref().unwrap_or(""), delimiter),
            escape_csv_field(p.given_name.as_deref().unwrap_or(""), delimiter),
            escape_csv_field(p.sex.as_deref().unwrap_or(""), delimiter),
            escape_csv_field(p.birth_date.as_deref().unwrap_or(""), delimiter),
            escape_csv_field(p.birth_place.as_deref().unwrap_or(""), delimiter),
            escape_csv_field(p.death_date.as_deref().unwrap_or(""), delimiter),
            escape_csv_field(p.death_place.as_deref().unwrap_or(""), delimiter),
            escape_csv_field(father_id, delimiter),
            escape_csv_field(father_name, delimiter),
            escape_csv_field(mother_id, delimiter),
            escape_csv_field(mother_name, delimiter),
            escape_csv_field(&spouses_str, delimiter),
            escape_csv_field(&children_str, delimiter),
            escape_csv_field(&henry, delimiter),
            escape_csv_field(&generation_str, delimiter),
        ];

        out.push_str(&row.join(&delimiter.to_string()));
        out.push('\n');
    }

    Ok((out, total_persons))
}

pub fn export_csv_to_file(
    conn: &Connection,
    file_path: &Path,
    scope: &GedcomExportScope,
    delimiter: char,
    include_bom: bool,
) -> Result<CsvExportResult, String> {
    let (content, total_persons) = generate_csv(conn, scope, delimiter, include_bom)?;
    fs::write(file_path, content.as_bytes())
        .map_err(|e| format!("Fehler beim Schreiben der CSV-Datei: {}", e))?;
    Ok(CsvExportResult {
        total_persons,
        file_path: file_path.to_string_lossy().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn test_csv_export_partner_codes_and_implex_precedence() {
        let conn = db::init_in_memory_database().unwrap();

        // Root R1 ("1") with two marriages:
        //  - External spouse S1 -> should get "1-1"
        //  - External spouse S2 -> should get "1-2"
        // Child C1 ("11") of R1 & S1 marries child C2 ("12") of R1 & S2 (implex!):
        //  - C2 MUST keep own Henry code "12" (NOT "11-1")
        //  - External spouse S3 of C1 -> should get "11-2" (because C2 occupies order 1!)
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES
             ('R1', 'R1', 'Root', 'One', 'M', '1900', '{}'),
             ('S1', 'S1', 'Spouse', 'One', 'F', '1902', '{}'),
             ('S2', 'S2', 'Spouse', 'Two', 'F', '1905', '{}'),
             ('C1', 'C1', 'Child', 'One', 'M', '1925', '{}'),
             ('C2', 'C2', 'Child', 'Two', 'F', '1928', '{}'),
             ('S3', 'S3', 'Spouse', 'Three', 'F', '1930', '{}')",
            [],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES
             ('F1', 'F1', 'R1', 'S1', 0, '{}'),
             ('F2', 'F2', 'R1', 'S2', 0, '{}'),
             ('F3', 'F3', 'C1', 'C2', 0, '{}'),
             ('F4', 'F4', 'C1', 'S3', 0, '{}')",
            [],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO parent_child (family_id, child_id) VALUES
             ('F1', 'C1'),
             ('F2', 'C2')",
            [],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO root_ancestors (person_id, starting_code, name) VALUES ('R1', '1', 'Root')",
            [],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO proband_henry_codes (proband_id, person_id, henry_code, generation) VALUES
             ('R1', 'R1', '1', 1),
             ('R1', 'C1', '11', 2),
             ('R1', 'C2', '12', 2)",
            [],
        )
        .unwrap();

        let (csv, count) = generate_csv(&conn, &GedcomExportScope::All, ';', false).unwrap();
        assert_eq!(count, 6);

        fn parse_csv_line(line: &str, delim: char) -> Vec<String> {
            let mut cols = Vec::new();
            let mut cur = String::new();
            let mut in_quotes = false;
            let mut chars = line.chars().peekable();
            while let Some(ch) = chars.next() {
                if ch == '"' {
                    if in_quotes && chars.peek() == Some(&'"') {
                        cur.push('"');
                        chars.next();
                    } else {
                        in_quotes = !in_quotes;
                    }
                } else if ch == delim && !in_quotes {
                    cols.push(std::mem::take(&mut cur));
                } else {
                    cur.push(ch);
                }
            }
            cols.push(cur);
            cols
        }

        let mut henry_by_id = HashMap::new();
        for line in csv.lines().skip(1) {
            let cols = parse_csv_line(line, ';');
            henry_by_id.insert(cols[0].clone(), cols[14].clone());
        }

        assert_eq!(henry_by_id.get("R1").map(String::as_str), Some("1"));
        assert_eq!(henry_by_id.get("C1").map(String::as_str), Some("11"));
        assert_eq!(henry_by_id.get("C2").map(String::as_str), Some("12")); // implex keeps own code
        assert_eq!(henry_by_id.get("S1").map(String::as_str), Some("1-1"));
        assert_eq!(henry_by_id.get("S2").map(String::as_str), Some("1-2"));
        assert_eq!(henry_by_id.get("S3").map(String::as_str), Some("11-2"));
    }
}
