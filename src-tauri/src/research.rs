use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use chrono::Datelike;
use crate::Person;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExternalArchiveLinks {
    pub matricula_url: Option<String>,
    pub archion_url: Option<String>,
    pub familysearch_url: Option<String>,
    pub meyers_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ResearchTaskDto {
    pub id: String,
    pub person_id: String,
    pub person_name: String,
    pub person_birth_date: Option<String>,
    pub person_birth_place: Option<String>,
    pub person_death_date: Option<String>,
    pub person_death_place: Option<String>,
    pub person_sex: Option<String>,
    pub proband_code: Option<String>,
    pub generation: Option<i32>,
    pub gap_type: String, // "MISSING_PARENTS" | "MISSING_DEATH" | "MISSING_PLACE" | "CHILD_GAP"
    pub title: String,
    pub description: String,
    pub advice: String,
    pub archive_hint: Option<String>,
    pub links: ExternalArchiveLinks,
    pub priority_score: i32,
    pub priority_label: String, // "urgent" | "high" | "medium" | "low"
    pub status: String, // "open" | "in_progress" | "completed" | "ignored"
    pub notes: Option<String>,
    pub context_json: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ResearchStatsDto {
    pub total_gaps: usize,
    pub open_count: usize,
    pub in_progress_count: usize,
    pub completed_count: usize,
    pub ignored_count: usize,
    pub missing_parents_count: usize,
    pub missing_death_count: usize,
    pub missing_place_count: usize,
    pub child_gap_count: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BranchPersonSummary {
    pub id: String,
    pub name: String,
    pub birth_date: Option<String>,
    pub death_date: Option<String>,
    pub birth_place: Option<String>,
    pub death_place: Option<String>,
    pub sex: Option<String>,
    pub generation_in_branch: usize,
    pub is_married_in: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BranchEdgeDto {
    pub from_id: String,
    pub to_id: String,
    pub kind: String, // "parent_child" | "spouse"
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MatchReasonItem {
    pub code: String,
    pub text_param: Option<String>,
    pub diff_years: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SuggestedConnection {
    pub isolated_person_id: String,
    pub isolated_person_name: String,
    pub main_person_id: String,
    pub main_person_name: String,
    pub match_reason: String,
    pub confidence_score: u32,
    pub suggestion_kind: String, // "association" | "duplicate" | "relationship"
    pub target_scope: String,    // "main_tree" | "isolated_branch"
    pub target_branch_id: Option<usize>,
    pub suggested_relation: String, // "same_person" | "main_is_parent" | "isolated_is_parent" | "sibling_or_spouse" | "associated"
    pub reason_items: Vec<MatchReasonItem>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IsolatedBranchDto {
    pub id: usize,
    pub anchor_person_id: String,
    pub name: String,
    pub name_kind: String, // "singleton" | "surname" | "unnamed"
    pub name_value: String,
    pub person_count: usize,
    pub generation_depth: usize,
    pub root_ancestors: Vec<BranchPersonSummary>,
    pub married_in_spouses: Vec<BranchPersonSummary>,
    pub persons: Vec<BranchPersonSummary>,
    pub edges: Vec<BranchEdgeDto>,
    pub earliest_year: Option<i32>,
    pub latest_year: Option<i32>,
    pub top_places: Vec<String>,
    pub top_surnames: Vec<String>,
    pub suggested_connections: Vec<SuggestedConnection>,
    pub best_confidence_score: u32,
    pub is_configured_tree: bool,
    pub configured_root_ids: Vec<String>,
    pub status: String, // "open" | "separate" | "ignored"
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IsolatedBranchesResultDto {
    pub total_persons: usize,
    pub total_components: usize,
    pub main_tree_person_count: usize,
    pub main_tree_earliest_year: Option<i32>,
    pub main_tree_latest_year: Option<i32>,
    pub global_earliest_year: Option<i32>,
    pub global_latest_year: Option<i32>,
    pub isolated_branches_count: usize,
    pub isolated_individuals_count: usize,
    pub isolated_persons_total: usize,
    pub branches_with_suggestions_count: usize,
    pub configured_other_trees_count: usize,
    pub ignored_or_separate_count: usize,
    pub branches: Vec<IsolatedBranchDto>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ResearchSettings {
    pub max_age_years: Option<i32>,
    pub child_gap_years: Option<f32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ResearchScope {
    pub scope_type: String, // "all" | "proband_ancestors" | "proband_descendants" | "single_person" | "person_ancestors" | "person_descendants" | "person_ids"
    pub proband_id: Option<String>,
    pub person_id: Option<String>,
    #[serde(default)]
    pub person_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
struct PersistedTask {
    status: String,
    notes: Option<String>,
    created_at: String,
    updated_at: String,
    context_json: String,
    person_id: String,
    gap_type: String,
    priority_score: i32,
}

fn url_encode(input: &str) -> String {
    let mut encoded = String::new();
    for byte in input.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            b' ' => encoded.push('+'),
            _ => {
                encoded.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    encoded
}

pub fn extract_year(date_str: &str) -> Option<i32> {
    let s = date_str.trim().to_uppercase();
    if s.is_empty() {
        return None;
    }
    for token in s.split(|c: char| !c.is_alphanumeric()) {
        if token.len() == 4 && token.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(y) = token.parse::<i32>() {
                if (1000..=2200).contains(&y) {
                    return Some(y);
                }
            }
        }
    }
    None
}

pub fn parse_date_fractional_year(date_str: &str) -> Option<f64> {
    let s = date_str.trim().to_uppercase();
    if s.is_empty() {
        return None;
    }
    let parts_dash: Vec<&str> = s.split(|c| c == '-' || c == '/').collect();
    if parts_dash.len() >= 2 && parts_dash[0].len() == 4 {
        if let Ok(y) = parts_dash[0].parse::<f64>() {
            let m = parts_dash
                .get(1)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(6.0);
            return Some(y + (m.clamp(1.0, 12.0) - 1.0) / 12.0);
        }
    }
    let parts_dot: Vec<&str> = s.split('.').collect();
    if parts_dot.len() == 3 {
        let y_str = parts_dot[2].split_whitespace().next().unwrap_or("");
        if let Ok(y) = y_str.parse::<f64>() {
            let m = parts_dot[1].trim().parse::<f64>().unwrap_or(6.0);
            return Some(y + (m.clamp(1.0, 12.0) - 1.0) / 12.0);
        }
    }
    if let Some(y) = extract_year(&s) {
        return Some(y as f64 + 0.5);
    }
    None
}

pub fn generate_archive_links(
    given_name: Option<&str>,
    surname: Option<&str>,
    year: Option<i32>,
    place: Option<&str>,
) -> ExternalArchiveLinks {
    let g = given_name.unwrap_or("").trim();
    let s = surname.unwrap_or("").trim();
    let p = place.unwrap_or("").trim();

    let fs_url = {
        let mut params = Vec::new();
        if !g.is_empty() {
            params.push(format!("q.givenName={}", url_encode(g)));
        }
        if !s.is_empty() {
            params.push(format!("q.surname={}", url_encode(s)));
        }
        if !p.is_empty() {
            params.push(format!("q.birthLikePlace={}", url_encode(p)));
        }
        if let Some(y) = year {
            params.push(format!("q.birthLikeDate.from={}", y.saturating_sub(2)));
            params.push(format!("q.birthLikeDate.to={}", y.saturating_add(2)));
        }
        if !params.is_empty() {
            Some(format!(
                "https://www.familysearch.org/search/record/results?{}",
                params.join("&")
            ))
        } else {
            None
        }
    };

    let matricula_url = if !p.is_empty() {
        Some(format!(
            "https://data.matricula-online.eu/de/suche/?place={}",
            url_encode(p)
        ))
    } else {
        None
    };

    let archion_url = if !p.is_empty() {
        Some(format!(
            "https://www.archion.de/de/suche/?q={}",
            url_encode(p)
        ))
    } else {
        None
    };

    let meyers_url = if !p.is_empty() {
        Some(format!(
            "https://www.meyersgaz.org/place/search?search={}",
            url_encode(p)
        ))
    } else {
        None
    };

    ExternalArchiveLinks {
        matricula_url,
        archion_url,
        familysearch_url: fs_url,
        meyers_url,
    }
}

pub fn calculate_priority_score(
    gap_type: &str,
    is_ancestor_line: bool,
    has_dates_or_places: bool,
    extra_boost: i32,
) -> (i32, String) {
    let mut score = match gap_type {
        "MISSING_PARENTS" => 70,
        "MISSING_DEATH" => 50,
        "MISSING_PLACE" => 40,
        "CHILD_GAP" => 55,
        _ => 50,
    };

    if is_ancestor_line {
        score += 20;
    }
    if has_dates_or_places {
        score += 10;
    }
    score += extra_boost;

    score = score.clamp(1, 100);

    let label = if score >= 85 {
        "urgent"
    } else if score >= 65 {
        "high"
    } else if score >= 45 {
        "medium"
    } else {
        "low"
    };

    (score, label.to_string())
}

fn load_persisted_tasks(conn: &Connection) -> Result<HashMap<String, PersistedTask>, String> {
    let mut stmt = conn
        .prepare("SELECT id, person_id, gap_type, context_json, status, priority_score, notes, created_at, updated_at FROM research_tasks")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                PersistedTask {
                    person_id: row.get(1)?,
                    gap_type: row.get(2)?,
                    context_json: row.get(3)?,
                    status: row.get(4)?,
                    priority_score: row.get(5)?,
                    notes: row.get(6)?,
                    created_at: row.get(7)?,
                    updated_at: row.get(8)?,
                },
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut map = HashMap::new();
    for r in rows {
        let (id, task) = r.map_err(|e| e.to_string())?;
        map.insert(id, task);
    }
    Ok(map)
}

pub fn analyze_gaps(
    conn: &Connection,
    all_persons: &[Person],
    scope: &ResearchScope,
    settings: &ResearchSettings,
) -> Result<Vec<ResearchTaskDto>, String> {
    let max_age = settings.max_age_years.unwrap_or(110);
    let child_gap_thresh = settings.child_gap_years.unwrap_or(3.5);
    let current_year = chrono::Local::now().year();

    let persisted = load_persisted_tasks(conn)?;

    let person_map: HashMap<String, &Person> = all_persons.iter().map(|p| (p.id.clone(), p)).collect();

    // Determine target person IDs based on Scope
    let target_person_ids: HashSet<String> = match scope.scope_type.as_str() {
        "person_ids" => scope
            .person_ids
            .as_ref()
            .map(|ids| ids.iter().cloned().collect())
            .unwrap_or_default(),
        "single_person" => {
            let mut set = HashSet::new();
            if let Some(ref pid) = scope.person_id {
                set.insert(pid.clone());
            }
            set
        }
        "person_ancestors" => {
            let mut ancestors = HashSet::new();
            if let Some(ref pid) = scope.person_id {
                let mut queue = vec![pid.clone()];
                while let Some(curr_id) = queue.pop() {
                    if ancestors.insert(curr_id.clone()) {
                        if let Some(p) = person_map.get(&curr_id) {
                            if let Some(ref fid) = p.father_id {
                                queue.push(fid.clone());
                            }
                            if let Some(ref mid) = p.mother_id {
                                queue.push(mid.clone());
                            }
                        }
                    }
                }
            }
            ancestors
        }
        "person_descendants" => {
            let mut descendants = HashSet::new();
            if let Some(ref pid) = scope.person_id {
                let mut queue = vec![pid.clone()];
                while let Some(curr_id) = queue.pop() {
                    if descendants.insert(curr_id.clone()) {
                        if let Some(p) = person_map.get(&curr_id) {
                            for cid in &p.children_ids {
                                queue.push(cid.clone());
                            }
                        }
                    }
                }
            }
            descendants
        }
        "proband_ancestors" => {
            let mut ancestors = HashSet::new();
            if let Some(ref pid) = scope.proband_id {
                let mut queue = vec![pid.clone()];
                while let Some(curr_id) = queue.pop() {
                    if ancestors.insert(curr_id.clone()) {
                        if let Some(p) = person_map.get(&curr_id) {
                            if let Some(ref fid) = p.father_id {
                                queue.push(fid.clone());
                            }
                            if let Some(ref mid) = p.mother_id {
                                queue.push(mid.clone());
                            }
                        }
                    }
                }
            }
            ancestors
        }
        "proband_descendants" => {
            let mut descendants = HashSet::new();
            if let Some(ref pid) = scope.proband_id {
                let mut queue = vec![pid.clone()];
                while let Some(curr_id) = queue.pop() {
                    if descendants.insert(curr_id.clone()) {
                        if let Some(p) = person_map.get(&curr_id) {
                            for cid in &p.children_ids {
                                queue.push(cid.clone());
                            }
                        }
                    }
                }
            }
            descendants
        }
        _ => all_persons.iter().map(|p| p.id.clone()).collect(),
    };

    // Determine set of direct ancestors for priority boosting
    let proband_ancestors_set: HashSet<String> = {
        let boost_root_id = if scope.scope_type.starts_with("person_") || scope.scope_type == "single_person" {
            scope.person_id.as_ref().or(scope.proband_id.as_ref())
        } else {
            scope.proband_id.as_ref()
        };

        if let Some(pid) = boost_root_id {
            let mut set = HashSet::new();
            let mut queue = vec![pid.clone()];
            while let Some(curr_id) = queue.pop() {
                if set.insert(curr_id.clone()) {
                    if let Some(p) = person_map.get(&curr_id) {
                        if let Some(ref fid) = p.father_id {
                            queue.push(fid.clone());
                        }
                        if let Some(ref mid) = p.mother_id {
                            queue.push(mid.clone());
                        }
                    }
                }
            }
            set
        } else {
            HashSet::new()
        }
    };

    let now_iso = chrono::Local::now().to_rfc3339();
    let mut tasks = Vec::new();
    let mut detected_task_ids = HashSet::new();

    for p in all_persons {
        if !target_person_ids.contains(&p.id) {
            continue;
        }

        let is_direct_ancestor = proband_ancestors_set.contains(&p.id);
        let name_str = format!(
            "{} {}",
            p.given_name.as_deref().unwrap_or(""),
            p.surname.as_deref().unwrap_or("")
        )
        .trim()
        .to_string();
        let display_name = if name_str.is_empty() {
            p.id.clone()
        } else {
            name_str
        };

        let p_data = scope
            .proband_id
            .as_ref()
            .and_then(|pr_id| p.proband_data.get(pr_id))
            .or_else(|| p.proband_data.values().next());
        let proband_code = p_data.map(|d| d.henry_code.clone());
        let generation = p_data.map(|d| d.generation);

        let birth_year = p.birth_date.as_deref().and_then(extract_year);
        let death_year = p.death_date.as_deref().and_then(extract_year);
        let ref_year = birth_year.or(death_year);
        let ref_place = p.birth_place.as_deref().or(p.death_place.as_deref());

        let has_context = ref_year.is_some() || ref_place.is_some();

        // -------------------------------------------------------------
        // Heuristik 1: Fehlende Eltern (Ahnenlinien-Ende / Einzeleltern)
        // -------------------------------------------------------------
        if p.father_id.is_none() && p.mother_id.is_none() {
            let task_id = format!("task_{}_MISSING_PARENTS", p.id);
            detected_task_ids.insert(task_id.clone());

            let (score, label) = calculate_priority_score("MISSING_PARENTS", is_direct_ancestor, has_context, 0);
            let archive_hint = if let Some(by) = birth_year {
                if by >= 1874 {
                    Some("Geburtsjahr ab 1874 (Preußen) bzw. 1876 (Deutsches Reich): Ein amtliches Geburtsnebenregister beim zuständigen Standesamt enthält verbindliche Angaben zu den Eltern.".to_string())
                } else {
                    Some("Geburtsjahr vor Einführung der Standesämter: Durchsuche das Kirchenbuch (Taufregister) der Pfarrei am Geburtsort nach dem Taufeintrag mit Elternangaben.".to_string())
                }
            } else {
                Some("Ermittle zuerst das ungefähre Geburtsjahr oder den Heiratseintrag, um das passende Kirchenbuch bzw. Standesamt einzugrenzen.".to_string())
            };

            let advice = format!(
                "Prüfe die Heiratsurkunde von {} (oder die Heiratseinträge der Nachkommen), da dort in der Regel die Namen und der Herkunftsort der Eltern verzeichnet sind. Taufpaten der Kinder geben ebenfalls oft wertvolle Hinweise auf Großeltern.",
                display_name
            );

            let links = generate_archive_links(
                p.given_name.as_deref(),
                p.surname.as_deref(),
                birth_year,
                ref_place,
            );

            let (status, notes, c_at, u_at) = persisted
                .get(&task_id)
                .map(|pt| (pt.status.clone(), pt.notes.clone(), pt.created_at.clone(), pt.updated_at.clone()))
                .unwrap_or_else(|| ("open".to_string(), None, now_iso.clone(), now_iso.clone()));

            tasks.push(ResearchTaskDto {
                id: task_id,
                person_id: p.id.clone(),
                person_name: display_name.clone(),
                person_birth_date: p.birth_date.clone(),
                person_birth_place: p.birth_place.clone(),
                person_death_date: p.death_date.clone(),
                person_death_place: p.death_place.clone(),
                person_sex: p.sex.clone(),
                proband_code: proband_code.clone(),
                generation,
                gap_type: "MISSING_PARENTS".to_string(),
                title: format!("Fehlende Elternlinie: {}", display_name),
                description: format!("Für {} sind weder Vater noch Mutter im Stammbaum erfasst.", display_name),
                advice,
                archive_hint,
                links,
                priority_score: score,
                priority_label: label,
                status,
                notes,
                context_json: serde_json::json!({ "type": "both_parents_missing" }).to_string(),
                created_at: c_at,
                updated_at: u_at,
            });
        } else if p.father_id.is_none() || p.mother_id.is_none() {
            let missing_side = if p.father_id.is_none() { "Vater" } else { "Mutter" };
            let gap_type_sub = if p.father_id.is_none() { "MISSING_FATHER" } else { "MISSING_MOTHER" };
            let task_id = format!("task_{}_{}", p.id, gap_type_sub);
            detected_task_ids.insert(task_id.clone());

            let (score, label) = calculate_priority_score("MISSING_PARENTS", is_direct_ancestor, has_context, -10);
            let advice = format!(
                "Für {} fehlt der Eintrag für {}. Suche im Tauf- oder Geburtseintrag sowie in der Heiratsurkunde nach Angaben zu beiden Elternteilen.",
                display_name, missing_side
            );
            let archive_hint = Some("Standesamt (ab 1874/1876) oder Kirchenbuch Taufen am Geburtsort prüfen.".to_string());
            let links = generate_archive_links(
                p.given_name.as_deref(),
                p.surname.as_deref(),
                birth_year,
                ref_place,
            );

            let (status, notes, c_at, u_at) = persisted
                .get(&task_id)
                .map(|pt| (pt.status.clone(), pt.notes.clone(), pt.created_at.clone(), pt.updated_at.clone()))
                .unwrap_or_else(|| ("open".to_string(), None, now_iso.clone(), now_iso.clone()));

            tasks.push(ResearchTaskDto {
                id: task_id,
                person_id: p.id.clone(),
                person_name: display_name.clone(),
                person_birth_date: p.birth_date.clone(),
                person_birth_place: p.birth_place.clone(),
                person_death_date: p.death_date.clone(),
                person_death_place: p.death_place.clone(),
                person_sex: p.sex.clone(),
                proband_code: proband_code.clone(),
                generation,
                gap_type: "MISSING_PARENTS".to_string(),
                title: format!("Fehlender {}: {}", missing_side, display_name),
                description: format!("Für {} ist der {} noch unbekannt.", display_name, missing_side),
                advice,
                archive_hint,
                links,
                priority_score: score,
                priority_label: label,
                status,
                notes,
                context_json: serde_json::json!({ "type": gap_type_sub }).to_string(),
                created_at: c_at,
                updated_at: u_at,
            });
        }

        // -------------------------------------------------------------
        // Heuristik 2: Fehlender Sterbeeintrag bei vermutetem Tod (> max_age)
        // -------------------------------------------------------------
        let has_no_death = p.death_date.as_deref().map(|s| s.trim().is_empty()).unwrap_or(true);
        if has_no_death {
            if let Some(by) = birth_year {
                if (current_year - by) > max_age {
                    let task_id = format!("task_{}_MISSING_DEATH", p.id);
                    detected_task_ids.insert(task_id.clone());

                    let (score, label) = calculate_priority_score("MISSING_DEATH", is_direct_ancestor, has_context, 0);
                    let archive_hint = if (by + 70) >= 1874 {
                        Some("Sterbejahr vermutlich nach 1874: Standesamtliches Sterberegister am letzten Wohnort durchsuchen.".to_string())
                    } else {
                        Some("Sterbejahr vermutlich vor 1874: Kirchenbuch (Begräbnisse/Totenzettel) der Heimat- oder Wohnpfarrei einsehen.".to_string())
                    };

                    let advice = format!(
                        "Ermittle den letzten bekannten Aufenthaltsort von {} (z. B. aus der Heirat oder den Geburten der Kinder) und prüfe dortige Sterberegister.",
                        display_name
                    );

                    let links = generate_archive_links(
                        p.given_name.as_deref(),
                        p.surname.as_deref(),
                        Some(by + 70), // geschätztes Sterbejahr
                        ref_place,
                    );

                    let (status, notes, c_at, u_at) = persisted
                        .get(&task_id)
                        .map(|pt| (pt.status.clone(), pt.notes.clone(), pt.created_at.clone(), pt.updated_at.clone()))
                        .unwrap_or_else(|| ("open".to_string(), None, now_iso.clone(), now_iso.clone()));

                    tasks.push(ResearchTaskDto {
                        id: task_id,
                        person_id: p.id.clone(),
                        person_name: display_name.clone(),
                        person_birth_date: p.birth_date.clone(),
                        person_birth_place: p.birth_place.clone(),
                        person_death_date: p.death_date.clone(),
                        person_death_place: p.death_place.clone(),
                        person_sex: p.sex.clone(),
                        proband_code: proband_code.clone(),
                        generation,
                        gap_type: "MISSING_DEATH".to_string(),
                        title: format!("Fehlender Sterbeeintrag: {}", display_name),
                        description: format!(
                            "{} wurde ca. {} geboren (vor {} Jahren), es ist jedoch kein Sterbedatum hinterlegt.",
                            display_name, by, current_year - by
                        ),
                        advice,
                        archive_hint,
                        links,
                        priority_score: score,
                        priority_label: label,
                        status,
                        notes,
                        context_json: serde_json::json!({ "birth_year": by }).to_string(),
                        created_at: c_at,
                        updated_at: u_at,
                    });
                }
            }
        }

        // -------------------------------------------------------------
        // Heuristik 3: Fehlende Lebensorte (Geburtsort / Sterbeort)
        // -------------------------------------------------------------
        let has_birth_date = p.birth_date.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);
        let has_no_birth_place = p.birth_place.as_deref().map(|s| s.trim().is_empty()).unwrap_or(true);
        if has_birth_date && has_no_birth_place {
            let task_id = format!("task_{}_MISSING_BIRTH_PLACE", p.id);
            detected_task_ids.insert(task_id.clone());

            let (score, label) = calculate_priority_score("MISSING_PLACE", is_direct_ancestor, false, 0);
            let advice = format!(
                "Das Geburtsdatum ({}) von {} ist bekannt, jedoch nicht der Geburtsort. Prüfe Heirats- oder Sterbeurkunden der Person bzw. deren Kinder auf Herkunftsvermerke.",
                p.birth_date.as_deref().unwrap_or(""), display_name
            );
            let links = generate_archive_links(
                p.given_name.as_deref(),
                p.surname.as_deref(),
                birth_year,
                p.death_place.as_deref(),
            );

            let (status, notes, c_at, u_at) = persisted
                .get(&task_id)
                .map(|pt| (pt.status.clone(), pt.notes.clone(), pt.created_at.clone(), pt.updated_at.clone()))
                .unwrap_or_else(|| ("open".to_string(), None, now_iso.clone(), now_iso.clone()));

            tasks.push(ResearchTaskDto {
                id: task_id,
                person_id: p.id.clone(),
                person_name: display_name.clone(),
                person_birth_date: p.birth_date.clone(),
                person_birth_place: p.birth_place.clone(),
                person_death_date: p.death_date.clone(),
                person_death_place: p.death_place.clone(),
                person_sex: p.sex.clone(),
                proband_code: proband_code.clone(),
                generation,
                gap_type: "MISSING_PLACE".to_string(),
                title: format!("Fehlender Geburtsort: {}", display_name),
                description: format!("Das Geburtsdatum von {} ist erfasst, der Geburtsort fehlt jedoch.", display_name),
                advice,
                archive_hint: Some("Meyers Gazetteer oder GenWiki zur Lokalisierung von Pfarreien heranziehen.".to_string()),
                links,
                priority_score: score,
                priority_label: label,
                status,
                notes,
                context_json: serde_json::json!({ "missing": "birth_place" }).to_string(),
                created_at: c_at,
                updated_at: u_at,
            });
        }

        let has_death_date = p.death_date.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);
        let has_no_death_place = p.death_place.as_deref().map(|s| s.trim().is_empty()).unwrap_or(true);
        if has_death_date && has_no_death_place {
            let task_id = format!("task_{}_MISSING_DEATH_PLACE", p.id);
            detected_task_ids.insert(task_id.clone());

            let (score, label) = calculate_priority_score("MISSING_PLACE", is_direct_ancestor, false, -5);
            let advice = format!(
                "Das Sterbedatum ({}) von {} ist bekannt, jedoch nicht der Sterbeort. Suche nach Nachlassakten oder Eintragungen bei den überlebenden Angehörigen.",
                p.death_date.as_deref().unwrap_or(""), display_name
            );
            let links = generate_archive_links(
                p.given_name.as_deref(),
                p.surname.as_deref(),
                death_year,
                p.birth_place.as_deref(),
            );

            let (status, notes, c_at, u_at) = persisted
                .get(&task_id)
                .map(|pt| (pt.status.clone(), pt.notes.clone(), pt.created_at.clone(), pt.updated_at.clone()))
                .unwrap_or_else(|| ("open".to_string(), None, now_iso.clone(), now_iso.clone()));

            tasks.push(ResearchTaskDto {
                id: task_id,
                person_id: p.id.clone(),
                person_name: display_name.clone(),
                person_birth_date: p.birth_date.clone(),
                person_birth_place: p.birth_place.clone(),
                person_death_date: p.death_date.clone(),
                person_death_place: p.death_place.clone(),
                person_sex: p.sex.clone(),
                proband_code: proband_code.clone(),
                generation,
                gap_type: "MISSING_PLACE".to_string(),
                title: format!("Fehlender Sterbeort: {}", display_name),
                description: format!("Das Sterbedatum von {} ist erfasst, der Sterbeort fehlt jedoch.", display_name),
                advice,
                archive_hint: Some("Standesamt oder Pfarrei am Wohnort der Familie prüfen.".to_string()),
                links,
                priority_score: score,
                priority_label: label,
                status,
                notes,
                context_json: serde_json::json!({ "missing": "death_place" }).to_string(),
                created_at: c_at,
                updated_at: u_at,
            });
        }

        // -------------------------------------------------------------
        // Heuristik 4: Auffällige Kinderlücken (Geschwisterabstand)
        // -------------------------------------------------------------
        // Wir prüfen Kinder pro Elternteil nur für den Vater (oder wenn kein Vater vorhanden für die Mutter),
        // um Duplikate für dasselbe Elternpaar zu vermeiden.
        let should_check_children = if p.sex.as_deref() == Some("M") {
            true
        } else if p.sex.as_deref() == Some("F") {
            p.spouses.is_empty() // alleinstehende Mutter
        } else {
            true
        };

        // GEDCOM 7.0 `NO CHIL` (explizite Kinderlosigkeit) respektieren -> keine Kinderlücken melden
        let has_no_chil: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM events WHERE event_kind = 'non_event' AND tag = 'CHIL' AND ((owner_type = 'INDI' AND owner_id = ?1) OR (owner_type = 'FAM' AND owner_id IN (SELECT id FROM families WHERE husband_id = ?1 OR wife_id = ?1))))",
                [&p.id],
                |r| r.get(0),
            )
            .unwrap_or(false);

        if should_check_children && !has_no_chil && p.children_ids.len() >= 2 {
            let mut dated_children: Vec<(&Person, f64)> = Vec::new();
            for cid in &p.children_ids {
                if let Some(cp) = person_map.get(cid) {
                    if let Some(bd) = cp.birth_date.as_deref() {
                        if let Some(fy) = parse_date_fractional_year(bd) {
                            dated_children.push((cp, fy));
                        }
                    }
                }
            }

            dated_children.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

            for w in dated_children.windows(2) {
                let (c1, y1) = w[0];
                let (c2, y2) = w[1];
                let diff = y2 - y1;

                if diff >= (child_gap_thresh as f64) && diff <= 15.0 {
                    let task_id = format!("task_{}_CHILD_GAP_{}_{}", p.id, c1.id, c2.id);
                    detected_task_ids.insert(task_id.clone());

                    let c1_name = format!("{} {}", c1.given_name.as_deref().unwrap_or(""), c1.surname.as_deref().unwrap_or("")).trim().to_string();
                    let c2_name = format!("{} {}", c2.given_name.as_deref().unwrap_or(""), c2.surname.as_deref().unwrap_or("")).trim().to_string();

                    let (score, label) = calculate_priority_score("CHILD_GAP", is_direct_ancestor, has_context, 0);
                    let advice = format!(
                        "Zwischen den Geburten von {} ({}) und {} ({}) liegen ca. {:.1} Jahre. In historischen Zeiten folgten Geburten meist in 2- bis 3-Jahres-Abständen. Durchsuche das Tauf- und Sterberegister der Pfarrei in den Jahren {:.0} bis {:.0} nach früh verstorbenen Kindern oder Totgeburten dieser Familie.",
                        c1_name, c1.birth_date.as_deref().unwrap_or("?"),
                        c2_name, c2.birth_date.as_deref().unwrap_or("?"),
                        diff, y1, y2
                    );

                    let links = generate_archive_links(
                        None,
                        p.surname.as_deref(),
                        Some((y1 + diff / 2.0) as i32),
                        ref_place,
                    );

                    let (status, notes, c_at, u_at) = persisted
                        .get(&task_id)
                        .map(|pt| (pt.status.clone(), pt.notes.clone(), pt.created_at.clone(), pt.updated_at.clone()))
                        .unwrap_or_else(|| ("open".to_string(), None, now_iso.clone(), now_iso.clone()));

                    tasks.push(ResearchTaskDto {
                        id: task_id,
                        person_id: p.id.clone(),
                        person_name: display_name.clone(),
                        person_birth_date: p.birth_date.clone(),
                        person_birth_place: p.birth_place.clone(),
                        person_death_date: p.death_date.clone(),
                        person_death_place: p.death_place.clone(),
                        person_sex: p.sex.clone(),
                        proband_code: proband_code.clone(),
                        generation,
                        gap_type: "CHILD_GAP".to_string(),
                        title: format!("Kinderlücke ({:.1} Jahre): Familie {}", diff, display_name),
                        description: format!(
                            "Großer zeitlicher Abstand zwischen Kind {} ({:.0}) und Kind {} ({:.0}).",
                            c1_name, y1, c2_name, y2
                        ),
                        advice,
                        archive_hint: Some("Tauf- und Begräbnisregister der Heimatpfarrei für diesen Zeitraum prüfen.".to_string()),
                        links,
                        priority_score: score,
                        priority_label: label,
                        status,
                        notes,
                        context_json: serde_json::json!({
                            "child1_id": c1.id,
                            "child2_id": c2.id,
                            "gap_years": diff
                        }).to_string(),
                        created_at: c_at,
                        updated_at: u_at,
                    });
                }
            }
        }
    }

    // -------------------------------------------------------------
    // Hybrid-Check: Vorhandene persistierte Aufgaben, die mittlerweile gelöst wurden
    // Wenn eine Aufgabe in SQLite existiert, aber nicht mehr in detected_task_ids ist:
    // Falls sie noch auf 'open' oder 'in_progress' stand, wurde sie automatisch durch Datenänderung gelöst!
    // -------------------------------------------------------------
    for (saved_id, pt) in &persisted {
        if !detected_task_ids.contains(saved_id) {
            if target_person_ids.contains(&pt.person_id) {
                if let Some(p) = person_map.get(&pt.person_id) {
                    let display_name = format!(
                        "{} {}",
                        p.given_name.as_deref().unwrap_or(""),
                        p.surname.as_deref().unwrap_or("")
                    ).trim().to_string();

                    let auto_status = if pt.status == "open" || pt.status == "in_progress" {
                        "completed".to_string()
                    } else {
                        pt.status.clone()
                    };

                    tasks.push(ResearchTaskDto {
                        id: saved_id.clone(),
                        person_id: pt.person_id.clone(),
                        person_name: if display_name.is_empty() { p.id.clone() } else { display_name },
                        person_birth_date: p.birth_date.clone(),
                        person_birth_place: p.birth_place.clone(),
                        person_death_date: p.death_date.clone(),
                        person_death_place: p.death_place.clone(),
                        person_sex: p.sex.clone(),
                        proband_code: None,
                        generation: None,
                        gap_type: pt.gap_type.clone(),
                        title: format!("Erledigte Lücke: {}", pt.gap_type),
                        description: "Diese Lücke wurde durch die Ergänzung der entsprechenden Daten im Stammbaum geschlossen.".to_string(),
                        advice: "Bereits vollständig erfasst.".to_string(),
                        archive_hint: None,
                        links: ExternalArchiveLinks {
                            matricula_url: None,
                            archion_url: None,
                            familysearch_url: None,
                            meyers_url: None,
                        },
                        priority_score: pt.priority_score,
                        priority_label: "low".to_string(),
                        status: auto_status,
                        notes: pt.notes.clone(),
                        context_json: pt.context_json.clone(),
                        created_at: pt.created_at.clone(),
                        updated_at: pt.updated_at.clone(),
                    });
                }
            }
        }
    }

    // Sort tasks: Primary by status ('open' / 'in_progress' first, then 'completed', then 'ignored'),
    // then by priority_score descending.
    tasks.sort_by(|a, b| {
        let status_order = |s: &str| match s {
            "in_progress" => 0,
            "open" => 1,
            "completed" => 2,
            "ignored" => 3,
            _ => 4,
        };
        let s_a = status_order(&a.status);
        let s_b = status_order(&b.status);
        if s_a != s_b {
            s_a.cmp(&s_b)
        } else {
            b.priority_score.cmp(&a.priority_score)
        }
    });

    Ok(tasks)
}

pub fn calculate_statistics(tasks: &[ResearchTaskDto]) -> ResearchStatsDto {
    let mut stats = ResearchStatsDto {
        total_gaps: tasks.len(),
        open_count: 0,
        in_progress_count: 0,
        completed_count: 0,
        ignored_count: 0,
        missing_parents_count: 0,
        missing_death_count: 0,
        missing_place_count: 0,
        child_gap_count: 0,
    };

    for t in tasks {
        match t.status.as_str() {
            "open" => stats.open_count += 1,
            "in_progress" => stats.in_progress_count += 1,
            "completed" => stats.completed_count += 1,
            "ignored" => stats.ignored_count += 1,
            _ => {}
        }
        match t.gap_type.as_str() {
            "MISSING_PARENTS" => stats.missing_parents_count += 1,
            "MISSING_DEATH" => stats.missing_death_count += 1,
            "MISSING_PLACE" => stats.missing_place_count += 1,
            "CHILD_GAP" => stats.child_gap_count += 1,
            _ => {}
        }
    }

    stats
}

pub fn upsert_task_status(
    conn: &Connection,
    task_id: &str,
    person_id: &str,
    gap_type: &str,
    context_json: &str,
    status: &str,
    notes: Option<&str>,
    priority_score: i32,
) -> Result<(), String> {
    let now_iso = chrono::Local::now().to_rfc3339();
    conn.execute(
        "INSERT INTO research_tasks (id, person_id, gap_type, context_json, status, priority_score, notes, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(id) DO UPDATE SET
            status = excluded.status,
            notes = excluded.notes,
            updated_at = excluded.updated_at",
        rusqlite::params![
            task_id,
            person_id,
            gap_type,
            context_json,
            status,
            priority_score,
            notes,
            now_iso,
            now_iso
        ],
    )
    .map_err(|e| format!("Fehler beim Speichern der Recherche-Aufgabe: {}", e))?;

    Ok(())
}

fn person_display_name(p: &Person) -> String {
    let name_str = format!(
        "{} {}",
        p.given_name.as_deref().unwrap_or(""),
        p.surname.as_deref().unwrap_or("")
    )
    .trim()
    .to_string();
    if name_str.is_empty() {
        p.id.clone()
    } else {
        name_str
    }
}

fn make_person_summary(
    p: &Person,
    generation_in_branch: usize,
    is_married_in: bool,
) -> BranchPersonSummary {
    BranchPersonSummary {
        id: p.id.clone(),
        name: person_display_name(p),
        birth_date: p.birth_date.clone(),
        death_date: p.death_date.clone(),
        birth_place: p.birth_place.clone(),
        death_place: p.death_place.clone(),
        sex: p.sex.clone(),
        generation_in_branch,
        is_married_in,
    }
}

/// Normalisiert Nachnamen (Kleinschreibung, Umlaute, Adelspräfixe)
fn normalize_surname_base(raw: &str) -> String {
    let mut s = raw
        .trim()
        .to_lowercase()
        .replace('ä', "ae")
        .replace('ö', "oe")
        .replace('ü', "ue")
        .replace('ß', "ss");
    for prefix in ["von der ", "von den ", "von dem ", "von ", "van der ", "van ", "zu ", "de "] {
        if let Some(rest) = s.strip_prefix(prefix) {
            if rest.trim().len() >= 2 {
                s = rest.trim().to_string();
                break;
            }
        }
    }
    s.chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == ' ')
        .collect::<String>()
        .trim()
        .to_string()
}

/// Einfache deutsche phonetische Reduktion (z. B. Meier/Meyer/Maier/Mayer -> meier)
fn phonetic_surname_key(raw: &str) -> String {
    let base = normalize_surname_base(raw);
    if base.is_empty() {
        return base;
    }
    let replaced = base
        .replace("sch", "sh")
        .replace("ph", "f")
        .replace("ck", "k")
        .replace("dt", "t")
        .replace("th", "t")
        .replace("ay", "ei")
        .replace("ai", "ei")
        .replace("ey", "ei")
        .replace('y', "i")
        .replace("ae", "e")
        .replace("oe", "o")
        .replace("ue", "u")
        .replace('c', "k")
        .replace('v', "f")
        .replace('z', "s");

    // Doppelbuchstaben reduzieren (z. B. Mueller / Muler, Schmidt / Schmit)
    let mut out = String::with_capacity(replaced.len());
    let mut prev: Option<char> = None;
    for ch in replaced.chars() {
        if ch == ' ' || ch == '-' {
            continue;
        }
        if prev != Some(ch) {
            out.push(ch);
            prev = Some(ch);
        }
    }
    out
}

/// Alle Nachnamen einer Person (primär + alt_names) als (original, base_norm, phonetic_key, is_alt)
fn collect_person_surnames(p: &Person) -> Vec<(String, String, String, bool)> {
    let mut out = Vec::new();
    let mut seen_base = HashSet::new();

    if let Some(ref sn) = p.surname {
        let trimmed = sn.trim();
        if !trimmed.is_empty() && trimmed != "?" {
            let base = normalize_surname_base(trimmed);
            if base.len() >= 2 && seen_base.insert(base.clone()) {
                let phon = phonetic_surname_key(trimmed);
                out.push((trimmed.to_string(), base, phon, false));
            }
        }
    }

    for alt in &p.alt_names {
        if let Some(ref sn) = alt.surname {
            let trimmed = sn.trim();
            if !trimmed.is_empty() && trimmed != "?" {
                let base = normalize_surname_base(trimmed);
                if base.len() >= 2 && seen_base.insert(base.clone()) {
                    let phon = phonetic_surname_key(trimmed);
                    out.push((trimmed.to_string(), base, phon, true));
                }
            }
        }
    }

    out
}

/// Tokenisiert Vornamen (inkl. Alternativnamen) für exakten und teilweisen Abgleich
fn collect_given_name_tokens(p: &Person) -> HashSet<String> {
    let mut tokens = HashSet::new();
    let mut add_str = |s: &str| {
        for tok in s.split(|c: char| c.is_whitespace() || c == '-' || c == ',' || c == '.') {
            let norm = tok
                .trim()
                .to_lowercase()
                .replace('ä', "ae")
                .replace('ö', "oe")
                .replace('ü', "ue")
                .replace('ß', "ss");
            if norm.len() >= 2 {
                tokens.insert(norm);
            }
        }
    };

    if let Some(ref gn) = p.given_name {
        add_str(gn);
    }
    for alt in &p.alt_names {
        if let Some(ref gn) = alt.given_name {
            add_str(gn);
        }
    }
    tokens
}

fn places_match(p1: Option<&str>, p2: Option<&str>) -> Option<String> {
    let (Some(a), Some(b)) = (p1, p2) else {
        return None;
    };
    let a_trim = a.trim();
    let b_trim = b.trim();
    if a_trim.is_empty() || b_trim.is_empty() {
        return None;
    }
    let a_lc = a_trim.to_lowercase();
    let b_lc = b_trim.to_lowercase();
    if a_lc == b_lc || a_lc.contains(&b_lc) || b_lc.contains(&a_lc) {
        return Some(a_trim.to_string());
    }
    // Vergleiche ersten Ortsbestandteil vor Komma (z. B. "Münster, Westfalen" vs. "Münster")
    let a_head = a_lc.split(',').next().unwrap_or("").trim();
    let b_head = b_lc.split(',').next().unwrap_or("").trim();
    if a_head.len() >= 3 && a_head == b_head {
        return Some(a_trim.split(',').next().unwrap_or(a_trim).trim().to_string());
    }
    None
}

fn sex_compatible_for_duplicate(s1: Option<&str>, s2: Option<&str>) -> bool {
    let norm = |s: Option<&str>| {
        s.map(|v| v.trim().to_uppercase())
            .filter(|v| v == "M" || v == "F")
    };
    match (norm(s1), norm(s2)) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    }
}

#[derive(Debug, Clone)]
struct PersistedBranchState {
    status: String,
    notes: Option<String>,
    updated_at: String,
}

fn load_isolated_branch_states(conn: &Connection) -> HashMap<String, PersistedBranchState> {
    let mut map = HashMap::new();
    let Ok(mut stmt) = conn.prepare(
        "SELECT anchor_person_id, status, notes, updated_at FROM isolated_branch_states",
    ) else {
        return map;
    };
    let Ok(rows) = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            PersistedBranchState {
                status: row.get(1)?,
                notes: row.get(2)?,
                updated_at: row.get(3)?,
            },
        ))
    }) else {
        return map;
    };
    for r in rows.flatten() {
        map.insert(r.0, r.1);
    }
    map
}

fn load_configured_root_ancestors(conn: &Connection) -> HashSet<String> {
    let mut set = HashSet::new();
    let Ok(mut stmt) = conn.prepare("SELECT person_id FROM root_ancestors") else {
        return set;
    };
    let Ok(rows) = stmt.query_map([], |row| row.get::<_, String>(0)) else {
        return set;
    };
    for pid in rows.flatten() {
        set.insert(pid);
    }
    set
}

#[derive(Debug, Clone)]
struct AssocLink {
    owner_id: String,
    target_person_id: String,
    role: String,
}

fn load_person_associations(conn: &Connection) -> Vec<AssocLink> {
    let mut out = Vec::new();
    let Ok(mut stmt) = conn.prepare(
        "SELECT owner_id, target_person_id, COALESCE(NULLIF(TRIM(role_phrase), ''), COALESCE(role, ''))
         FROM associations
         WHERE owner_type = 'INDI'
           AND target_person_id IS NOT NULL
           AND TRIM(target_person_id) != ''",
    ) else {
        return out;
    };
    let Ok(rows) = stmt.query_map([], |row| {
        Ok(AssocLink {
            owner_id: row.get(0)?,
            target_person_id: row.get(1)?,
            role: row.get(2)?,
        })
    }) else {
        return out;
    };
    for link in rows.flatten() {
        out.push(link);
    }
    out
}

pub fn upsert_isolated_branch_state(
    conn: &Connection,
    anchor_person_id: &str,
    member_person_ids: &[String],
    status: &str,
    notes: Option<&str>,
) -> Result<(), String> {
    let clean_status = match status.trim() {
        "open" | "separate" | "ignored" => status.trim(),
        other => return Err(format!("Ungültiger Zweig-Status: {}", other)),
    };
    let clean_notes = notes
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    // Alte Schlüssel derselben Komponente aufräumen, falls sich der Anchor geändert hat
    for pid in member_person_ids {
        if pid != anchor_person_id {
            let _ = conn.execute(
                "DELETE FROM isolated_branch_states WHERE anchor_person_id = ?1",
                [pid],
            );
        }
    }

    if clean_status == "open" && clean_notes.is_none() {
        conn.execute(
            "DELETE FROM isolated_branch_states WHERE anchor_person_id = ?1",
            [anchor_person_id],
        )
        .map_err(|e| format!("Fehler beim Zurücksetzen des Zweig-Status: {}", e))?;
        return Ok(());
    }

    let now_iso = chrono::Local::now().to_rfc3339();
    conn.execute(
        "INSERT INTO isolated_branch_states (anchor_person_id, status, notes, updated_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(anchor_person_id) DO UPDATE SET
            status = excluded.status,
            notes = excluded.notes,
            updated_at = excluded.updated_at",
        rusqlite::params![anchor_person_id, clean_status, clean_notes, now_iso],
    )
    .map_err(|e| format!("Fehler beim Speichern des Zweig-Status: {}", e))?;

    Ok(())
}

/// Vorab normalisiertes Personen-Profil für schnelles paarweises Matching (O(1) Lookup statt
/// wiederholter String-/Phonetik-Normalisierung in verschachtelten Schleifen).
struct PersonMatchProfile {
    surnames: Vec<(String, String, String, bool)>,
    given_tokens: HashSet<String>,
    birth_year: Option<i32>,
    death_year: Option<i32>,
}

impl PersonMatchProfile {
    fn from_person(p: &Person) -> Self {
        Self {
            surnames: collect_person_surnames(p),
            given_tokens: collect_given_name_tokens(p),
            birth_year: p.birth_date.as_deref().and_then(extract_year),
            death_year: p.death_date.as_deref().and_then(extract_year),
        }
    }
}

fn evaluate_pair_suggestion(
    iso_p: &Person,
    iso_prof: &PersonMatchProfile,
    target_p: &Person,
    target_prof: &PersonMatchProfile,
    target_scope: &str,
    target_branch_id: Option<usize>,
    iso_is_missing_parents: bool,
    target_is_missing_parents: bool,
) -> Option<SuggestedConnection> {
    let iso_surnames = &iso_prof.surnames;
    let target_surnames = &target_prof.surnames;
    if iso_surnames.is_empty() || target_surnames.is_empty() {
        return None;
    }

    // Besten Nachnamen-Treffer ermitteln (Exakt > Alternativname > Phonetik)
    let mut best_sn_match: Option<(u32, MatchReasonItem, String)> = None;
    for (orig_a, base_a, phon_a, alt_a) in iso_surnames {
        for (_orig_b, base_b, phon_b, alt_b) in target_surnames {
            if base_a == base_b {
                let (pts, code) = if *alt_a || *alt_b {
                    (32, "alt_name_match")
                } else {
                    (35, "same_surname")
                };
                let cand = (
                    pts,
                    MatchReasonItem {
                        code: code.to_string(),
                        text_param: Some(orig_a.clone()),
                        diff_years: None,
                    },
                    orig_a.clone(),
                );
                if best_sn_match.as_ref().map_or(true, |b| pts > b.0) {
                    best_sn_match = Some(cand);
                }
            } else if !phon_a.is_empty() && phon_a == phon_b {
                let pts = 28;
                let cand = (
                    pts,
                    MatchReasonItem {
                        code: "phonetic_surname".to_string(),
                        text_param: Some(orig_a.clone()),
                        diff_years: None,
                    },
                    orig_a.clone(),
                );
                if best_sn_match.as_ref().map_or(true, |b| pts > b.0) {
                    best_sn_match = Some(cand);
                }
            }
        }
    }

    let (sn_score, sn_reason, sn_label) = best_sn_match?;

    let iso_given = &iso_prof.given_tokens;
    let target_given = &target_prof.given_tokens;
    let given_exact = !iso_given.is_empty() && iso_given == target_given;
    let given_overlap = !iso_given.is_empty() && !target_given.is_empty() && !iso_given.is_disjoint(target_given);
    let given_conflict = !iso_given.is_empty() && !target_given.is_empty() && iso_given.is_disjoint(target_given);

    let iso_by = iso_prof.birth_year;
    let iso_dy = iso_prof.death_year;
    let target_by = target_prof.birth_year;
    let target_dy = target_prof.death_year;

    let birth_diff_signed = match (iso_by, target_by) {
        (Some(y1), Some(y2)) => Some(y1 - y2),
        _ => None,
    };
    let ref_diff_signed = birth_diff_signed.or_else(|| match (iso_by.or(iso_dy), target_by.or(target_dy)) {
        (Some(y1), Some(y2)) => Some(y1 - y2),
        _ => None,
    });

    let matched_place = places_match(iso_p.birth_place.as_deref(), target_p.birth_place.as_deref())
        .or_else(|| places_match(iso_p.death_place.as_deref(), target_p.death_place.as_deref()))
        .or_else(|| places_match(iso_p.birth_place.as_deref(), target_p.death_place.as_deref()))
        .or_else(|| places_match(iso_p.death_place.as_deref(), target_p.birth_place.as_deref()));

    // 1) Prüfung: Mögliches Duplikat (dieselbe reale Person -> Zusammenführen)
    let can_be_duplicate = sex_compatible_for_duplicate(iso_p.sex.as_deref(), target_p.sex.as_deref())
        && !given_conflict
        && birth_diff_signed.map_or(true, |d| d.abs() <= 5)
        && match (iso_dy, target_dy) {
            (Some(d1), Some(d2)) => (d1 - d2).abs() <= 5,
            _ => true,
        };

    if can_be_duplicate && (given_exact || given_overlap) {
        let mut dup_score = sn_score;
        let mut reasons = vec![sn_reason.clone()];
        let mut reason_text = vec![format!("Nachname '{}'", sn_label)];

        if given_exact {
            dup_score += 30;
            reasons.push(MatchReasonItem {
                code: "given_name_exact".to_string(),
                text_param: iso_p.given_name.clone(),
                diff_years: None,
            });
            reason_text.push("Gleicher Vorname".to_string());
        } else if given_overlap {
            dup_score += 20;
            reasons.push(MatchReasonItem {
                code: "given_name_partial".to_string(),
                text_param: iso_p.given_name.clone(),
                diff_years: None,
            });
            reason_text.push("Ähnlicher Vorname".to_string());
        }

        if let Some(diff) = birth_diff_signed.map(|d| d.abs()) {
            if diff == 0 {
                dup_score += 25;
                reasons.push(MatchReasonItem {
                    code: "birth_year_exact".to_string(),
                    text_param: None,
                    diff_years: Some(0),
                });
                reason_text.push("Gleiches Geburtsjahr".to_string());
            } else if diff <= 2 {
                dup_score += 20;
                reasons.push(MatchReasonItem {
                    code: "birth_year_close".to_string(),
                    text_param: None,
                    diff_years: Some(diff),
                });
                reason_text.push(format!("Geburtsjahr ±{} J.", diff));
            } else {
                dup_score += 12;
                reasons.push(MatchReasonItem {
                    code: "birth_year_close".to_string(),
                    text_param: None,
                    diff_years: Some(diff),
                });
                reason_text.push(format!("Geburtsjahr ±{} J.", diff));
            }
        }

        if let Some(ref pl) = matched_place {
            dup_score += 15;
            reasons.push(MatchReasonItem {
                code: "same_place".to_string(),
                text_param: Some(pl.clone()),
                diff_years: None,
            });
            reason_text.push(format!("Ort '{}'", pl));
        }

        dup_score = dup_score.min(99);
        if dup_score >= 70 {
            return Some(SuggestedConnection {
                isolated_person_id: iso_p.id.clone(),
                isolated_person_name: person_display_name(iso_p),
                main_person_id: target_p.id.clone(),
                main_person_name: person_display_name(target_p),
                match_reason: reason_text.join(" • "),
                confidence_score: dup_score,
                suggestion_kind: "duplicate".to_string(),
                target_scope: target_scope.to_string(),
                target_branch_id,
                suggested_relation: "same_person".to_string(),
                reason_items: reasons,
            });
        }
    }

    // 2) Prüfung: Mögliche Verwandtschaftsbeziehung (Elternteil / Kind / Geschwister / Partner)
    let mut rel_score = sn_score;
    let mut reasons = vec![sn_reason];
    let mut reason_text = vec![format!("Nachname '{}'", sn_label)];
    let mut suggested_relation = "sibling_or_spouse".to_string();

    if let Some(ref pl) = matched_place {
        rel_score += 25;
        reasons.push(MatchReasonItem {
            code: "same_place".to_string(),
            text_param: Some(pl.clone()),
            diff_years: None,
        });
        reason_text.push(format!("Ort '{}'", pl));
    }

    if let Some(signed_diff) = ref_diff_signed {
        let abs_diff = signed_diff.abs();
        if (18..=45).contains(&abs_diff) {
            rel_score += 20;
            // signed_diff = iso_year - target_year
            // > 0 => iso ist jünger => target ist möglicher Elternteil von iso
            if signed_diff > 0 {
                suggested_relation = "main_is_parent".to_string();
                if iso_is_missing_parents {
                    rel_score += 8;
                }
            } else {
                suggested_relation = "isolated_is_parent".to_string();
                if target_is_missing_parents {
                    rel_score += 8;
                }
            }
            reasons.push(MatchReasonItem {
                code: "generation_gap".to_string(),
                text_param: None,
                diff_years: Some(abs_diff),
            });
            reason_text.push(format!("Generationsabstand ({} J.)", abs_diff));
        } else if abs_diff <= 15 {
            rel_score += 15;
            suggested_relation = "sibling_or_spouse".to_string();
            reasons.push(MatchReasonItem {
                code: "birth_year_close".to_string(),
                text_param: None,
                diff_years: Some(abs_diff),
            });
            reason_text.push(format!("Zeitlich nahe (±{} J.)", abs_diff));
        } else {
            return None;
        }
    } else if matched_place.is_none() {
        return None;
    }

    rel_score = rel_score.min(95);
    if rel_score >= 65 {
        Some(SuggestedConnection {
            isolated_person_id: iso_p.id.clone(),
            isolated_person_name: person_display_name(iso_p),
            main_person_id: target_p.id.clone(),
            main_person_name: person_display_name(target_p),
            match_reason: reason_text.join(" • "),
            confidence_score: rel_score,
            suggestion_kind: "relationship".to_string(),
            target_scope: target_scope.to_string(),
            target_branch_id,
            suggested_relation,
            reason_items: reasons,
        })
    } else {
        None
    }
}

pub fn find_isolated_branches(
    conn: &Connection,
    all_persons: &[Person],
    active_proband_id: Option<&str>,
) -> Result<IsolatedBranchesResultDto, String> {
    if all_persons.is_empty() {
        return Ok(IsolatedBranchesResultDto {
            total_persons: 0,
            total_components: 0,
            main_tree_person_count: 0,
            main_tree_earliest_year: None,
            main_tree_latest_year: None,
            global_earliest_year: None,
            global_latest_year: None,
            isolated_branches_count: 0,
            isolated_individuals_count: 0,
            isolated_persons_total: 0,
            branches_with_suggestions_count: 0,
            configured_other_trees_count: 0,
            ignored_or_separate_count: 0,
            branches: Vec::new(),
        });
    }

    let person_map: HashMap<&str, &Person> = all_persons.iter().map(|p| (p.id.as_str(), p)).collect();
    let configured_roots = load_configured_root_ancestors(conn);
    let persisted_states = load_isolated_branch_states(conn);
    let associations = load_person_associations(conn);

    // Globale Zeitspanne für Mini-Zeitstrahl
    let mut global_earliest_year: Option<i32> = None;
    let mut global_latest_year: Option<i32> = None;
    for p in all_persons {
        if let Some(by) = p.birth_date.as_deref().and_then(extract_year) {
            global_earliest_year = Some(global_earliest_year.map_or(by, |ey| ey.min(by)));
            global_latest_year = Some(global_latest_year.map_or(by, |ly| ly.max(by)));
        }
        if let Some(dy) = p.death_date.as_deref().and_then(extract_year) {
            global_earliest_year = Some(global_earliest_year.map_or(dy, |ey| ey.min(dy)));
            global_latest_year = Some(global_latest_year.map_or(dy, |ly| ly.max(dy)));
        }
    }

    // 1. Ungerichtete Adjazenzliste für Zusammenhangskomponenten aufbauen
    let mut adj: HashMap<&str, HashSet<&str>> = HashMap::new();
    for p in all_persons {
        adj.entry(&p.id).or_default();

        for parent_id in &p.parent_ids {
            if person_map.contains_key(parent_id.as_str()) {
                adj.entry(&p.id).or_default().insert(parent_id.as_str());
                adj.entry(parent_id.as_str()).or_default().insert(&p.id);
            }
        }
        if let Some(ref fid) = p.father_id {
            if person_map.contains_key(fid.as_str()) {
                adj.entry(&p.id).or_default().insert(fid.as_str());
                adj.entry(fid.as_str()).or_default().insert(&p.id);
            }
        }
        if let Some(ref mid) = p.mother_id {
            if person_map.contains_key(mid.as_str()) {
                adj.entry(&p.id).or_default().insert(mid.as_str());
                adj.entry(mid.as_str()).or_default().insert(&p.id);
            }
        }
        for ch_id in &p.children_ids {
            if person_map.contains_key(ch_id.as_str()) {
                adj.entry(&p.id).or_default().insert(ch_id.as_str());
                adj.entry(ch_id.as_str()).or_default().insert(&p.id);
            }
        }
        for sp in &p.spouses {
            if person_map.contains_key(sp.id.as_str()) {
                adj.entry(&p.id).or_default().insert(sp.id.as_str());
                adj.entry(sp.id.as_str()).or_default().insert(&p.id);
            }
        }
    }

    // 2. Zusammenhangskomponenten per BFS bestimmen
    let mut visited: HashSet<&str> = HashSet::new();
    let mut components: Vec<Vec<&str>> = Vec::new();

    for p in all_persons {
        let p_id = p.id.as_str();
        if visited.contains(p_id) {
            continue;
        }
        let mut comp = Vec::new();
        let mut queue = VecDeque::new();
        visited.insert(p_id);
        queue.push_back(p_id);

        while let Some(curr) = queue.pop_front() {
            comp.push(curr);
            if let Some(neighbors) = adj.get(curr) {
                for &neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        visited.insert(neighbor);
                        queue.push_back(neighbor);
                    }
                }
            }
        }
        components.push(comp);
    }

    let total_components = components.len();

    // 3. Hauptstamm-Komponente bestimmen
    let mut main_comp_idx = 0;
    let mut max_comp_size = 0;
    for (idx, comp) in components.iter().enumerate() {
        if comp.len() > max_comp_size {
            max_comp_size = comp.len();
            main_comp_idx = idx;
        }
    }

    if let Some(proband_id) = active_proband_id {
        if !proband_id.is_empty() {
            for (idx, comp) in components.iter().enumerate() {
                if comp.iter().any(|&id| id == proband_id) {
                    main_comp_idx = idx;
                    break;
                }
            }
        }
    }

    let main_comp_persons: HashSet<&str> = components
        .get(main_comp_idx)
        .map(|c| c.iter().copied().collect())
        .unwrap_or_default();
    let main_tree_person_count = main_comp_persons.len();

    let mut main_tree_earliest_year: Option<i32> = None;
    let mut main_tree_latest_year: Option<i32> = None;
    for &pid in &main_comp_persons {
        if let Some(p) = person_map.get(pid) {
            if let Some(by) = p.birth_date.as_deref().and_then(extract_year) {
                main_tree_earliest_year = Some(main_tree_earliest_year.map_or(by, |ey| ey.min(by)));
                main_tree_latest_year = Some(main_tree_latest_year.map_or(by, |ly| ly.max(by)));
            }
            if let Some(dy) = p.death_date.as_deref().and_then(extract_year) {
                main_tree_earliest_year = Some(main_tree_earliest_year.map_or(dy, |ey| ey.min(dy)));
                main_tree_latest_year = Some(main_tree_latest_year.map_or(dy, |ly| ly.max(dy)));
            }
        }
    }

    // 4. Pass 1: Alle nicht-Hauptstamm-Komponenten analysieren (Generationen, echte Spitzenahnen, Kanten, Status)
    let mut raw_branches: Vec<IsolatedBranchDto> = Vec::new();

    for (idx, comp) in components.iter().enumerate() {
        if idx == main_comp_idx {
            continue;
        }

        let comp_set: HashSet<&str> = comp.iter().copied().collect();
        let mut comp_persons: Vec<&Person> = comp
            .iter()
            .filter_map(|&id| person_map.get(id).copied())
            .collect();

        // Stabiler Anker-Schlüssel: kleinste Personen-ID der Komponente
        let anchor_person_id = comp_persons
            .iter()
            .map(|p| p.id.as_str())
            .min()
            .unwrap_or("")
            .to_string();

        // Gerichtete Eltern-Kind-Beziehungen & Ehe-Beziehungen innerhalb der Komponente sammeln
        let mut parents_in_comp: HashMap<&str, HashSet<&str>> = HashMap::new();
        let mut children_in_comp: HashMap<&str, HashSet<&str>> = HashMap::new();
        let mut spouses_in_comp: HashMap<&str, HashSet<&str>> = HashMap::new();

        for p in &comp_persons {
            let pid = p.id.as_str();
            parents_in_comp.entry(pid).or_default();
            children_in_comp.entry(pid).or_default();
            spouses_in_comp.entry(pid).or_default();

            for par_id in &p.parent_ids {
                if comp_set.contains(par_id.as_str()) && par_id.as_str() != pid {
                    parents_in_comp.entry(pid).or_default().insert(par_id.as_str());
                    children_in_comp.entry(par_id.as_str()).or_default().insert(pid);
                }
            }
            if let Some(ref fid) = p.father_id {
                if comp_set.contains(fid.as_str()) && fid.as_str() != pid {
                    parents_in_comp.entry(pid).or_default().insert(fid.as_str());
                    children_in_comp.entry(fid.as_str()).or_default().insert(pid);
                }
            }
            if let Some(ref mid) = p.mother_id {
                if comp_set.contains(mid.as_str()) && mid.as_str() != pid {
                    parents_in_comp.entry(pid).or_default().insert(mid.as_str());
                    children_in_comp.entry(mid.as_str()).or_default().insert(pid);
                }
            }
            for ch_id in &p.children_ids {
                if comp_set.contains(ch_id.as_str()) && ch_id.as_str() != pid {
                    children_in_comp.entry(pid).or_default().insert(ch_id.as_str());
                    parents_in_comp.entry(ch_id.as_str()).or_default().insert(pid);
                }
            }
            for sp in &p.spouses {
                if comp_set.contains(sp.id.as_str()) && sp.id.as_str() != pid {
                    spouses_in_comp.entry(pid).or_default().insert(sp.id.as_str());
                    spouses_in_comp.entry(sp.id.as_str()).or_default().insert(pid);
                }
            }
        }

        // Co-Eltern eines gemeinsamen Kindes ebenfalls als Partner-Verbindung erfassen
        for parents in parents_in_comp.values() {
            if parents.len() == 2 {
                let mut iter = parents.iter().copied();
                if let (Some(a), Some(b)) = (iter.next(), iter.next()) {
                    spouses_in_comp.entry(a).or_default().insert(b);
                    spouses_in_comp.entry(b).or_default().insert(a);
                }
            }
        }

        // Topologische Generationenberechnung (zyklussicher über begrenzte Relaxation)
        let mut gen_map: HashMap<&str, i32> = comp_persons.iter().map(|p| (p.id.as_str(), 0)).collect();
        let max_iters = comp_persons.len().min(64);
        for _ in 0..max_iters {
            let mut changed = false;
            for (&par, kids) in &children_in_comp {
                let par_g = *gen_map.get(par).unwrap_or(&0);
                for &ch in kids {
                    let ch_g = *gen_map.get(ch).unwrap_or(&0);
                    if ch_g < par_g + 1 {
                        gen_map.insert(ch, par_g + 1);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        // Angeheiratete Partner erkennen: keine Eltern in der Komponente, aber verheiratet mit jemandem mit Eltern / höherer Generation
        let mut married_in_set: HashSet<&str> = HashSet::new();
        for _ in 0..4 {
            let mut changed = false;
            for p in &comp_persons {
                let pid = p.id.as_str();
                if !parents_in_comp.get(pid).map_or(true, |s| s.is_empty()) {
                    continue;
                }
                let my_g = *gen_map.get(pid).unwrap_or(&0);
                if let Some(sp_set) = spouses_in_comp.get(pid) {
                    let mut best_partner_gen: Option<i32> = None;
                    for &sp_id in sp_set {
                        let sp_has_parents = !parents_in_comp.get(sp_id).map_or(true, |s| s.is_empty());
                        let sp_g = *gen_map.get(sp_id).unwrap_or(&0);
                        if sp_has_parents || sp_g > my_g {
                            best_partner_gen = Some(best_partner_gen.map_or(sp_g, |g| g.max(sp_g)));
                        }
                    }
                    if let Some(target_g) = best_partner_gen {
                        if target_g > 0 {
                            if married_in_set.insert(pid) {
                                changed = true;
                            }
                            if target_g > my_g {
                                gen_map.insert(pid, target_g);
                                changed = true;
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
            // Kinder eines angeheirateten Partners ggf. nachziehen
            for (&par, kids) in &children_in_comp {
                let par_g = *gen_map.get(par).unwrap_or(&0);
                for &ch in kids {
                    let ch_g = *gen_map.get(ch).unwrap_or(&0);
                    if ch_g < par_g + 1 {
                        gen_map.insert(ch, par_g + 1);
                    }
                }
            }
        }

        let min_gen = gen_map.values().copied().min().unwrap_or(0);
        let max_gen = gen_map.values().copied().max().unwrap_or(0);
        let generation_depth = ((max_gen - min_gen) + 1).max(1) as usize;

        // Sortierung innerhalb des Zweigs: nach Generation, dann Geburtsjahr, dann ID
        comp_persons.sort_by(|a, b| {
            let ga = *gen_map.get(a.id.as_str()).unwrap_or(&0);
            let gb = *gen_map.get(b.id.as_str()).unwrap_or(&0);
            let by_a = a.birth_date.as_deref().and_then(extract_year).unwrap_or(9999);
            let by_b = b.birth_date.as_deref().and_then(extract_year).unwrap_or(9999);
            ga.cmp(&gb).then_with(|| by_a.cmp(&by_b)).then_with(|| a.id.cmp(&b.id))
        });

        // Echte Spitzenahnen vs. angeheiratete Partner
        let mut root_ancestors_list: Vec<&Person> = Vec::new();
        let mut married_in_list: Vec<&Person> = Vec::new();
        for p in &comp_persons {
            let pid = p.id.as_str();
            let has_parents = !parents_in_comp.get(pid).map_or(true, |s| s.is_empty());
            if !has_parents {
                if married_in_set.contains(pid) {
                    married_in_list.push(p);
                } else {
                    root_ancestors_list.push(p);
                }
            }
        }
        if root_ancestors_list.is_empty() && !comp_persons.is_empty() {
            root_ancestors_list.push(comp_persons[0]);
        }

        // Kanten für den Mini-Baum exportieren (dedupliziert & deterministisch)
        let mut edges: Vec<BranchEdgeDto> = Vec::new();
        let mut seen_pc: HashSet<(&str, &str)> = HashSet::new();
        let mut seen_sp: HashSet<(&str, &str)> = HashSet::new();
        for p in &comp_persons {
            let pid = p.id.as_str();
            if let Some(kids) = children_in_comp.get(pid) {
                let mut sorted_kids: Vec<&str> = kids.iter().copied().collect();
                sorted_kids.sort();
                for ch in sorted_kids {
                    if seen_pc.insert((pid, ch)) {
                        edges.push(BranchEdgeDto {
                            from_id: pid.to_string(),
                            to_id: ch.to_string(),
                            kind: "parent_child".to_string(),
                        });
                    }
                }
            }
            if let Some(sps) = spouses_in_comp.get(pid) {
                let mut sorted_sps: Vec<&str> = sps.iter().copied().collect();
                sorted_sps.sort();
                for sp in sorted_sps {
                    let pair = if pid < sp { (pid, sp) } else { (sp, pid) };
                    if seen_sp.insert(pair) {
                        edges.push(BranchEdgeDto {
                            from_id: pair.0.to_string(),
                            to_id: pair.1.to_string(),
                            kind: "spouse".to_string(),
                        });
                    }
                }
            }
        }

        // Zeitspanne
        let mut earliest_year: Option<i32> = None;
        let mut latest_year: Option<i32> = None;
        for p in &comp_persons {
            if let Some(by) = p.birth_date.as_deref().and_then(extract_year) {
                earliest_year = Some(earliest_year.map_or(by, |ey| ey.min(by)));
                latest_year = Some(latest_year.map_or(by, |ly| ly.max(by)));
            }
            if let Some(dy) = p.death_date.as_deref().and_then(extract_year) {
                earliest_year = Some(earliest_year.map_or(dy, |ey| ey.min(dy)));
                latest_year = Some(latest_year.map_or(dy, |ly| ly.max(dy)));
            }
        }

        // Häufigste Orte & Nachnamen
        let mut place_counts: HashMap<String, usize> = HashMap::new();
        let mut surname_counts: HashMap<String, usize> = HashMap::new();
        for p in &comp_persons {
            if let Some(ref bp) = p.birth_place {
                let trimmed = bp.trim().to_string();
                if !trimmed.is_empty() {
                    *place_counts.entry(trimmed).or_default() += 1;
                }
            }
            if let Some(ref dp) = p.death_place {
                let trimmed = dp.trim().to_string();
                if !trimmed.is_empty() {
                    *place_counts.entry(trimmed).or_default() += 1;
                }
            }
            if let Some(ref sn) = p.surname {
                let trimmed = sn.trim().to_string();
                if !trimmed.is_empty() && trimmed != "?" {
                    *surname_counts.entry(trimmed).or_default() += 1;
                }
            }
        }

        let mut sorted_places: Vec<(String, usize)> = place_counts.into_iter().collect();
        sorted_places.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let top_places: Vec<String> = sorted_places.into_iter().take(4).map(|(p, _)| p).collect();

        let mut sorted_surnames: Vec<(String, usize)> = surname_counts.into_iter().collect();
        sorted_surnames.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let top_surnames: Vec<String> = sorted_surnames.into_iter().take(3).map(|(s, _)| s).collect();

        // Strukturierte, i18n-freundliche Benennung (+ Fallback `name`)
        let (name_kind, name_value, branch_name) = if comp_persons.len() == 1 {
            let p = comp_persons[0];
            let disp = person_display_name(p);
            (
                "singleton".to_string(),
                disp.clone(),
                format!("Einzelperson: {}", disp),
            )
        } else if let Some(first_sn) = top_surnames.first() {
            (
                "surname".to_string(),
                first_sn.clone(),
                format!("Zweig {}", first_sn),
            )
        } else if let Some(root_sn) = root_ancestors_list
            .first()
            .and_then(|r| r.surname.as_deref())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            (
                "surname".to_string(),
                root_sn.to_string(),
                format!("Zweig {}", root_sn),
            )
        } else {
            (
                "unnamed".to_string(),
                comp_persons.len().to_string(),
                format!("Isolierter Zweig ({} Personen)", comp_persons.len()),
            )
        };

        // Weitere konfigurierte Stammahnen in dieser Komponente erkennen
        let mut configured_root_ids: Vec<String> = comp_persons
            .iter()
            .filter(|p| configured_roots.contains(&p.id))
            .map(|p| p.id.clone())
            .collect();
        configured_root_ids.sort();
        let is_configured_tree = !configured_root_ids.is_empty();

        // Persistierten Status & Notiz für diese Komponente laden (robust über alle Mitglieder)
        let mut matched_state: Option<&PersistedBranchState> = None;
        for p in &comp_persons {
            if let Some(st) = persisted_states.get(&p.id) {
                if matched_state.map_or(true, |cur| st.updated_at > cur.updated_at) {
                    matched_state = Some(st);
                }
            }
        }
        let (status, notes) = matched_state
            .map(|st| (st.status.clone(), st.notes.clone()))
            .unwrap_or_else(|| ("open".to_string(), None));

        let to_summary = |p: &Person| {
            let g = (*gen_map.get(p.id.as_str()).unwrap_or(&min_gen) - min_gen).max(0) as usize;
            let mi = married_in_set.contains(p.id.as_str());
            make_person_summary(p, g, mi)
        };

        let root_summaries: Vec<BranchPersonSummary> =
            root_ancestors_list.iter().map(|&p| to_summary(p)).collect();
        let married_in_summaries: Vec<BranchPersonSummary> =
            married_in_list.iter().map(|&p| to_summary(p)).collect();
        let person_summaries: Vec<BranchPersonSummary> =
            comp_persons.iter().map(|&p| to_summary(p)).collect();

        raw_branches.push(IsolatedBranchDto {
            id: 0,
            anchor_person_id,
            name: branch_name,
            name_kind,
            name_value,
            person_count: comp_persons.len(),
            generation_depth,
            root_ancestors: root_summaries,
            married_in_spouses: married_in_summaries,
            persons: person_summaries,
            edges,
            earliest_year,
            latest_year,
            top_places,
            top_surnames,
            suggested_connections: Vec::new(),
            best_confidence_score: 0,
            is_configured_tree,
            configured_root_ids,
            status,
            notes,
        });
    }

    // Sortierung: konfigurierte Bäume sauber nach Größe mitführen, primär größte Inseln zuerst
    raw_branches.sort_by(|a, b| {
        a.is_configured_tree
            .cmp(&b.is_configured_tree)
            .then_with(|| b.person_count.cmp(&a.person_count))
            .then_with(|| b.generation_depth.cmp(&a.generation_depth))
            .then_with(|| a.name.cmp(&b.name))
    });

    // Sequenzielle 1-basierte IDs vergeben & Person -> Branch-Index aufbauen
    let mut person_to_branch_id: HashMap<String, usize> = HashMap::new();
    for (idx, branch) in raw_branches.iter_mut().enumerate() {
        branch.id = idx + 1;
        for p in &branch.persons {
            person_to_branch_id.insert(p.id.clone(), branch.id);
        }
    }

    // 5. Pass 2: Profile einmalig vorab normalisieren + Phonetik-Indizes für Hauptstamm & Inseln aufbauen
    let match_profiles: HashMap<&str, PersonMatchProfile> = all_persons
        .iter()
        .map(|p| (p.id.as_str(), PersonMatchProfile::from_person(p)))
        .collect();

    let mut main_by_phonetic: HashMap<String, Vec<&Person>> = HashMap::new();
    for &pid in &main_comp_persons {
        if let (Some(p), Some(prof)) = (person_map.get(pid), match_profiles.get(pid)) {
            let mut inserted_keys = HashSet::new();
            for (_orig, _base, phon, _is_alt) in &prof.surnames {
                if !phon.is_empty() && inserted_keys.insert(phon.clone()) {
                    main_by_phonetic.entry(phon.clone()).or_default().push(p);
                }
            }
        }
    }

    let mut iso_by_phonetic: HashMap<String, Vec<(&Person, usize)>> = HashMap::new();
    for branch in &raw_branches {
        for ps in &branch.persons {
            if let (Some(&p), Some(prof)) = (
                person_map.get(ps.id.as_str()),
                match_profiles.get(ps.id.as_str()),
            ) {
                let mut inserted_keys = HashSet::new();
                for (_orig, _base, phon, _is_alt) in &prof.surnames {
                    if !phon.is_empty() && inserted_keys.insert(phon.clone()) {
                        iso_by_phonetic.entry(phon.clone()).or_default().push((p, branch.id));
                    }
                }
            }
        }
    }

    // Assoziations-Lookup pro Person
    let mut assoc_by_person: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
    for link in &associations {
        if person_map.contains_key(link.owner_id.as_str())
            && person_map.contains_key(link.target_person_id.as_str())
        {
            assoc_by_person
                .entry(link.owner_id.as_str())
                .or_default()
                .push((link.target_person_id.as_str(), link.role.as_str()));
            assoc_by_person
                .entry(link.target_person_id.as_str())
                .or_default()
                .push((link.owner_id.as_str(), link.role.as_str()));
        }
    }

    // Anknüpfungsvorschläge pro Zweig berechnen
    for branch in &mut raw_branches {
        let mut main_suggestions: Vec<SuggestedConnection> = Vec::new();
        let mut island_suggestions: Vec<SuggestedConnection> = Vec::new();
        let mut seen_pairs: HashSet<(String, String)> = HashSet::new();

        let root_id_set: HashSet<&str> = branch.root_ancestors.iter().map(|r| r.id.as_str()).collect();

        for ps in &branch.persons {
            let Some(&iso_p) = person_map.get(ps.id.as_str()) else {
                continue;
            };
            let iso_missing_parents = root_id_set.contains(iso_p.id.as_str())
                || (iso_p.father_id.is_none() && iso_p.mother_id.is_none() && iso_p.parent_ids.is_empty());

            // A) Explizite GEDCOM-Assoziationen (z. B. Taufpaten / Trauzeugen)
            if let Some(links) = assoc_by_person.get(iso_p.id.as_str()) {
                for &(other_id, role) in links {
                    if person_to_branch_id.get(other_id).copied() == Some(branch.id) {
                        continue;
                    }
                    let pair_key = (iso_p.id.clone(), other_id.to_string());
                    if !seen_pairs.insert(pair_key) {
                        continue;
                    }
                    if let Some(&other_p) = person_map.get(other_id) {
                        let is_main = main_comp_persons.contains(other_id);
                        let target_branch_id = if is_main {
                            None
                        } else {
                            person_to_branch_id.get(other_id).copied()
                        };
                        let role_clean = role.trim();
                        let role_opt = if role_clean.is_empty() {
                            None
                        } else {
                            Some(role_clean.to_string())
                        };
                        let sugg = SuggestedConnection {
                            isolated_person_id: iso_p.id.clone(),
                            isolated_person_name: person_display_name(iso_p),
                            main_person_id: other_p.id.clone(),
                            main_person_name: person_display_name(other_p),
                            match_reason: match &role_opt {
                                Some(r) => format!("Assoziation ({})", r),
                                None => "GEDCOM-Assoziation".to_string(),
                            },
                            confidence_score: if role_opt.is_some() { 92 } else { 86 },
                            suggestion_kind: "association".to_string(),
                            target_scope: if is_main {
                                "main_tree".to_string()
                            } else {
                                "isolated_branch".to_string()
                            },
                            target_branch_id,
                            suggested_relation: "associated".to_string(),
                            reason_items: vec![MatchReasonItem {
                                code: "association_link".to_string(),
                                text_param: role_opt,
                                diff_years: None,
                            }],
                        };
                        if is_main {
                            main_suggestions.push(sugg);
                        } else {
                            island_suggestions.push(sugg);
                        }
                    }
                }
            }

            // B) Hauptstamm- und Insel-zu-Insel-Kandidaten über Phonetik-Index
            let Some(iso_prof) = match_profiles.get(iso_p.id.as_str()) else {
                continue;
            };
            let mut checked_phons: HashSet<&str> = HashSet::new();
            for (_orig, _base, phon, _is_alt) in &iso_prof.surnames {
                if phon.is_empty() || !checked_phons.insert(phon.as_str()) {
                    continue;
                }

                // Gegen Hauptstamm
                if let Some(candidates) = main_by_phonetic.get(phon.as_str()) {
                    for &main_p in candidates {
                        let pair_key = (iso_p.id.clone(), main_p.id.clone());
                        if seen_pairs.contains(&pair_key) {
                            continue;
                        }
                        let Some(main_prof) = match_profiles.get(main_p.id.as_str()) else {
                            continue;
                        };
                        let target_missing_parents = main_p.father_id.is_none()
                            && main_p.mother_id.is_none()
                            && main_p.parent_ids.is_empty();
                        if let Some(sugg) = evaluate_pair_suggestion(
                            iso_p,
                            iso_prof,
                            main_p,
                            main_prof,
                            "main_tree",
                            None,
                            iso_missing_parents,
                            target_missing_parents,
                        ) {
                            seen_pairs.insert(pair_key);
                            main_suggestions.push(sugg);
                        }
                    }
                }

                // Gegen andere isolierte Inseln
                if let Some(iso_candidates) = iso_by_phonetic.get(phon.as_str()) {
                    for &(other_p, other_branch_id) in iso_candidates {
                        if other_branch_id == branch.id {
                            continue;
                        }
                        let pair_key = (iso_p.id.clone(), other_p.id.clone());
                        if seen_pairs.contains(&pair_key) {
                            continue;
                        }
                        let Some(other_prof) = match_profiles.get(other_p.id.as_str()) else {
                            continue;
                        };
                        let target_missing_parents = other_p.father_id.is_none()
                            && other_p.mother_id.is_none()
                            && other_p.parent_ids.is_empty();
                        if let Some(sugg) = evaluate_pair_suggestion(
                            iso_p,
                            iso_prof,
                            other_p,
                            other_prof,
                            "isolated_branch",
                            Some(other_branch_id),
                            iso_missing_parents,
                            target_missing_parents,
                        ) {
                            seen_pairs.insert(pair_key);
                            island_suggestions.push(sugg);
                        }
                    }
                }
            }
        }

        let kind_rank = |k: &str| match k {
            "association" => 0,
            "duplicate" => 1,
            "relationship" => 2,
            _ => 3,
        };
        let sort_sugg = |list: &mut Vec<SuggestedConnection>| {
            list.sort_by(|a, b| {
                b.confidence_score
                    .cmp(&a.confidence_score)
                    .then_with(|| kind_rank(&a.suggestion_kind).cmp(&kind_rank(&b.suggestion_kind)))
                    .then_with(|| a.main_person_id.cmp(&b.main_person_id))
                    .then_with(|| a.isolated_person_id.cmp(&b.isolated_person_id))
            });
        };

        sort_sugg(&mut main_suggestions);
        main_suggestions.truncate(4);
        sort_sugg(&mut island_suggestions);
        island_suggestions.truncate(2);

        let mut combined = main_suggestions;
        combined.extend(island_suggestions);
        branch.best_confidence_score = combined
            .iter()
            .map(|c| c.confidence_score)
            .max()
            .unwrap_or(0);
        branch.suggested_connections = combined;
    }

    let configured_other_trees_count = raw_branches.iter().filter(|b| b.is_configured_tree).count();
    let isolated_branches_count = raw_branches
        .iter()
        .filter(|b| !b.is_configured_tree && b.person_count > 1)
        .count();
    let isolated_individuals_count = raw_branches
        .iter()
        .filter(|b| !b.is_configured_tree && b.person_count == 1)
        .count();
    let isolated_persons_total: usize = raw_branches
        .iter()
        .filter(|b| !b.is_configured_tree)
        .map(|b| b.person_count)
        .sum();
    let branches_with_suggestions_count = raw_branches
        .iter()
        .filter(|b| !b.is_configured_tree && !b.suggested_connections.is_empty())
        .count();
    let ignored_or_separate_count = raw_branches
        .iter()
        .filter(|b| !b.is_configured_tree && (b.status == "ignored" || b.status == "separate"))
        .count();

    Ok(IsolatedBranchesResultDto {
        total_persons: all_persons.len(),
        total_components,
        main_tree_person_count,
        main_tree_earliest_year,
        main_tree_latest_year,
        global_earliest_year,
        global_latest_year,
        isolated_branches_count,
        isolated_individuals_count,
        isolated_persons_total,
        branches_with_suggestions_count,
        configured_other_trees_count,
        ignored_or_separate_count,
        branches: raw_branches,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_in_memory_database;

    #[test]
    fn test_extract_year_and_fractional() {
        assert_eq!(extract_year("1895"), Some(1895));
        assert_eq!(extract_year("12.04.1895"), Some(1895));
        assert_eq!(extract_year("1895-04-12"), Some(1895));
        assert_eq!(extract_year("ABT 1895"), Some(1895));
        assert_eq!(extract_year("UNKNOWN"), None);

        let f = parse_date_fractional_year("1895-07-01");
        assert!(f.is_some());
        let val = f.unwrap();
        assert!(val > 1895.4 && val < 1895.6);
    }

    #[test]
    fn test_external_links_generation() {
        let links = generate_archive_links(
            Some("Johann"),
            Some("Müller"),
            Some(1850),
            Some("Münster"),
        );
        assert!(links.familysearch_url.is_some());
        let fs = links.familysearch_url.unwrap();
        assert!(fs.contains("Johann"));
        assert!(fs.contains("M%C3%BCller") || fs.contains("Müller") || fs.contains("M"));

        assert!(links.matricula_url.is_some());
        assert!(links.archion_url.is_some());
        assert!(links.meyers_url.is_some());
    }

    #[test]
    fn test_priority_score_calculation() {
        let (score1, label1) = calculate_priority_score("MISSING_PARENTS", true, true, 0);
        assert!(score1 >= 85);
        assert_eq!(label1, "urgent");

        let (score2, label2) = calculate_priority_score("MISSING_PLACE", false, false, 0);
        assert_eq!(score2, 40);
        assert_eq!(label2, "low");
    }

    #[test]
    fn test_analyze_gaps_in_memory() {
        let conn = init_in_memory_database().unwrap();
        let persons = vec![
            Person {
                id: "I1".to_string(),
                given_name: Some("Anton".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1820-05-10".to_string()),
                birth_place: Some("Münster".to_string()),
                death_date: None,
                death_place: None,
                father_id: None,
                mother_id: None,
                children_ids: vec!["I2".to_string(), "I3".to_string()],
                spouses: vec![],
                parent_ids: vec![],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
            Person {
                id: "I2".to_string(),
                given_name: Some("Bernhard".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1850-01-01".to_string()),
                birth_place: None, // Missing place
                death_date: Some("1920-01-01".to_string()),
                death_place: Some("Münster".to_string()),
                father_id: Some("I1".to_string()),
                mother_id: None, // Missing mother
                children_ids: vec![],
                spouses: vec![],
                parent_ids: vec!["I1".to_string()],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
            Person {
                id: "I3".to_string(),
                given_name: Some("Clara".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("F".to_string()),
                birth_date: Some("1856-06-01".to_string()), // Gap to I2 = 6.5 years (> 3.5)
                birth_place: Some("Münster".to_string()),
                death_date: Some("1930-01-01".to_string()),
                death_place: Some("Münster".to_string()),
                father_id: Some("I1".to_string()),
                mother_id: None,
                children_ids: vec![],
                spouses: vec![],
                parent_ids: vec!["I1".to_string()],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
        ];

        let scope = ResearchScope {
            scope_type: "all".to_string(),
            proband_id: None,
            person_id: None,
            person_ids: None,
        };
        let settings = ResearchSettings {
            max_age_years: Some(110),
            child_gap_years: Some(3.5),
        };

        let tasks = analyze_gaps(&conn, &persons, &scope, &settings).unwrap();
        assert!(!tasks.is_empty());

        let has_missing_parents = tasks.iter().any(|t| t.gap_type == "MISSING_PARENTS" && t.person_id == "I1");
        assert!(has_missing_parents);

        let has_missing_death = tasks.iter().any(|t| t.gap_type == "MISSING_DEATH" && t.person_id == "I1");
        assert!(has_missing_death);

        let has_missing_place = tasks.iter().any(|t| t.gap_type == "MISSING_PLACE" && t.person_id == "I2");
        assert!(has_missing_place);

        let has_child_gap = tasks.iter().any(|t| t.gap_type == "CHILD_GAP" && t.person_id == "I1");
        assert!(has_child_gap);

        let stats = calculate_statistics(&tasks);
        assert_eq!(stats.total_gaps, tasks.len());
        assert!(stats.open_count > 0);
    }

    #[test]
    fn test_scope_person_ancestors_and_descendants() {
        let conn = init_in_memory_database().unwrap();
        let persons = vec![
            Person {
                id: "I1".to_string(),
                given_name: Some("Anton".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1820-05-10".to_string()),
                birth_place: Some("Münster".to_string()),
                death_date: Some("1890-01-01".to_string()),
                death_place: Some("Münster".to_string()),
                father_id: None,
                mother_id: None,
                children_ids: vec!["I2".to_string()],
                spouses: vec![],
                parent_ids: vec![],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
            Person {
                id: "I2".to_string(),
                given_name: Some("Bernhard".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1850-01-01".to_string()),
                birth_place: None,
                death_date: Some("1920-01-01".to_string()),
                death_place: Some("Münster".to_string()),
                father_id: Some("I1".to_string()),
                mother_id: None,
                children_ids: vec!["I3".to_string()],
                spouses: vec![],
                parent_ids: vec!["I1".to_string()],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
            Person {
                id: "I3".to_string(),
                given_name: Some("Clara".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("F".to_string()),
                birth_date: Some("1880-01-01".to_string()),
                birth_place: Some("Münster".to_string()),
                death_date: None,
                death_place: None,
                father_id: Some("I2".to_string()),
                mother_id: None,
                children_ids: vec![],
                spouses: vec![],
                parent_ids: vec!["I2".to_string()],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
        ];

        let settings = ResearchSettings::default();

        let scope_anc = ResearchScope {
            scope_type: "person_ancestors".to_string(),
            proband_id: None,
            person_id: Some("I3".to_string()),
            person_ids: None,
        };
        let tasks_anc = analyze_gaps(&conn, &persons, &scope_anc, &settings).unwrap();
        assert!(tasks_anc.iter().any(|t| t.person_id == "I1"));
        assert!(tasks_anc.iter().any(|t| t.person_id == "I2"));

        let scope_desc = ResearchScope {
            scope_type: "person_descendants".to_string(),
            proband_id: None,
            person_id: Some("I1".to_string()),
            person_ids: None,
        };
        let tasks_desc = analyze_gaps(&conn, &persons, &scope_desc, &settings).unwrap();
        assert!(tasks_desc.iter().any(|t| t.person_id == "I2"));
        assert!(tasks_desc.iter().any(|t| t.person_id == "I3"));

        let scope_ids = ResearchScope {
            scope_type: "person_ids".to_string(),
            proband_id: None,
            person_id: None,
            person_ids: Some(vec!["I2".to_string(), "I3".to_string()]),
        };
        let tasks_ids = analyze_gaps(&conn, &persons, &scope_ids, &settings).unwrap();
        assert!(!tasks_ids.iter().any(|t| t.person_id == "I1"));
        assert!(tasks_ids.iter().any(|t| t.person_id == "I2"));
        assert!(tasks_ids.iter().any(|t| t.person_id == "I3"));
    }

    #[test]
    fn test_find_isolated_branches() {
        let persons = vec![
            // Main tree: I1 -> I2 -> I3
            Person {
                id: "I1".to_string(),
                given_name: Some("Anton".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1820-05-10".to_string()),
                birth_place: Some("Münster".to_string()),
                death_date: Some("1890-01-01".to_string()),
                death_place: Some("Münster".to_string()),
                father_id: None,
                mother_id: None,
                children_ids: vec!["I2".to_string()],
                spouses: vec![],
                parent_ids: vec![],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
            Person {
                id: "I2".to_string(),
                given_name: Some("Bernhard".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1850-01-01".to_string()),
                birth_place: Some("Münster".to_string()),
                death_date: Some("1920-01-01".to_string()),
                death_place: Some("Münster".to_string()),
                father_id: Some("I1".to_string()),
                mother_id: None,
                children_ids: vec!["I3".to_string()],
                spouses: vec![],
                parent_ids: vec!["I1".to_string()],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
            Person {
                id: "I3".to_string(),
                given_name: Some("Clara".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("F".to_string()),
                birth_date: Some("1880-01-01".to_string()),
                birth_place: Some("Münster".to_string()),
                death_date: None,
                death_place: None,
                father_id: Some("I2".to_string()),
                mother_id: None,
                children_ids: vec![],
                spouses: vec![],
                parent_ids: vec!["I2".to_string()],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
            // Isolated branch: B1 -> B2 (2 persons, 2 generations)
            Person {
                id: "B1".to_string(),
                given_name: Some("Wilhelm".to_string()),
                surname: Some("Becker".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1830-01-01".to_string()),
                birth_place: Some("Köln".to_string()),
                death_date: Some("1900-01-01".to_string()),
                death_place: Some("Köln".to_string()),
                father_id: None,
                mother_id: None,
                children_ids: vec!["B2".to_string()],
                spouses: vec![],
                parent_ids: vec![],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
            Person {
                id: "B2".to_string(),
                given_name: Some("Heinrich".to_string()),
                surname: Some("Becker".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1860-01-01".to_string()),
                birth_place: Some("Köln".to_string()),
                death_date: None,
                death_place: None,
                father_id: Some("B1".to_string()),
                mother_id: None,
                children_ids: vec![],
                spouses: vec![],
                parent_ids: vec!["B1".to_string()],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
            // Isolated single person: S1 (Surname Weber, Place Münster -> connection hint!)
            Person {
                id: "S1".to_string(),
                given_name: Some("Franz".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1825-03-01".to_string()),
                birth_place: Some("Münster".to_string()),
                death_date: None,
                death_place: None,
                father_id: None,
                mother_id: None,
                children_ids: vec![],
                spouses: vec![],
                parent_ids: vec![],
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                ..Default::default()
            },
        ];

        let conn = init_in_memory_database().unwrap();
        let result = find_isolated_branches(&conn, &persons, Some("I1")).unwrap();
        assert_eq!(result.total_persons, 6);
        assert_eq!(result.total_components, 3);
        assert_eq!(result.main_tree_person_count, 3);
        assert_eq!(result.isolated_branches_count, 1);
        assert_eq!(result.isolated_individuals_count, 1);
        assert_eq!(result.isolated_persons_total, 3);
        assert_eq!(result.branches.len(), 2);

        // First branch should be Becker branch (2 persons)
        let b1 = &result.branches[0];
        assert_eq!(b1.person_count, 2);
        assert_eq!(b1.generation_depth, 2);
        assert_eq!(b1.name, "Zweig Becker");
        assert_eq!(b1.name_kind, "surname");
        assert_eq!(b1.name_value, "Becker");
        assert_eq!(b1.root_ancestors.len(), 1);
        assert_eq!(b1.root_ancestors[0].id, "B1");
        assert_eq!(b1.edges.len(), 1);
        assert_eq!(b1.edges[0].kind, "parent_child");

        // Second branch should be single person S1
        let s1 = &result.branches[1];
        assert_eq!(s1.person_count, 1);
        assert_eq!(s1.generation_depth, 1);
        assert!(s1.name.contains("Franz Weber"));
        assert!(!s1.suggested_connections.is_empty());
        assert_eq!(s1.suggested_connections[0].isolated_person_id, "S1");
        assert_eq!(s1.suggested_connections[0].suggestion_kind, "relationship");
        assert!(s1.suggested_connections[0].confidence_score >= 65);
    }

    #[test]
    fn test_married_in_spouses_and_true_roots() {
        use crate::SpouseConnection;
        let conn = init_in_memory_database().unwrap();
        let persons = vec![
            // Main tree (2 persons)
            Person {
                id: "M1".to_string(),
                given_name: Some("Hans".to_string()),
                surname: Some("Main".to_string()),
                children_ids: vec!["M2".to_string()],
                ..Default::default()
            },
            Person {
                id: "M2".to_string(),
                given_name: Some("Karl".to_string()),
                surname: Some("Main".to_string()),
                father_id: Some("M1".to_string()),
                parent_ids: vec!["M1".to_string()],
                ..Default::default()
            },
            // Isolated branch: R1 (Gen 0) -> C1 (Gen 1) married to SP1 (no parents -> married_in, Gen 1) -> G1 (Gen 2)
            Person {
                id: "R1".to_string(),
                given_name: Some("Wilhelm".to_string()),
                surname: Some("Schmidt".to_string()),
                birth_date: Some("1800".to_string()),
                children_ids: vec!["C1".to_string()],
                ..Default::default()
            },
            Person {
                id: "C1".to_string(),
                given_name: Some("Heinrich".to_string()),
                surname: Some("Schmidt".to_string()),
                birth_date: Some("1830".to_string()),
                father_id: Some("R1".to_string()),
                parent_ids: vec!["R1".to_string()],
                children_ids: vec!["G1".to_string()],
                spouses: vec![SpouseConnection {
                    id: "SP1".to_string(),
                    ..Default::default()
                }],
                ..Default::default()
            },
            Person {
                id: "SP1".to_string(),
                given_name: Some("Anna".to_string()),
                surname: Some("Krüger".to_string()),
                sex: Some("F".to_string()),
                birth_date: Some("1833".to_string()),
                children_ids: vec!["G1".to_string()],
                spouses: vec![SpouseConnection {
                    id: "C1".to_string(),
                    ..Default::default()
                }],
                ..Default::default()
            },
            Person {
                id: "G1".to_string(),
                given_name: Some("Paul".to_string()),
                surname: Some("Schmidt".to_string()),
                birth_date: Some("1860".to_string()),
                father_id: Some("C1".to_string()),
                mother_id: Some("SP1".to_string()),
                parent_ids: vec!["C1".to_string(), "SP1".to_string()],
                ..Default::default()
            },
        ];

        let res = find_isolated_branches(&conn, &persons, Some("M1")).unwrap();
        assert_eq!(res.branches.len(), 1);
        let b = &res.branches[0];
        assert_eq!(b.generation_depth, 3);
        // Only R1 is true apex ancestor; SP1 is married-in at gen 1!
        assert_eq!(b.root_ancestors.len(), 1);
        assert_eq!(b.root_ancestors[0].id, "R1");
        assert_eq!(b.married_in_spouses.len(), 1);
        assert_eq!(b.married_in_spouses[0].id, "SP1");
        assert_eq!(b.married_in_spouses[0].generation_in_branch, 1);
        assert!(b.married_in_spouses[0].is_married_in);
    }

    #[test]
    fn test_duplicate_vs_relationship_phonetic_and_island_to_island() {
        let conn = init_in_memory_database().unwrap();
        let persons = vec![
            // Main tree: Johann Meyer (*1840, Münster) + Maria Meyer (*1842, Münster)
            Person {
                id: "M1".to_string(),
                given_name: Some("Johann Friedrich".to_string()),
                surname: Some("Meyer".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1840-02-10".to_string()),
                birth_place: Some("Münster".to_string()),
                children_ids: vec!["M2".to_string()],
                ..Default::default()
            },
            Person {
                id: "M2".to_string(),
                given_name: Some("Maria".to_string()),
                surname: Some("Meyer".to_string()),
                sex: Some("F".to_string()),
                birth_date: Some("1870-05-01".to_string()),
                birth_place: Some("Münster".to_string()),
                father_id: Some("M1".to_string()),
                parent_ids: vec!["M1".to_string()],
                ..Default::default()
            },
            // Isolated duplicate candidate (phonetic spelling Meier, matching given token Johann, same sex, *1841)
            Person {
                id: "D1".to_string(),
                given_name: Some("Johann".to_string()),
                surname: Some("Meier".to_string()),
                sex: Some("M".to_string()),
                birth_date: Some("1841-01-01".to_string()),
                birth_place: Some("Münster, Westfalen".to_string()),
                ..Default::default()
            },
            // Isolated child-generation candidate (sex F, different given name, 28y younger than M1 -> relationship main_is_parent, NOT duplicate!)
            Person {
                id: "R1".to_string(),
                given_name: Some("Clara".to_string()),
                surname: Some("Maier".to_string()),
                sex: Some("F".to_string()),
                birth_date: Some("1868-06-01".to_string()),
                birth_place: Some("Münster".to_string()),
                ..Default::default()
            },
        ];

        let res = find_isolated_branches(&conn, &persons, Some("M1")).unwrap();
        let dup_branch = res.branches.iter().find(|b| b.anchor_person_id == "D1").unwrap();
        let top_dup = dup_branch
            .suggested_connections
            .iter()
            .find(|c| c.main_person_id == "M1")
            .unwrap();
        assert_eq!(top_dup.suggestion_kind, "duplicate");
        assert_eq!(top_dup.suggested_relation, "same_person");
        assert!(top_dup.confidence_score >= 70);

        let rel_branch = res.branches.iter().find(|b| b.anchor_person_id == "R1").unwrap();
        let rel_to_m1 = rel_branch
            .suggested_connections
            .iter()
            .find(|c| c.main_person_id == "M1")
            .unwrap();
        assert_eq!(rel_to_m1.suggestion_kind, "relationship");
        assert_eq!(rel_to_m1.suggested_relation, "main_is_parent");

        // Also check island-to-island suggestion exists between R1 and D1
        assert!(rel_branch
            .suggested_connections
            .iter()
            .any(|c| c.target_scope == "isolated_branch" && c.main_person_id == "D1"));
    }

    #[test]
    fn test_configured_root_association_and_branch_state_persistence() {
        let conn = init_in_memory_database().unwrap();
        // Insert individuals so foreign keys work
        for id in ["M1", "M2", "O1", "O2", "X1"] {
            conn.execute(
                "INSERT INTO individuals (id, xref_id, given_name, surname, json_data) VALUES (?1, ?1, ?1, 'Test', '{}')",
                [id],
            )
            .unwrap();
        }
        // Mark O1 as a configured root_ancestor (second tree!)
        conn.execute(
            "INSERT INTO root_ancestors (person_id, starting_code) VALUES ('O1', '2')",
            [],
        )
        .unwrap();
        // Add an explicit GEDCOM association (godparent) between X1 and M1
        conn.execute(
            "INSERT INTO associations (id, owner_id, owner_type, target_person_id, role) VALUES ('A1', 'X1', 'INDI', 'M1', 'GODP')",
            [],
        )
        .unwrap();

        // Persist status for X1
        upsert_isolated_branch_state(&conn, "X1", &["X1".to_string()], "separate", Some("Bewusst getrennter Forschungscluster"))
            .unwrap();

        let persons = vec![
            Person { id: "M1".to_string(), given_name: Some("A".to_string()), surname: Some("Alpha".to_string()), children_ids: vec!["M2".to_string()], ..Default::default() },
            Person { id: "M2".to_string(), given_name: Some("B".to_string()), surname: Some("Alpha".to_string()), father_id: Some("M1".to_string()), parent_ids: vec!["M1".to_string()], ..Default::default() },
            Person { id: "O1".to_string(), given_name: Some("C".to_string()), surname: Some("Beta".to_string()), children_ids: vec!["O2".to_string()], ..Default::default() },
            Person { id: "O2".to_string(), given_name: Some("D".to_string()), surname: Some("Beta".to_string()), father_id: Some("O1".to_string()), parent_ids: vec!["O1".to_string()], ..Default::default() },
            Person { id: "X1".to_string(), given_name: Some("E".to_string()), surname: Some("Gamma".to_string()), ..Default::default() },
        ];

        let res = find_isolated_branches(&conn, &persons, Some("M1")).unwrap();
        assert_eq!(res.configured_other_trees_count, 1);
        assert_eq!(res.isolated_branches_count, 0);
        assert_eq!(res.isolated_individuals_count, 1);
        assert_eq!(res.ignored_or_separate_count, 1);

        let other_tree = res.branches.iter().find(|b| b.anchor_person_id == "O1").unwrap();
        assert!(other_tree.is_configured_tree);
        assert_eq!(other_tree.configured_root_ids, vec!["O1".to_string()]);

        let x1_branch = res.branches.iter().find(|b| b.anchor_person_id == "X1").unwrap();
        assert_eq!(x1_branch.status, "separate");
        assert_eq!(x1_branch.notes.as_deref(), Some("Bewusst getrennter Forschungscluster"));
        assert!(!x1_branch.suggested_connections.is_empty());
        assert_eq!(x1_branch.suggested_connections[0].suggestion_kind, "association");
        assert_eq!(x1_branch.suggested_connections[0].main_person_id, "M1");
    }
}
