use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::path::Path;

pub fn import_gedcom(conn: &mut Connection, path: &Path) -> Result<usize, String> {
    let parsed = crate::gedcom_core::parse_gedcom_file(path)?;

    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    // Vor dem Import alle bestehenden Datensätze im aktiven Stammbaum atomar löschen
    tx.execute("DELETE FROM proband_henry_codes", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM person_names", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM associations", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM external_ids", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM events", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM parent_child", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM families", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM individuals", [])
        .map_err(|e| e.to_string())?;

    let mut count = 0;
    // (family_id, child_id) -> (pedigree, pedigree_phrase, status)
    let mut parent_child_map: HashMap<(String, String), (String, Option<String>, Option<String>)> =
        HashMap::new();

    for ind in &parsed.individuals {
        for link in &ind.famc_links {
            parent_child_map.insert(
                (link.family_xref.clone(), ind.xref.clone()),
                (
                    link.pedigree.clone(),
                    link.pedigree_phrase.clone(),
                    link.status.clone(),
                ),
            );
        }
        for fam_id in &ind.famc {
            parent_child_map
                .entry((fam_id.clone(), ind.xref.clone()))
                .or_insert_with(|| ("BIRTH".to_string(), None, None));
        }

        let json_str =
            serde_json::to_string(&ind.json_data).unwrap_or_else(|_| "{}".to_string());

        tx.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, restriction, uid, json_data)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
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
                ind.restriction,
                ind.uid,
                json_str
            ],
        )
        .map_err(|e| e.to_string())?;

        // Mehrfachnamen (person_names)
        for (idx, nm) in ind.names.iter().enumerate() {
            let name_id = uuid::Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO person_names (id, person_id, is_primary, sort_order, full_value, name_type, type_phrase, given_name, surname, prefix, nickname, surname_prefix, suffix, lang, json_data)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, '{}')",
                params![
                    name_id,
                    ind.xref,
                    if nm.is_primary { 1 } else { 0 },
                    idx as i32,
                    nm.full_value,
                    nm.name_type,
                    nm.type_phrase,
                    nm.given_name,
                    nm.surname,
                    nm.prefix,
                    nm.nickname,
                    nm.surname_prefix,
                    nm.suffix,
                    nm.lang,
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        // Ereignisse, Attribute & NO-Aussagen (events)
        let mut primary_birt = false;
        let mut primary_deat = false;
        for (idx, ev) in ind.events.iter().enumerate() {
            let ev_id = uuid::Uuid::new_v4().to_string();
            let is_primary = if ev.event_kind == "event" && ev.tag == "BIRT" && !primary_birt {
                primary_birt = true;
                1
            } else if ev.event_kind == "event" && ev.tag == "DEAT" && !primary_deat {
                primary_deat = true;
                1
            } else {
                0
            };
            let ev_json = if let Some(ref n) = ev.notes {
                serde_json::json!({ "notes": n }).to_string()
            } else {
                "{}".to_string()
            };
            tx.execute(
                "INSERT INTO events (id, owner_id, owner_type, tag, date_str, place, json_data, event_kind, event_type, value_text, sort_date, date_time, place_lat, place_lng, cause, age, agency, restriction, is_primary, sort_order)
                 VALUES (?1, ?2, 'INDI', ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
                params![
                    ev_id,
                    ind.xref,
                    ev.tag,
                    ev.date_str,
                    ev.place,
                    ev_json,
                    ev.event_kind,
                    ev.event_type,
                    ev.value_text,
                    ev.sort_date,
                    ev.date_time,
                    ev.place_lat,
                    ev.place_lng,
                    ev.cause,
                    ev.age,
                    ev.agency,
                    ev.restriction,
                    is_primary,
                    idx as i32
                ],
            )
            .map_err(|e| e.to_string())?;

            for asso in &ev.associations {
                let asso_id = uuid::Uuid::new_v4().to_string();
                tx.execute(
                    "INSERT INTO associations (id, owner_id, owner_type, event_id, target_person_id, target_phrase, role, role_phrase, notes)
                     VALUES (?1, ?2, 'INDI', ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        asso_id,
                        ind.xref,
                        ev_id,
                        asso.target_xref,
                        asso.target_phrase,
                        asso.role,
                        asso.role_phrase,
                        asso.notes
                    ],
                )
                .map_err(|e| e.to_string())?;
            }
        }

        // Personen-Assoziationen (ASSO)
        for asso in &ind.associations {
            let asso_id = uuid::Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO associations (id, owner_id, owner_type, event_id, target_person_id, target_phrase, role, role_phrase, notes)
                 VALUES (?1, ?2, 'INDI', NULL, ?3, ?4, ?5, ?6, ?7)",
                params![
                    asso_id,
                    ind.xref,
                    asso.target_xref,
                    asso.target_phrase,
                    asso.role,
                    asso.role_phrase,
                    asso.notes
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        // Externe IDs (EXID, REFN, UID)
        for ext in &ind.external_ids {
            let ext_id = uuid::Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO external_ids (id, owner_id, owner_type, kind, value, type_uri)
                 VALUES (?1, ?2, 'INDI', ?3, ?4, ?5)",
                params![ext_id, ind.xref, ext.kind, ext.value, ext.type_uri],
            )
            .map_err(|e| e.to_string())?;
        }

        count += 1;
    }

    for fam in &parsed.families {
        for child_id in &fam.children_xrefs {
            parent_child_map
                .entry((fam.xref.clone(), child_id.clone()))
                .or_insert_with(|| ("BIRTH".to_string(), None, None));
        }

        let json_str =
            serde_json::to_string(&fam.json_data).unwrap_or_else(|_| "{}".to_string());

        tx.execute(
            "INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, marriage_place, marriage_type, divorce_date, is_divorced, is_unmarried, is_separated, separation_date, restriction, json_data)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                fam.xref,
                fam.xref,
                fam.husband_xref,
                fam.wife_xref,
                fam.marriage_date,
                fam.marriage_place,
                fam.marriage_type,
                fam.divorce_date,
                fam.is_divorced,
                fam.is_unmarried,
                fam.is_separated,
                fam.separation_date,
                fam.restriction,
                json_str
            ],
        )
        .map_err(|e| e.to_string())?;

        for (idx, ev) in fam.events.iter().enumerate() {
            let ev_id = uuid::Uuid::new_v4().to_string();
            let ev_json = if let Some(ref n) = ev.notes {
                serde_json::json!({ "notes": n }).to_string()
            } else {
                "{}".to_string()
            };
            tx.execute(
                "INSERT INTO events (id, owner_id, owner_type, tag, date_str, place, json_data, event_kind, event_type, value_text, sort_date, date_time, place_lat, place_lng, cause, age, agency, restriction, is_primary, sort_order)
                 VALUES (?1, ?2, 'FAM', ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, 0, ?18)",
                params![
                    ev_id,
                    fam.xref,
                    ev.tag,
                    ev.date_str,
                    ev.place,
                    ev_json,
                    ev.event_kind,
                    ev.event_type,
                    ev.value_text,
                    ev.sort_date,
                    ev.date_time,
                    ev.place_lat,
                    ev.place_lng,
                    ev.cause,
                    ev.age,
                    ev.agency,
                    ev.restriction,
                    idx as i32
                ],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    // Parent-Child Relationen inkl. PEDI & STAT eintragen
    for ((fam_id, child_id), (pedigree, pedigree_phrase, status)) in parent_child_map {
        tx.execute(
            "INSERT OR IGNORE INTO parent_child (family_id, child_id, pedigree, pedigree_phrase, status) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![fam_id, child_id, pedigree, pedigree_phrase, status],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(count)
}
