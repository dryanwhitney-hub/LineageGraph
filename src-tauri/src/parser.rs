use rusqlite::{params, Connection};
use std::collections::HashSet;
use std::path::Path;

pub fn import_gedcom(conn: &mut Connection, path: &Path) -> Result<usize, String> {
    let parsed = crate::gedcom_core::parse_gedcom_file(path)?;

    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    // Vor dem Import alle bestehenden Datensätze im aktiven Stammbaum atomar löschen
    tx.execute("DELETE FROM proband_henry_codes", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM parent_child", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM families", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM individuals", [])
        .map_err(|e| e.to_string())?;

    let mut count = 0;
    let mut parent_child_pairs: HashSet<(String, String)> = HashSet::new();

    for ind in &parsed.individuals {
        for fam_id in &ind.famc {
            parent_child_pairs.insert((fam_id.clone(), ind.xref.clone()));
        }

        let json_str =
            serde_json::to_string(&ind.json_data).unwrap_or_else(|_| "{}".to_string());

        tx.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, json_data)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                ind.xref,
                ind.xref,
                ind.given_name,
                ind.surname,
                ind.sex,
                ind.birth_date,
                ind.birth_place,
                ind.death_date,
                ind.death_place,
                json_str
            ],
        )
        .map_err(|e| e.to_string())?;

        count += 1;
    }

    for fam in &parsed.families {
        for child_id in &fam.children_xrefs {
            parent_child_pairs.insert((fam.xref.clone(), child_id.clone()));
        }

        let json_str =
            serde_json::to_string(&fam.json_data).unwrap_or_else(|_| "{}".to_string());

        tx.execute(
            "INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, divorce_date, is_divorced, json_data)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                fam.xref,
                fam.xref,
                fam.husband_xref,
                fam.wife_xref,
                fam.marriage_date,
                fam.divorce_date,
                fam.is_divorced,
                json_str
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    // Parent-Child Relationen eintragen
    for (fam_id, child_id) in parent_child_pairs {
        tx.execute(
            "INSERT OR IGNORE INTO parent_child (family_id, child_id) VALUES (?1, ?2)",
            params![fam_id, child_id],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(count)
}
