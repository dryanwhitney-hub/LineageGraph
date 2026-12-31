pub mod db;
pub mod gedcom_core;
pub mod gedcom_date;
pub mod parser;
pub mod gedcom_export;
pub mod gedcom_import_merge;
pub mod csv_export;
pub mod research;
pub mod design_repo;
pub mod design_solver;
pub mod design_router;
pub mod design_ai_bridge;
pub mod design_ai_local;
pub mod mcp_data_layer;
pub mod mcp_config;
pub mod mcp_server;
pub mod mcp_analytics;
pub mod mcp_staging;
pub mod mcp_chronicle;
pub mod mcp_docs;
pub mod diagnostics;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;
use chrono::{Datelike, Timelike};

pub fn current_gedcom_chan() -> serde_json::Value {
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
    let date_str = format!("{:02} {} {:04}", now.day(), month_str, now.year());
    let time_str = format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second());
    serde_json::json!({
        "DATE": date_str,
        "TIME": time_str
    })
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProbandData {
    pub henry_code: String,
    pub generation: i32,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct SpouseConnection {
    pub id: String,
    pub date: Option<String>,
    pub place: Option<String>,
    #[serde(default)]
    pub marriage_type: Option<String>,
    pub divorce_date: Option<String>,
    pub is_divorced: bool,
    #[serde(default)]
    pub is_unmarried: bool,
    #[serde(default)]
    pub is_separated: bool,
    #[serde(default)]
    pub separation_date: Option<String>,
    #[serde(default)]
    pub family_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Person {
    pub id: String,
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub sex: Option<String>,
    pub birth_date: Option<String>,
    pub birth_place: Option<String>,
    pub death_date: Option<String>,
    pub death_place: Option<String>,
    pub proband_data: HashMap<String, ProbandData>,
    pub gedcom_extra: serde_json::Value,
    pub spouses: Vec<SpouseConnection>,
    pub parent_ids: Vec<String>,
    #[serde(default)]
    pub father_id: Option<String>,
    #[serde(default)]
    pub mother_id: Option<String>,
    #[serde(default)]
    pub children_ids: Vec<String>,
    #[serde(default)]
    pub restriction: Option<String>,
    #[serde(default)]
    pub alt_names_summary: Option<String>,
    #[serde(default)]
    pub alt_names: Vec<PersonNameDto>,
    #[serde(default)]
    pub events_count: usize,
    #[serde(default)]
    pub primary_pedigree: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PersonNameDto {
    pub id: String,
    pub is_primary: bool,
    pub full_value: Option<String>,
    pub name_type: Option<String>,
    pub type_phrase: Option<String>,
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub prefix: Option<String>,
    pub nickname: Option<String>,
    pub surname_prefix: Option<String>,
    pub suffix: Option<String>,
    pub lang: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StructuredEventDto {
    pub id: String,
    pub owner_id: String,
    pub owner_type: String,
    pub tag: String,
    pub event_kind: String, // "event" | "attribute" | "non_event"
    pub event_type: Option<String>,
    pub value_text: Option<String>,
    pub date_str: Option<String>,
    pub sort_date: Option<String>,
    pub date_time: Option<String>,
    pub place: Option<String>,
    pub place_lat: Option<f64>,
    pub place_lng: Option<f64>,
    pub cause: Option<String>,
    pub age: Option<String>,
    pub agency: Option<String>,
    pub restriction: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AssociationDto {
    pub id: String,
    pub event_id: Option<String>,
    pub event_tag: Option<String>,
    pub target_person_id: Option<String>,
    pub target_person_name: Option<String>,
    pub target_phrase: Option<String>,
    pub role: Option<String>,
    pub role_phrase: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExternalIdDto {
    pub id: String,
    pub kind: String,
    pub value: String,
    pub type_uri: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ParentLinkDto {
    pub family_id: String,
    pub parent_id: String,
    pub pedigree: String,
    pub pedigree_phrase: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RelativePerson {
    pub id: String,
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub henry_code: Option<String>,
    pub birth_date: Option<String>,
    pub death_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SpouseInfo {
    pub family_id: String,
    pub partner_id: Option<String>,
    pub partner_name: Option<String>,
    pub partner_henry: Option<String>,
    pub partner_birth: Option<String>,
    pub partner_death: Option<String>,
    pub marriage_date: Option<String>,
    #[serde(default)]
    pub marriage_place: Option<String>,
    #[serde(default)]
    pub marriage_type: Option<String>,
    pub divorce_date: Option<String>,
    pub is_divorced: bool,
    #[serde(default)]
    pub is_unmarried: bool,
    #[serde(default)]
    pub is_separated: bool,
    #[serde(default)]
    pub separation_date: Option<String>,
    #[serde(default)]
    pub restriction: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PersonDetailsResponse {
    pub parents: Vec<RelativePerson>,
    pub siblings: Vec<RelativePerson>,
    pub spouses: Vec<SpouseInfo>,
    pub children: Vec<RelativePerson>,
    pub notes: Vec<String>,
    pub gedcom_tags: HashMap<String, String>,
    #[serde(default)]
    pub names: Vec<PersonNameDto>,
    #[serde(default)]
    pub events: Vec<StructuredEventDto>,
    #[serde(default)]
    pub associations: Vec<AssociationDto>,
    #[serde(default)]
    pub external_ids: Vec<ExternalIdDto>,
    #[serde(default)]
    pub parent_links: Vec<ParentLinkDto>,
    #[serde(default)]
    pub restriction: Option<String>,
    #[serde(default)]
    pub note_mime: Option<String>,
    #[serde(default)]
    pub note_lang: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RootAncestorConfig {
    pub person_id: String,
    pub starting_code: String,
    pub given_name: Option<String>,
    pub surname: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub short_code: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatexTemplateEntry {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub config_data: String,
}

fn default_empty_json_array() -> String {
    "[]".to_string()
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LineageBranchDto {
    pub id: String,
    pub root_person_id: String,
    pub anchor_person_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub short_code: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UpsertLineageBranchInput {
    pub id: Option<String>,
    pub root_person_id: String,
    pub anchor_person_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub short_code: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BulkCreateLineageBranchesInput {
    pub root_person_id: String,
    pub anchor_person_ids: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatexBookConfigDto {
    pub root_person_id: String,
    pub selected_branch_ids_json: String,
    #[serde(default = "default_empty_json_array")]
    pub excluded_branch_ids_json: String,
    #[serde(default)]
    pub branches_migrated: bool,
    pub lineage_policy: String,
    pub template_id: String,
    #[serde(default)]
    pub template_config_json: Option<String>,
    pub max_generations: i64,
    pub include_ancestors_block: bool,
    pub export_locale: String,
    pub book_title: String,
    pub book_subtitle: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatexExportFilePayload {
    pub file_name: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatexBookFileCheckRequest {
    pub file_name: String,
    pub role: String, // "format" | "structure" | "data"
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatexBookFileStatusDto {
    pub file_name: String,
    pub role: String,
    pub exists: bool,
    pub action: String, // "create" | "update" | "delete"
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct LatexIntroAnchorDto {
    pub rel_path: String,
    pub anchor_person_id: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatexDirectoryInspectionDto {
    pub dir_path: String,
    pub dir_exists: bool,
    pub is_writable: bool,
    pub main_tex_exists: bool,
    pub master_tex_name: Option<String>,
    pub detected_master_files: Vec<String>,
    pub files: Vec<LatexBookFileStatusDto>,
    pub obsolete_files: Vec<String>,
    pub existing_intro_files: Vec<String>,
    pub existing_intro_anchors: Vec<LatexIntroAnchorDto>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatexDirectorySyncResultDto {
    pub written_files: Vec<String>,
    pub deleted_files: Vec<String>,
    pub skipped_protected_files: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatexStarterProjectResultDto {
    pub main_tex_path: String,
    pub created_main: bool,
    pub created_dirs: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatexIntroFileResultDto {
    pub file_path: String,
    pub rel_path: String,
    pub created: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PersonUpdate {
    pub original_id: String,
    pub person: Person,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SpouseResolution {
    pub partner_id: String,
    pub resolution: String, // "merge" | "keep_separate" | "target_only" | "source_only"
    pub marriage_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PersonMergeFieldsDto {
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub sex: Option<String>,
    pub birth_date: Option<String>,
    pub birth_place: Option<String>,
    pub death_date: Option<String>,
    pub death_place: Option<String>,
    pub parent_family_source: String, // "target" | "source" | "none"
    pub spouse_resolutions: Vec<SpouseResolution>,
    pub selected_event_ids: Vec<String>,
    pub audit_note: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PersonEventDto {
    pub id: String,
    pub owner_id: String,
    pub tag: String,
    pub date_str: Option<String>,
    pub place: Option<String>,
    pub description: Option<String>,
}

pub struct AppState {
    pub db: std::sync::Arc<Mutex<Connection>>,
    pub default_app_dir: PathBuf,
    pub app_dir: Mutex<PathBuf>,
    pub active_tree: Mutex<String>,
    pub storage_warning: Mutex<Option<String>>,
    pub instance_id: String,
    pub hostname: String,
    pub mcp_runtime: Mutex<mcp_server::McpServerRuntime>,
    pub diagnostics: std::sync::Arc<diagnostics::DiagnosticsState>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct PeerSessionDto {
    pub instance_id: String,
    pub hostname: String,
    pub active_tree: String,
    pub is_editing: bool,
    pub active_design_doc_id: Option<String>,
    pub active_design_doc_name: Option<String>,
    pub last_seen_ms: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StorageSyncStateDto {
    pub active_tree: String,
    pub trees: Vec<String>,
    pub is_network_path: bool,
    pub genealogy_fingerprint: String,
    pub design_doc_timestamps: HashMap<String, String>,
    pub active_peers: Vec<PeerSessionDto>,
}

fn detect_hostname() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unbekannter-PC".to_string())
}

fn current_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct StorageConfigFile {
    pub custom_data_dir: Option<String>,
    #[serde(default)]
    pub last_active_tree: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StorageInfoDto {
    pub current_data_dir: String,
    pub default_data_dir: String,
    pub configured_custom_dir: Option<String>,
    pub is_custom: bool,
    pub is_network_path: bool,
    pub is_fallback_active: bool,
    pub storage_warning: Option<String>,
    pub trees: Vec<String>,
    pub active_tree: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TargetDirInspectionDto {
    pub path: String,
    pub exists: bool,
    pub is_writable: bool,
    pub is_network_path: bool,
    pub existing_trees: Vec<String>,
    pub error: Option<String>,
}

fn storage_config_path(default_app_dir: &Path) -> PathBuf {
    default_app_dir.join("storage_config.json")
}

fn load_storage_config(default_app_dir: &Path) -> StorageConfigFile {
    let cfg_path = storage_config_path(default_app_dir);
    if let Ok(raw) = fs::read_to_string(&cfg_path) {
        if let Ok(parsed) = serde_json::from_str::<StorageConfigFile>(&raw) {
            return parsed;
        }
    }
    StorageConfigFile::default()
}

fn save_storage_config(default_app_dir: &Path, cfg: &StorageConfigFile) -> Result<(), String> {
    let cfg_path = storage_config_path(default_app_dir);
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Fehler beim Serialisieren der Speicherkonfiguration: {}", e))?;
    fs::write(&cfg_path, json)
        .map_err(|e| format!("Speicherkonfiguration konnte nicht geschrieben werden: {}", e))?;
    Ok(())
}

fn persist_last_active_tree(default_app_dir: &Path, tree_name: Option<&str>) {
    let mut cfg = load_storage_config(default_app_dir);
    let next = tree_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if cfg.last_active_tree != next {
        cfg.last_active_tree = next;
        let _ = save_storage_config(default_app_dir, &cfg);
    }
}

fn resolve_initial_tree_name(
    existing_trees: &[String],
    last_active_tree: Option<&str>,
) -> Option<String> {
    if let Some(last) = last_active_tree.map(str::trim).filter(|s| !s.is_empty()) {
        if existing_trees.iter().any(|t| t == last) {
            return Some(last.to_string());
        }
    }
    existing_trees.first().cloned()
}

fn normalize_path_for_compare(p: &Path) -> String {
    let mut s = p.to_string_lossy().trim().replace('\\', "/");
    if let Some(rest) = s.strip_prefix("//?/UNC/") {
        s = format!("//{}", rest);
    } else if let Some(rest) = s.strip_prefix("//?/unc/") {
        s = format!("//{}", rest);
    } else if let Some(rest) = s.strip_prefix("//?/") {
        s = rest.to_string();
    }
    while s.len() > 1 && s.ends_with('/') {
        if s.len() == 3 && s.as_bytes()[1] == b':' {
            break;
        }
        s.pop();
    }
    #[cfg(target_os = "windows")]
    {
        s.to_lowercase()
    }
    #[cfg(not(target_os = "windows"))]
    {
        s
    }
}

fn paths_are_equal(a: &Path, b: &Path) -> bool {
    normalize_path_for_compare(a) == normalize_path_for_compare(b)
}

fn write_probe_in_dir(dir: &Path) -> Result<(), String> {
    let probe = dir.join(format!(".lg_write_test_{}.tmp", uuid::Uuid::new_v4().simple()));
    fs::write(&probe, b"ok")
        .map_err(|e| format!("Keine Schreibrechte im Verzeichnis '{}': {}", dir.display(), e))?;
    let _ = fs::remove_file(&probe);
    Ok(())
}

fn verify_directory_writable(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| {
        format!(
            "Verzeichnis '{}' konnte nicht erstellt oder geöffnet werden: {}",
            dir.display(),
            e
        )
    })?;
    if !dir.is_dir() {
        return Err(format!("Pfad '{}' ist kein Verzeichnis.", dir.display()));
    }
    write_probe_in_dir(dir)
}

fn probe_writable_without_creating(dir: &Path) -> Result<(), String> {
    if dir.exists() {
        if !dir.is_dir() {
            return Err(format!("Pfad '{}' ist kein Verzeichnis.", dir.display()));
        }
        return write_probe_in_dir(dir);
    }

    for ancestor in dir.ancestors().skip(1) {
        if ancestor.exists() {
            if !ancestor.is_dir() {
                return Err(format!("Pfad '{}' ist kein Verzeichnis.", ancestor.display()));
            }
            return write_probe_in_dir(ancestor);
        }
    }

    Err(format!(
        "Zielpfad '{}' oder übergeordnetes Verzeichnis ist nicht erreichbar.",
        dir.display()
    ))
}

fn remove_file_with_retry(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    for attempt in 0..10 {
        match fs::remove_file(path) {
            Ok(_) => return Ok(()),
            Err(_) if attempt < 9 => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(e) => {
                return Err(format!(
                    "Konnte Datei '{}' nicht löschen: {}",
                    path.display(),
                    e
                ));
            }
        }
    }
    Ok(())
}

fn remove_db_sidecars(db_path: &Path) -> Result<(), String> {
    let base = db_path.to_string_lossy();
    for suffix in ["-wal", "-shm", "-journal"] {
        let sidecar = PathBuf::from(format!("{}{}", base, suffix));
        remove_file_with_retry(&sidecar)?;
    }
    Ok(())
}

/// Validates a tree name against empty strings, path separators, and traversal sequences.
fn validate_tree_name(tree_name: &str) -> Result<&str, String> {
    let trimmed = tree_name.trim();
    if trimmed.is_empty()
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.contains('\0')
    {
        return Err("Ungültiger Stammbaum-Name".into());
    }
    Ok(trimmed)
}

/// Validates a user-selected file path and restricts access to allowed file extensions.
fn validate_user_file_path<'a>(
    file_path: &'a str,
    allowed_extensions: &[&str],
) -> Result<&'a Path, String> {
    let trimmed = file_path.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("Ungültiger Dateipfad.".into());
    }
    let path = Path::new(trimmed);
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .ok_or_else(|| "Dateierweiterung fehlt.".to_string())?;

    if !allowed_extensions.iter().any(|allowed| *allowed == ext) {
        return Err(format!(
            "Nicht unterstützte Dateierweiterung '.{}'. Erlaubt: {}",
            ext,
            allowed_extensions.join(", ")
        ));
    }
    Ok(path)
}

/// Scans `app_dir` for `.db` files and returns a sorted, deduplicated list of tree names,
/// optionally excluding a specific tree name.
fn list_tree_names(app_dir: &Path, exclude: Option<&str>) -> Vec<String> {
    let mut trees = Vec::new();
    if let Ok(entries) = fs::read_dir(app_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("db") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    if exclude.map_or(true, |ex| stem != ex) {
                        trees.push(stem.to_string());
                    }
                }
            }
        }
    }
    trees.sort();
    trees.dedup();
    trees
}

#[tauri::command]
fn get_trees(state: State<AppState>) -> Result<Vec<String>, String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    Ok(list_tree_names(&app_dir, None))
}

#[tauri::command]
fn get_active_tree(state: State<AppState>) -> Result<String, String> {
    let active = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    Ok(active)
}

#[tauri::command]
fn switch_tree(state: State<AppState>, tree_name: String) -> Result<(), String> {
    let valid_name = validate_tree_name(&tree_name)?;
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let db_path = app_dir.join(format!("{}.db", valid_name));
    let new_conn = db::init_database(&db_path).map_err(|e| e.to_string())?;
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    *conn = new_conn;
    let mut active = state.active_tree.lock().map_err(|e| e.to_string())?;
    *active = valid_name.to_string();
    persist_last_active_tree(&state.default_app_dir, Some(valid_name));
    Ok(())
}

/// Deletes a tree database (including WAL/SHM sidecar files) safely after releasing file locks.
pub fn delete_tree_internal(
    app_dir: &Path,
    conn: &mut Connection,
    active: &mut String,
    tree_name: &str,
) -> Result<Vec<String>, String> {
    let valid_name = validate_tree_name(tree_name)?;

    // Vorhandene Bäume ermitteln (ohne den zu löschenden)
    let remaining_trees = list_tree_names(app_dir, Some(valid_name));

    // Immer zuerst WAL-Checkpoint durchführen und auf initialisierte In-Memory-DB wechseln,
    // damit alle File-Locks auf Windows garantiert sofort freigegeben werden.
    let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    *conn = db::init_in_memory_database().map_err(|e| e.to_string())?;

    // Alle zugehörigen Dateien dieses Stammbaums sammeln und physisch von der Festplatte entfernen
    let db_file = format!("{}.db", valid_name);
    let db_prefix = format!("{}.db-", valid_name);
    let sqlite_file = format!("{}.sqlite", valid_name);
    let sqlite_prefix = format!("{}.sqlite-", valid_name);

    let mut files_to_delete = Vec::new();
    if let Ok(entries) = fs::read_dir(app_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                if file_name == db_file
                    || file_name.starts_with(&db_prefix)
                    || file_name == sqlite_file
                    || file_name.starts_with(&sqlite_prefix)
                {
                    files_to_delete.push(path);
                }
            }
        }
    }

    for path in files_to_delete {
        if let Err(err) = remove_file_with_retry(&path) {
            let restore_path = app_dir.join(format!("{}.db", valid_name));
            if restore_path.exists() {
                if let Ok(restored_conn) = db::init_database(&restore_path) {
                    *conn = restored_conn;
                }
            }
            return Err(format!(
                "Stammbaum '{}' konnte nicht gelöscht werden (möglicherweise ist er noch auf einem anderen Rechner geöffnet): {}",
                valid_name, err
            ));
        }
    }

    // Falls noch andere Stammbäume existieren, auf einen verbleibenden wechseln.
    // Falls der letzte Stammbaum gelöscht wurde, KEINEN neuen Baum anlegen (active = "", remaining_trees = []).
    if !active.is_empty() && active.as_str() != valid_name && remaining_trees.contains(active) {
        let keep_path = app_dir.join(format!("{}.db", active));
        *conn = db::init_database(&keep_path).map_err(|e| e.to_string())?;
    } else if let Some(first) = remaining_trees.first() {
        let next_path = app_dir.join(format!("{}.db", first));
        *conn = db::init_database(&next_path).map_err(|e| e.to_string())?;
        *active = first.clone();
    } else {
        active.clear();
    }

    Ok(remaining_trees)
}

#[tauri::command]
fn delete_tree(state: State<AppState>, tree_name: String) -> Result<Vec<String>, String> {
    let valid_name = validate_tree_name(&tree_name)?;
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let peers = find_active_peer_hostnames(
        &app_dir,
        &state.instance_id,
        Some(&valid_name),
        current_epoch_ms(),
    );
    if !peers.is_empty() {
        return Err(format!(
            "Stammbaum '{}' kann nicht gelöscht werden, da er aktuell auf {} geöffnet ist.",
            valid_name,
            peers.join(", ")
        ));
    }
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    let mut active = state.active_tree.lock().map_err(|e| e.to_string())?;
    let remaining = delete_tree_internal(&app_dir, &mut conn, &mut active, &valid_name)?;
    persist_last_active_tree(
        &state.default_app_dir,
        (!active.is_empty()).then_some(active.as_str()),
    );
    Ok(remaining)
}

fn build_storage_info_dto(
    default_app_dir: &Path,
    current_dir: &Path,
    active_tree: &str,
    warning: Option<String>,
) -> StorageInfoDto {
    let cfg = load_storage_config(default_app_dir);
    let is_custom = !paths_are_equal(current_dir, default_app_dir);
    let is_fallback_active = cfg
        .custom_data_dir
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
        && !is_custom;
    let is_network = db::is_network_path(current_dir);
    let trees = list_tree_names(current_dir, None);

    StorageInfoDto {
        current_data_dir: current_dir.to_string_lossy().to_string(),
        default_data_dir: default_app_dir.to_string_lossy().to_string(),
        configured_custom_dir: cfg.custom_data_dir,
        is_custom,
        is_network_path: is_network,
        is_fallback_active,
        storage_warning: warning,
        trees,
        active_tree: active_tree.to_string(),
    }
}

#[tauri::command]
fn get_storage_info(state: State<AppState>) -> Result<StorageInfoDto, String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let active_tree = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    let warning = state.storage_warning.lock().map_err(|e| e.to_string())?.clone();
    Ok(build_storage_info_dto(
        &state.default_app_dir,
        &app_dir,
        &active_tree,
        warning,
    ))
}

#[tauri::command]
fn inspect_storage_directory(path: String) -> Result<TargetDirInspectionDto, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("Ungültiger Verzeichnispfad.".into());
    }
    let target = PathBuf::from(trimmed);
    let exists = target.exists();
    let is_network = db::is_network_path(&target);
    let existing_trees = if exists && target.is_dir() {
        list_tree_names(&target, None)
    } else {
        Vec::new()
    };

    match probe_writable_without_creating(&target) {
        Ok(()) => Ok(TargetDirInspectionDto {
            path: target.to_string_lossy().to_string(),
            exists,
            is_writable: true,
            is_network_path: is_network,
            existing_trees,
            error: None,
        }),
        Err(err) => Ok(TargetDirInspectionDto {
            path: target.to_string_lossy().to_string(),
            exists,
            is_writable: false,
            is_network_path: is_network,
            existing_trees,
            error: Some(err),
        }),
    }
}

pub fn change_storage_directory_internal(
    default_app_dir: &Path,
    app_dir_mutex: &Mutex<PathBuf>,
    conn_mutex: &Mutex<Connection>,
    active_tree_mutex: &Mutex<String>,
    warning_mutex: &Mutex<Option<String>>,
    new_path: Option<String>,
    transfer_mode: &str,
    overwrite_existing: bool,
) -> Result<StorageInfoDto, String> {
    if !matches!(transfer_mode, "move" | "copy" | "switch") {
        return Err(format!("Ungültiger Übertragungsmodus '{}'.", transfer_mode));
    }

    let target_dir = match new_path {
        Some(ref s) => {
            if s.contains('\0') {
                return Err("Ungültiger Verzeichnispfad.".into());
            }
            let trimmed = s.trim();
            if trimmed.is_empty() {
                default_app_dir.to_path_buf()
            } else {
                PathBuf::from(trimmed)
            }
        }
        None => default_app_dir.to_path_buf(),
    };

    verify_directory_writable(&target_dir)?;

    let mut app_dir = app_dir_mutex.lock().map_err(|e| e.to_string())?;
    let mut conn = conn_mutex.lock().map_err(|e| e.to_string())?;
    let mut active_tree = active_tree_mutex.lock().map_err(|e| e.to_string())?;
    let mut storage_warning = warning_mutex.lock().map_err(|e| e.to_string())?;

    let old_dir = app_dir.clone();
    let prev_active = active_tree.clone();

    if !paths_are_equal(&old_dir, &target_dir) {
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        *conn = db::init_in_memory_database().map_err(|e| e.to_string())?;

        if transfer_mode == "move" || transfer_mode == "copy" {
            let trees_to_transfer = list_tree_names(&old_dir, None);
            for tree_name in &trees_to_transfer {
                let src_db = old_dir.join(format!("{}.db", tree_name));
                let dst_db = target_dir.join(format!("{}.db", tree_name));

                db::prepare_db_for_transfer(&src_db).map_err(|e| {
                    format!(
                        "Konnte Datenbank '{}' nicht für Übertragung vorbereiten: {}",
                        tree_name, e
                    )
                })?;

                if dst_db.exists() && !overwrite_existing {
                    continue;
                }

                remove_db_sidecars(&dst_db)?;
                fs::copy(&src_db, &dst_db).map_err(|e| {
                    format!("Fehler beim Kopieren von '{}': {}", tree_name, e)
                })?;

                let src_len = fs::metadata(&src_db).map(|m| m.len()).unwrap_or(0);
                let dst_len = fs::metadata(&dst_db).map(|m| m.len()).unwrap_or(0);
                if !dst_db.exists() || dst_len != src_len {
                    return Err(format!(
                        "Kopierte Datenbank '{}' ist unvollständig.",
                        tree_name
                    ));
                }

                if transfer_mode == "move" {
                    remove_file_with_retry(&src_db)?;
                    remove_db_sidecars(&src_db)?;
                }
            }

            if let Ok(entries) = fs::read_dir(&old_dir) {
                for entry in entries.flatten() {
                    let src_path = entry.path();
                    if let Some(file_name) = src_path.file_name().and_then(|s| s.to_str()) {
                        if file_name.ends_with(".db.bak") && src_path.is_file() {
                            let dst_path = target_dir.join(file_name);
                            if dst_path.exists() && !overwrite_existing {
                                continue;
                            }
                            if fs::copy(&src_path, &dst_path).is_ok() && transfer_mode == "move" {
                                let _ = remove_file_with_retry(&src_path);
                            }
                        }
                    }
                }
            }
        }
    }

    *app_dir = target_dir.clone();
    *storage_warning = None;

    let new_trees = list_tree_names(&target_dir, None);
    if !prev_active.is_empty() && new_trees.contains(&prev_active) {
        let db_path = target_dir.join(format!("{}.db", prev_active));
        *conn = db::init_database(&db_path).map_err(|e| e.to_string())?;
        *active_tree = prev_active;
    } else if let Some(first) = new_trees.first() {
        let db_path = target_dir.join(format!("{}.db", first));
        *conn = db::init_database(&db_path).map_err(|e| e.to_string())?;
        *active_tree = first.clone();
    } else {
        *conn = db::init_in_memory_database().map_err(|e| e.to_string())?;
        active_tree.clear();
    }

    let custom_data_dir = if paths_are_equal(&target_dir, default_app_dir) {
        None
    } else {
        Some(target_dir.to_string_lossy().to_string())
    };
    let last_active_tree = (!active_tree.is_empty()).then(|| active_tree.clone());
    save_storage_config(
        default_app_dir,
        &StorageConfigFile {
            custom_data_dir,
            last_active_tree,
        },
    )?;

    Ok(build_storage_info_dto(
        default_app_dir,
        &app_dir,
        &active_tree,
        storage_warning.clone(),
    ))
}

#[tauri::command]
fn change_storage_directory(
    state: State<AppState>,
    new_path: Option<String>,
    transfer_mode: String,
    overwrite_existing: Option<bool>,
) -> Result<StorageInfoDto, String> {
    let old_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    if transfer_mode == "move" {
        let peers =
            find_active_peer_hostnames(&old_dir, &state.instance_id, None, current_epoch_ms());
        if !peers.is_empty() {
            return Err(format!(
                "Speicherort kann im Modus 'Verschieben' nicht geändert werden, solange andere Instanzen ({}) verbunden sind. Bitte schließen Sie diese zuerst oder wählen Sie 'Daten kopieren' bzw. 'Nur Verzeichnis wechseln'.",
                peers.join(", ")
            ));
        }
    }
    let res = change_storage_directory_internal(
        &state.default_app_dir,
        &state.app_dir,
        &state.db,
        &state.active_tree,
        &state.storage_warning,
        new_path,
        &transfer_mode,
        overwrite_existing.unwrap_or(false),
    )?;
    let new_dir = PathBuf::from(&res.current_data_dir);
    if !paths_are_equal(&old_dir, &new_dir) {
        remove_peer_session_file(&old_dir, &state.instance_id);
    }
    Ok(res)
}

fn peer_sessions_dir(app_dir: &Path) -> PathBuf {
    app_dir.join(".lg_sessions")
}

pub fn remove_peer_session_file(app_dir: &Path, instance_id: &str) {
    let path = peer_sessions_dir(app_dir).join(format!("{}.json", instance_id));
    if path.exists() {
        let _ = fs::remove_file(path);
    }
}

/// Writes the local instance heartbeat file into `.lg_sessions/` and returns active peer sessions
/// viewing the same tree, pruning expired session files older than 60 seconds.
#[allow(clippy::too_many_arguments)]
pub fn update_and_read_peer_sessions(
    app_dir: &Path,
    instance_id: &str,
    hostname: &str,
    active_tree: &str,
    is_editing: bool,
    active_design_doc_id: Option<String>,
    active_design_doc_name: Option<String>,
    now_ms: u64,
) -> Vec<PeerSessionDto> {
    let sessions_dir = peer_sessions_dir(app_dir);
    if fs::create_dir_all(&sessions_dir).is_err() {
        return Vec::new();
    }

    let own_session = PeerSessionDto {
        instance_id: instance_id.to_string(),
        hostname: hostname.to_string(),
        active_tree: active_tree.to_string(),
        is_editing,
        active_design_doc_id,
        active_design_doc_name,
        last_seen_ms: now_ms,
    };

    let own_path = sessions_dir.join(format!("{}.json", instance_id));
    if let Ok(json) = serde_json::to_string(&own_session) {
        let _ = fs::write(&own_path, json);
    }

    let mut peers = Vec::new();
    if let Ok(entries) = fs::read_dir(&sessions_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") || !path.is_file() {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&path) else {
                continue;
            };
            let Ok(peer) = serde_json::from_str::<PeerSessionDto>(&raw) else {
                continue;
            };
            if peer.instance_id == instance_id {
                continue;
            }
            let age_ms = now_ms.saturating_sub(peer.last_seen_ms);
            if age_ms > 60_000 {
                let _ = fs::remove_file(&path);
                continue;
            }
            if age_ms > 25_000 {
                continue;
            }
            if !active_tree.is_empty() && peer.active_tree == active_tree {
                peers.push(peer);
            }
        }
    }

    peers.sort_by(|a, b| {
        a.hostname
            .cmp(&b.hostname)
            .then_with(|| a.instance_id.cmp(&b.instance_id))
    });
    peers
}

pub fn find_active_peer_hostnames(
    app_dir: &Path,
    exclude_instance_id: &str,
    filter_tree: Option<&str>,
    now_ms: u64,
) -> Vec<String> {
    let sessions_dir = peer_sessions_dir(app_dir);
    let Ok(entries) = fs::read_dir(&sessions_dir) else {
        return Vec::new();
    };
    let mut hostnames = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") || !path.is_file() {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(peer) = serde_json::from_str::<PeerSessionDto>(&raw) else {
            continue;
        };
        if peer.instance_id == exclude_instance_id {
            continue;
        }
        if now_ms.saturating_sub(peer.last_seen_ms) > 25_000 {
            continue;
        }
        if let Some(tree) = filter_tree {
            if peer.active_tree != tree {
                continue;
            }
        }
        if !hostnames.contains(&peer.hostname) {
            hostnames.push(peer.hostname);
        }
    }
    hostnames.sort();
    hostnames
}

fn feed_hash_str(hasher: &mut Sha256, val: &str) {
    hasher.update((val.len() as u64).to_le_bytes());
    hasher.update(val.as_bytes());
}

/// Computes a deterministic SHA-256 fingerprint of all genealogy tables plus the per-document
/// `updated_at` timestamps from `design_documents` so clients can detect external writes.
pub fn compute_db_sync_fingerprints(
    conn: &Connection,
) -> Result<(String, HashMap<String, String>), String> {
    let mut hasher = Sha256::new();

    {
        feed_hash_str(&mut hasher, "INDIVIDUALS");
        let mut stmt = conn
            .prepare(
                "SELECT id, COALESCE(given_name,''), COALESCE(surname,''), COALESCE(sex,''),
                        COALESCE(birth_date,''), COALESCE(birth_place,''),
                        COALESCE(death_date,''), COALESCE(death_place,''), json_data
                 FROM individuals ORDER BY id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, String>(8)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, g, s, sex, bd, bp, dd, dp, j) = row.map_err(|e| e.to_string())?;
            for field in [&id, &g, &s, &sex, &bd, &bp, &dd, &dp, &j] {
                feed_hash_str(&mut hasher, field);
            }
        }
    }

    {
        feed_hash_str(&mut hasher, "FAMILIES");
        let mut stmt = conn
            .prepare(
                "SELECT id, COALESCE(husband_id,''), COALESCE(wife_id,''),
                        COALESCE(marriage_date,''), COALESCE(divorce_date,''),
                        is_divorced, json_data
                 FROM families ORDER BY id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, bool>(5)?,
                    r.get::<_, String>(6)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, h, w, md, dd, div, j) = row.map_err(|e| e.to_string())?;
            for field in [&id, &h, &w, &md, &dd, &j] {
                feed_hash_str(&mut hasher, field);
            }
            hasher.update([if div { 1 } else { 0 }]);
        }
    }

    {
        feed_hash_str(&mut hasher, "PARENT_CHILD");
        let mut stmt = conn
            .prepare("SELECT family_id, child_id FROM parent_child ORDER BY family_id, child_id")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (fid, cid) = row.map_err(|e| e.to_string())?;
            feed_hash_str(&mut hasher, &fid);
            feed_hash_str(&mut hasher, &cid);
        }
    }

    {
        feed_hash_str(&mut hasher, "ROOT_ANCESTORS");
        let mut stmt = conn
            .prepare(
                "SELECT person_id, starting_code, COALESCE(name,''), COALESCE(short_code,''), COALESCE(color,''), COALESCE(notes,'')
                 FROM root_ancestors ORDER BY person_id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (pid, code, name, short_code, color, notes) = row.map_err(|e| e.to_string())?;
            for field in [&pid, &code, &name, &short_code, &color, &notes] {
                feed_hash_str(&mut hasher, field);
            }
        }
    }

    {
        feed_hash_str(&mut hasher, "LINEAGE_BRANCHES");
        let mut stmt = conn
            .prepare(
                "SELECT id, root_person_id, anchor_person_id, name, short_code, color, notes
                 FROM lineage_branches ORDER BY root_person_id, anchor_person_id, id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, root_id, anchor_id, name, short_code, color, notes) =
                row.map_err(|e| e.to_string())?;
            for field in [&id, &root_id, &anchor_id, &name, &short_code, &color, &notes] {
                feed_hash_str(&mut hasher, field);
            }
        }
    }

    {
        feed_hash_str(&mut hasher, "HENRY_CODES");
        let mut stmt = conn
            .prepare(
                "SELECT proband_id, person_id, henry_code, generation
                 FROM proband_henry_codes ORDER BY proband_id, person_id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i32>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (prob, pid, code, gen_num) = row.map_err(|e| e.to_string())?;
            feed_hash_str(&mut hasher, &prob);
            feed_hash_str(&mut hasher, &pid);
            feed_hash_str(&mut hasher, &code);
            hasher.update(gen_num.to_le_bytes());
        }
    }

    {
        feed_hash_str(&mut hasher, "EVENTS");
        let mut stmt = conn
            .prepare(
                "SELECT id, owner_id, tag, COALESCE(date_str,''), COALESCE(place,''), json_data
                 FROM events ORDER BY id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, owner, tag, ds, pl, j) = row.map_err(|e| e.to_string())?;
            for field in [&id, &owner, &tag, &ds, &pl, &j] {
                feed_hash_str(&mut hasher, field);
            }
        }
    }

    {
        feed_hash_str(&mut hasher, "RESEARCH_TASKS");
        let mut stmt = conn
            .prepare(
                "SELECT id, status, priority_score, COALESCE(notes,''), updated_at
                 FROM research_tasks ORDER BY id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i32>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, status, prio, notes, updated) = row.map_err(|e| e.to_string())?;
            feed_hash_str(&mut hasher, &id);
            feed_hash_str(&mut hasher, &status);
            hasher.update(prio.to_le_bytes());
            feed_hash_str(&mut hasher, &notes);
            feed_hash_str(&mut hasher, &updated);
        }
    }

    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{:02x}", b);
    }

    let mut design_doc_timestamps = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, updated_at FROM design_documents")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (id, ts) = row.map_err(|e| e.to_string())?;
            design_doc_timestamps.insert(id, ts);
        }
    }

    Ok((hex, design_doc_timestamps))
}

#[tauri::command]
fn poll_storage_sync_state(
    state: State<AppState>,
    is_editing: Option<bool>,
    active_design_doc_id: Option<String>,
    active_design_doc_name: Option<String>,
    peer_display_name: Option<String>,
) -> Result<StorageSyncStateDto, String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let active_tree = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    let trees = list_tree_names(&app_dir, None);
    let is_network = db::is_network_path(&app_dir);

    let (genealogy_fingerprint, design_doc_timestamps) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        compute_db_sync_fingerprints(&conn)?
    };

    let effective_peer_name = peer_display_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| state.hostname.clone());

    let active_peers = update_and_read_peer_sessions(
        &app_dir,
        &state.instance_id,
        &effective_peer_name,
        &active_tree,
        is_editing.unwrap_or(false),
        active_design_doc_id.filter(|s| !s.trim().is_empty()),
        active_design_doc_name.filter(|s| !s.trim().is_empty()),
        current_epoch_ms(),
    );

    Ok(StorageSyncStateDto {
        active_tree,
        trees,
        is_network_path: is_network,
        genealogy_fingerprint,
        design_doc_timestamps,
        active_peers,
    })
}

#[tauri::command]
fn close_peer_session(state: State<AppState>) -> Result<(), String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    remove_peer_session_file(&app_dir, &state.instance_id);
    Ok(())
}

#[tauri::command]
async fn open_storage_directory(state: State<'_, AppState>) -> Result<(), String> {
    let dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(target_os = "windows")]
        {
            Command::new("explorer")
                .arg(&dir)
                .spawn()
                .map_err(|e| format!("Explorer konnte nicht gestartet werden: {}", e))?;
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            Command::new("open")
                .arg(&dir)
                .spawn()
                .map_err(|e| format!("Finder konnte nicht gestartet werden: {}", e))?;
            Ok(())
        }
        #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
        {
            Command::new("xdg-open")
                .arg(&dir)
                .spawn()
                .map_err(|e| format!("Dateimanager konnte nicht gestartet werden: {}", e))?;
            Ok(())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_all_persons(state: State<'_, AppState>) -> Result<Vec<Person>, String> {
    let db = std::sync::Arc::clone(&state.db);
    let diag = std::sync::Arc::clone(&state.diagnostics);
    tauri::async_runtime::spawn_blocking(move || {
        let record = diag.is_recording();
        let t0 = std::time::Instant::now();
        let conn = db.lock().map_err(|e| e.to_string())?;
        let t_lock = t0.elapsed().as_secs_f64() * 1000.0;
        let t_load_start = std::time::Instant::now();
        let result = get_all_persons_internal(&conn);
        if record {
            let t_load = t_load_start.elapsed().as_secs_f64() * 1000.0;
            let total = t0.elapsed().as_secs_f64() * 1000.0;
            let mut phases = HashMap::new();
            phases.insert("mutex_wait_ms".to_string(), t_lock);
            phases.insert("db_load_ms".to_string(), t_load);
            diag.record_event(
                "rust",
                "get_all_persons",
                total,
                result.as_ref().ok().map(|v| v.len()),
                Some(phases),
                None,
            );
        }
        result
    })
    .await
    .map_err(|e| e.to_string())?
}

pub fn get_all_persons_internal(conn: &Connection) -> Result<Vec<Person>, String> {

    let mut codes_stmt = conn
        .prepare("SELECT proband_id, person_id, henry_code, generation FROM proband_henry_codes")
        .map_err(|e| e.to_string())?;
    let code_rows = codes_stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i32>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut codes_map: HashMap<String, HashMap<String, ProbandData>> = HashMap::new();
    for r in code_rows {
        let (proband_id, person_id, henry_code, generation) = r.map_err(|e| e.to_string())?;
        codes_map
            .entry(person_id)
            .or_default()
            .insert(proband_id, ProbandData { henry_code, generation });
    }

    let mut spouse_map: HashMap<String, Vec<SpouseConnection>> = HashMap::new();
    let mut parent_map: HashMap<String, Vec<String>> = HashMap::new();
    let mut family_parents: HashMap<String, Vec<String>> = HashMap::new();
    let mut family_husband: HashMap<String, Option<String>> = HashMap::new();
    let mut family_wife: HashMap<String, Option<String>> = HashMap::new();

    let mut fam_stmt = conn
        .prepare("SELECT id, husband_id, wife_id, marriage_date, marriage_place, marriage_type, divorce_date, is_divorced, is_unmarried, is_separated, separation_date, json_data FROM families")
        .map_err(|e| e.to_string())?;
    let fam_rows = fam_stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, bool>(7)?,
                row.get::<_, bool>(8)?,
                row.get::<_, bool>(9)?,
                row.get::<_, Option<String>>(10)?,
                row.get::<_, String>(11)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    for f in fam_rows {
        let (
            fam_id,
            h_opt,
            w_opt,
            m_date,
            m_place_col,
            m_type,
            d_date,
            is_divorced,
            is_unmarried,
            is_separated,
            separation_date,
            json_str,
        ) = f.map_err(|e| e.to_string())?;

        let m_place = m_place_col.or_else(|| {
            serde_json::from_str::<serde_json::Value>(&json_str)
                .ok()
                .and_then(|val| {
                    val.get("MARR")?
                        .get("PLAC")?
                        .as_str()
                        .map(ToOwned::to_owned)
                })
        });

        let mut parents = Vec::with_capacity(2);
        if let Some(ref h) = h_opt {
            parents.push(h.clone());
        }
        if let Some(ref w) = w_opt {
            parents.push(w.clone());
        }
        family_parents.insert(fam_id.clone(), parents);
        family_husband.insert(fam_id.clone(), h_opt.clone());
        family_wife.insert(fam_id.clone(), w_opt.clone());

        if let (Some(h), Some(w)) = (h_opt, w_opt) {
            let conn_w = SpouseConnection {
                id: w.clone(),
                date: m_date.clone(),
                place: m_place.clone(),
                marriage_type: m_type.clone(),
                divorce_date: d_date.clone(),
                is_divorced,
                is_unmarried,
                is_separated,
                separation_date: separation_date.clone(),
                family_id: Some(fam_id.clone()),
            };
            let conn_h = SpouseConnection {
                id: h.clone(),
                date: m_date,
                place: m_place,
                marriage_type: m_type,
                divorce_date: d_date,
                is_divorced,
                is_unmarried,
                is_separated,
                separation_date,
                family_id: Some(fam_id),
            };

            let h_spouses = spouse_map.entry(h.clone()).or_default();
            if !h_spouses.iter().any(|c| c.id == w) {
                h_spouses.push(conn_w);
            }

            let w_spouses = spouse_map.entry(w).or_default();
            if !w_spouses.iter().any(|c| c.id == h) {
                w_spouses.push(conn_h);
            }
        }
    }

    let mut father_map: HashMap<String, String> = HashMap::new();
    let mut mother_map: HashMap<String, String> = HashMap::new();
    let mut children_map: HashMap<String, Vec<String>> = HashMap::new();

    let mut pedigree_map: HashMap<String, String> = HashMap::new();

    let mut pc_stmt = conn
        .prepare("SELECT family_id, child_id, pedigree FROM parent_child")
        .map_err(|e| e.to_string())?;
    let pc_rows = pc_stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    for pc in pc_rows {
        let (fam_id, child_id, pedi_opt) = pc.map_err(|e| e.to_string())?;
        if let Some(pedi) = pedi_opt {
            if !pedi.is_empty() && pedi != "BIRTH" {
                pedigree_map.entry(child_id.clone()).or_insert(pedi);
            }
        }
        if let Some(Some(h)) = family_husband.get(&fam_id) {
            father_map.insert(child_id.clone(), h.clone());
            let c_list = children_map.entry(h.clone()).or_default();
            if !c_list.contains(&child_id) {
                c_list.push(child_id.clone());
            }
        }
        if let Some(Some(w)) = family_wife.get(&fam_id) {
            mother_map.insert(child_id.clone(), w.clone());
            let c_list = children_map.entry(w.clone()).or_default();
            if !c_list.contains(&child_id) {
                c_list.push(child_id.clone());
            }
        }
        if let Some(parents) = family_parents.get(&fam_id) {
            let p_list = parent_map.entry(child_id).or_default();
            for p in parents {
                if !p_list.contains(p) {
                    p_list.push(p.clone());
                }
            }
        }
    }

    let mut alt_names_map: HashMap<String, Vec<String>> = HashMap::new();
    let mut alt_name_dtos_map: HashMap<String, Vec<PersonNameDto>> = HashMap::new();
    if let Ok(mut n_stmt) = conn.prepare(
        "SELECT id, person_id, is_primary, full_value, name_type, type_phrase, given_name, surname, prefix, nickname, surname_prefix, suffix, lang
         FROM person_names ORDER BY is_primary DESC, sort_order ASC",
    ) {
        if let Ok(n_rows) = n_stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(1)?,
                PersonNameDto {
                    id: r.get(0)?,
                    is_primary: r.get::<_, i64>(2)? != 0,
                    full_value: r.get(3)?,
                    name_type: r.get(4)?,
                    type_phrase: r.get(5)?,
                    given_name: r.get(6)?,
                    surname: r.get(7)?,
                    prefix: r.get(8)?,
                    nickname: r.get(9)?,
                    surname_prefix: r.get(10)?,
                    suffix: r.get(11)?,
                    lang: r.get(12)?,
                },
            ))
        }) {
            for (pid, dto) in n_rows.flatten() {
                let has_nick = dto.nickname.as_deref().is_some_and(|s| !s.trim().is_empty());
                let has_spfx = dto.surname_prefix.as_deref().is_some_and(|s| !s.trim().is_empty());
                let has_type = dto.name_type.as_deref().is_some_and(|s| !s.trim().is_empty());
                if let Some(ref nk) = dto.nickname {
                    if !nk.trim().is_empty() {
                        alt_names_map
                            .entry(pid.clone())
                            .or_default()
                            .push(format!("\"{}\"", nk.trim()));
                    }
                }
                if !dto.is_primary {
                    if let Some(ref fv) = dto.full_value {
                        let clean = fv.replace('/', "").trim().to_string();
                        if !clean.is_empty() {
                            let label = match dto.name_type.as_deref() {
                                Some("MAIDEN") => format!("geb. {}", clean),
                                Some("AKA") => format!("gen. {}", clean),
                                _ => clean,
                            };
                            alt_names_map.entry(pid.clone()).or_default().push(label);
                        }
                    }
                }
                if !dto.is_primary || has_nick || has_spfx || has_type {
                    alt_name_dtos_map.entry(pid).or_default().push(dto);
                }
            }
        }
    }

    let mut events_count_map: HashMap<String, usize> = HashMap::new();
    if let Ok(mut ev_stmt) = conn.prepare("SELECT owner_id, COUNT(*) FROM events WHERE owner_type = 'INDI' GROUP BY owner_id") {
        if let Ok(ev_rows) = ev_stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, usize>(1)?))) {
            for (oid, cnt) in ev_rows.flatten() {
                events_count_map.insert(oid, cnt);
            }
        }
    }

    let mut stmt = conn
        .prepare("SELECT id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, json(json_data), restriction FROM individuals ORDER BY surname, given_name")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            let id: String = row.get(0)?;
            let extra_str: Option<String> = row.get(8)?;
            let restriction: Option<String> = row.get(9).ok().flatten();
            let extra_json = extra_str
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| serde_json::json!({}));
            let p_data = codes_map.remove(&id).unwrap_or_default();
            let spouses = spouse_map.remove(&id).unwrap_or_default();
            let parents = parent_map.remove(&id).unwrap_or_default();
            let father = father_map.remove(&id);
            let mother = mother_map.remove(&id);
            let children = children_map.remove(&id).unwrap_or_default();
            let alt_names_summary = alt_names_map
                .remove(&id)
                .filter(|v| !v.is_empty())
                .map(|v| v.join("; "));
            let alt_names = alt_name_dtos_map.remove(&id).unwrap_or_default();
            let events_count = events_count_map.remove(&id).unwrap_or(0);
            let primary_pedigree = pedigree_map.remove(&id);

            Ok(Person {
                id,
                given_name: row.get(1)?,
                surname: row.get(2)?,
                sex: row.get(3)?,
                birth_date: row.get(4)?,
                birth_place: row.get(5)?,
                death_date: row.get(6)?,
                death_place: row.get(7)?,
                proband_data: p_data,
                gedcom_extra: extra_json,
                spouses,
                parent_ids: parents,
                father_id: father,
                mother_id: mother,
                children_ids: children,
                restriction,
                alt_names_summary,
                alt_names,
                events_count,
                primary_pedigree,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut result = Vec::new();
    for p in rows {
        result.push(p.map_err(|e| e.to_string())?);
    }
    Ok(result)
}

#[tauri::command]
fn get_person_details(
    state: State<AppState>,
    person_id: String,
) -> Result<PersonDetailsResponse, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("SELECT f.id, f.husband_id, f.wife_id, pc.pedigree, pc.pedigree_phrase, pc.status FROM parent_child pc JOIN families f ON pc.family_id = f.id WHERE pc.child_id = ?1")
        .map_err(|e| e.to_string())?;
    let mut parent_ids = Vec::new();
    let mut parent_links: Vec<ParentLinkDto> = Vec::new();
    let rows = stmt
        .query_map([&person_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<String>>(5)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    for r in rows {
        let (fid, h, w, pedi, pedi_phr, stat) = r.map_err(|e| e.to_string())?;
        let pedi_str = pedi.unwrap_or_else(|| "BIRTH".to_string());
        if let Some(hid) = h {
            parent_ids.push(hid.clone());
            parent_links.push(ParentLinkDto {
                family_id: fid.clone(),
                parent_id: hid,
                pedigree: pedi_str.clone(),
                pedigree_phrase: pedi_phr.clone(),
                status: stat.clone(),
            });
        }
        if let Some(wid) = w {
            parent_ids.push(wid.clone());
            parent_links.push(ParentLinkDto {
                family_id: fid,
                parent_id: wid,
                pedigree: pedi_str,
                pedigree_phrase: pedi_phr,
                status: stat,
            });
        }
    }
    let mut parents = Vec::new();
    for pid in parent_ids {
        if let Some(p) = fetch_relative_person(&conn, &pid)? {
            parents.push(p);
        }
    }

    let mut stmt = conn
        .prepare("SELECT pc.child_id FROM parent_child pc WHERE pc.family_id IN (SELECT family_id FROM parent_child WHERE child_id = ?1) AND pc.child_id != ?1")
        .map_err(|e| e.to_string())?;
    let sibling_ids: Vec<String> = stmt
        .query_map([&person_id], |row| row.get(0))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();
    let mut siblings = Vec::new();
    for sid in sibling_ids {
        if let Some(s) = fetch_relative_person(&conn, &sid)? {
            siblings.push(s);
        }
    }

    let mut stmt = conn
        .prepare("SELECT id, husband_id, wife_id, marriage_date, marriage_place, marriage_type, divorce_date, is_divorced, is_unmarried, is_separated, separation_date, restriction FROM families WHERE husband_id = ?1 OR wife_id = ?1")
        .map_err(|e| e.to_string())?;
    let spouses_iter = stmt
        .query_map([&person_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, bool>(7)?,
                row.get::<_, bool>(8)?,
                row.get::<_, bool>(9)?,
                row.get::<_, Option<String>>(10)?,
                row.get::<_, Option<String>>(11)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut spouses = Vec::new();
    let mut children_ids = Vec::new();
    let mut c_stmt = conn
        .prepare("SELECT child_id FROM parent_child WHERE family_id = ?1")
        .map_err(|e| e.to_string())?;

    for res in spouses_iter {
        let (
            fam_id,
            h_id,
            w_id,
            m_date,
            m_place,
            m_type,
            d_date,
            is_divorced,
            is_unmarried,
            is_separated,
            separation_date,
            fam_resn,
        ) = res.map_err(|e| e.to_string())?;
        let partner_id = if h_id.as_deref() == Some(person_id.as_str()) {
            w_id
        } else {
            h_id
        };
        let mut partner_name = None;
        let mut partner_henry = None;
        let mut partner_birth = None;
        let mut partner_death = None;

        if let Some(pid) = &partner_id {
            if let Some(p) = fetch_relative_person(&conn, pid)? {
                partner_name = Some(format!(
                    "{}, {}",
                    p.surname.as_deref().unwrap_or(""),
                    p.given_name.as_deref().unwrap_or("N.N.")
                ));
                partner_henry = p.henry_code;
                partner_birth = p.birth_date;
                partner_death = p.death_date;
            }
        }

        let c_ids: Vec<String> = c_stmt
            .query_map([&fam_id], |r| r.get(0))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        for cid in c_ids {
            if !children_ids.contains(&cid) {
                children_ids.push(cid);
            }
        }

        spouses.push(SpouseInfo {
            family_id: fam_id,
            partner_id,
            partner_name,
            partner_henry,
            partner_birth,
            partner_death,
            marriage_date: m_date,
            marriage_place: m_place,
            marriage_type: m_type,
            divorce_date: d_date,
            is_divorced,
            is_unmarried,
            is_separated,
            separation_date,
            restriction: fam_resn,
        });
    }

    let mut children = Vec::new();
    for cid in children_ids {
        if let Some(c) = fetch_relative_person(&conn, &cid)? {
            children.push(c);
        }
    }
    children.sort_by(|a, b| {
        let ka = parse_birth_sort_key(a.birth_date.as_deref().unwrap_or(""));
        let kb = parse_birth_sort_key(b.birth_date.as_deref().unwrap_or(""));
        ka.cmp(&kb).then_with(|| a.id.cmp(&b.id))
    });

    let mut stmt = conn
        .prepare("SELECT json_data, restriction FROM individuals WHERE id = ?1")
        .map_err(|e| e.to_string())?;
    let (json_str, restriction): (String, Option<String>) = stmt
        .query_row([&person_id], |row| Ok((row.get(0)?, row.get(1).ok().flatten())))
        .map_err(|e| e.to_string())?;
    let json_val: serde_json::Value =
        serde_json::from_str(&json_str).unwrap_or_else(|_| serde_json::json!({}));

    let mut notes = Vec::new();
    let mut note_mime: Option<String> = None;
    let mut note_lang: Option<String> = None;
    let mut gedcom_tags: HashMap<String, String> = HashMap::new();

    if let Some(obj) = json_val.as_object() {
        for (k, v) in obj {
            if k == "NOTE" {
                if let Some(s) = v.as_str() {
                    notes.push(s.to_string());
                } else if let Some(map) = v.as_object() {
                    if let Some(val) = map.get("_val").and_then(|x| x.as_str()) {
                        notes.push(val.to_string());
                    }
                    if let Some(m) = map.get("MIME").and_then(|x| x.as_str()) {
                        note_mime = Some(m.to_string());
                    }
                    if let Some(l) = map.get("LANG").and_then(|x| x.as_str()) {
                        note_lang = Some(l.to_string());
                    }
                }
            }
            if let Some(s) = v.as_str() {
                gedcom_tags.insert(k.clone(), s.to_string());
            } else if let Some(map) = v.as_object() {
                let main_val = map.get("_val").and_then(|x| x.as_str()).unwrap_or("");
                let sub_str = map
                    .iter()
                    .filter(|(sub_k, _)| *sub_k != "_val")
                    .map(|(sub_k, sub_v)| format!("{}: {}", sub_k, sub_v.as_str().unwrap_or("")))
                    .collect::<Vec<String>>()
                    .join(", ");
                let combined = if sub_str.is_empty() {
                    main_val.to_string()
                } else {
                    format!("{} ({})", main_val, sub_str)
                };
                gedcom_tags.insert(k.clone(), combined);
            }
        }
    }

    // Strukturierte Namen laden
    let mut names: Vec<PersonNameDto> = Vec::new();
    if let Ok(mut n_stmt) = conn.prepare(
        "SELECT id, is_primary, full_value, name_type, type_phrase, given_name, surname, prefix, nickname, surname_prefix, suffix, lang
         FROM person_names WHERE person_id = ?1 ORDER BY is_primary DESC, sort_order ASC",
    ) {
        if let Ok(rows) = n_stmt.query_map([&person_id], |r| {
            Ok(PersonNameDto {
                id: r.get(0)?,
                is_primary: r.get::<_, i32>(1)? != 0,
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
            names.extend(rows.flatten());
        }
    }

    // Strukturierte Ereignisse, Attribute & NO-Aussagen (Person + zugehörige Familien)
    let mut events: Vec<StructuredEventDto> = Vec::new();
    let mut event_tag_by_id: HashMap<String, String> = HashMap::new();
    if let Ok(mut e_stmt) = conn.prepare(
        "SELECT id, owner_id, owner_type, tag, event_kind, event_type, value_text, date_str, sort_date, date_time, place, place_lat, place_lng, cause, age, agency, restriction, json_data
         FROM events WHERE (owner_type = 'INDI' AND owner_id = ?1)
            OR (owner_type = 'FAM' AND owner_id IN (SELECT id FROM families WHERE husband_id = ?1 OR wife_id = ?1))
         ORDER BY sort_order ASC, id ASC",
    ) {
        if let Ok(rows) = e_stmt.query_map([&person_id], |r| {
            let jstr: String = r.get(17)?;
            let ev_notes = serde_json::from_str::<serde_json::Value>(&jstr)
                .ok()
                .and_then(|v| v.get("notes").and_then(|n| n.as_str()).map(String::from));
            Ok(StructuredEventDto {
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
                notes: ev_notes,
            })
        }) {
            for ev in rows.flatten() {
                event_tag_by_id.insert(ev.id.clone(), ev.tag.clone());
                events.push(ev);
            }
        }
    }
    events.sort_by(|a, b| {
        let ka = gedcom_date::parse_sort_key(
            a.sort_date
                .as_deref()
                .or(a.date_str.as_deref())
                .unwrap_or(""),
        );
        let kb = gedcom_date::parse_sort_key(
            b.sort_date
                .as_deref()
                .or(b.date_str.as_deref())
                .unwrap_or(""),
        );
        ka.cmp(&kb).then_with(|| a.tag.cmp(&b.tag))
    });

    // Assoziationen (ASSO + ROLE)
    let mut associations: Vec<AssociationDto> = Vec::new();
    if let Ok(mut a_stmt) = conn.prepare(
        "SELECT id, event_id, target_person_id, target_phrase, role, role_phrase, notes
         FROM associations WHERE owner_id = ?1",
    ) {
        if let Ok(rows) = a_stmt.query_map([&person_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        }) {
            for (aid, ev_id, target_pid, target_phr, role, role_phr, a_notes) in rows.flatten() {
                let target_name = if let Some(ref tid) = target_pid {
                    fetch_relative_person(&conn, tid)?.map(|p| {
                        format!(
                            "{}, {}",
                            p.surname.as_deref().unwrap_or("N.N."),
                            p.given_name.as_deref().unwrap_or("N.N.")
                        )
                    })
                } else {
                    None
                };
                let ev_tag = ev_id
                    .as_ref()
                    .and_then(|id| event_tag_by_id.get(id).cloned());
                associations.push(AssociationDto {
                    id: aid,
                    event_id: ev_id,
                    event_tag: ev_tag,
                    target_person_id: target_pid,
                    target_person_name: target_name,
                    target_phrase: target_phr,
                    role,
                    role_phrase: role_phr,
                    notes: a_notes,
                });
            }
        }
    }

    // Externe IDs (EXID, REFN, UID)
    let mut external_ids: Vec<ExternalIdDto> = Vec::new();
    if let Ok(mut x_stmt) = conn.prepare(
        "SELECT id, kind, value, type_uri FROM external_ids WHERE owner_id = ?1 AND owner_type = 'INDI'",
    ) {
        if let Ok(rows) = x_stmt.query_map([&person_id], |r| {
            Ok(ExternalIdDto {
                id: r.get(0)?,
                kind: r.get(1)?,
                value: r.get(2)?,
                type_uri: r.get(3)?,
            })
        }) {
            external_ids.extend(rows.flatten());
        }
    }

    Ok(PersonDetailsResponse {
        parents,
        siblings,
        spouses,
        children,
        notes,
        gedcom_tags,
        names,
        events,
        associations,
        external_ids,
        parent_links,
        restriction,
        note_mime,
        note_lang,
    })
}

fn fetch_relative_person(conn: &Connection, id: &str) -> Result<Option<RelativePerson>, String> {
    let mut stmt = conn
        .prepare("SELECT id, given_name, surname, henry_code, birth_date, death_date FROM individuals WHERE id = ?1")
        .map_err(|e| e.to_string())?;
    let mut rows = stmt
        .query_map([id], |row| {
            Ok(RelativePerson {
                id: row.get(0)?,
                given_name: row.get(1)?,
                surname: row.get(2)?,
                henry_code: row.get(3)?,
                birth_date: row.get(4)?,
                death_date: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    if let Some(row) = rows.next() {
        Ok(Some(row.map_err(|e| e.to_string())?))
    } else {
        Ok(None)
    }
}

fn get_root_ancestors_from_conn(conn: &Connection) -> Result<Vec<RootAncestorConfig>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT r.person_id, r.starting_code, i.given_name, i.surname,
                    COALESCE(r.name, ''), COALESCE(r.short_code, ''), COALESCE(r.color, ''), COALESCE(r.notes, '')
             FROM root_ancestors r
             JOIN individuals i ON r.person_id = i.id
             ORDER BY r.starting_code ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(RootAncestorConfig {
                person_id: row.get(0)?,
                starting_code: row.get(1)?,
                given_name: row.get(2)?,
                surname: row.get(3)?,
                name: row.get(4)?,
                short_code: row.get(5)?,
                color: row.get(6)?,
                notes: row.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut result = Vec::new();
    for r in rows {
        result.push(r.map_err(|e| e.to_string())?);
    }
    Ok(result)
}

#[tauri::command]
fn get_root_ancestors(state: State<AppState>) -> Result<Vec<RootAncestorConfig>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    get_root_ancestors_from_conn(&conn)
}

#[tauri::command]
fn add_root_ancestor(
    state: State<AppState>,
    person_id: String,
    starting_code: String,
    name: Option<String>,
    short_code: Option<String>,
    color: Option<String>,
    notes: Option<String>,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let trimmed_name = name.unwrap_or_default().trim().to_string();
    let trimmed_short = short_code.unwrap_or_default().trim().to_string();
    let trimmed_color = color.unwrap_or_default().trim().to_string();
    let trimmed_notes = notes.unwrap_or_default().trim().to_string();
    conn.execute(
        "INSERT INTO root_ancestors (person_id, starting_code, name, short_code, color, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(person_id) DO UPDATE SET
            starting_code = excluded.starting_code,
            name = CASE WHEN excluded.name != '' THEN excluded.name ELSE root_ancestors.name END,
            short_code = CASE WHEN excluded.short_code != '' THEN excluded.short_code ELSE root_ancestors.short_code END,
            color = CASE WHEN excluded.color != '' THEN excluded.color ELSE root_ancestors.color END,
            notes = CASE WHEN excluded.notes != '' THEN excluded.notes ELSE root_ancestors.notes END",
        rusqlite::params![
            person_id,
            starting_code,
            trimmed_name,
            trimmed_short,
            trimmed_color,
            trimmed_notes
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn update_root_ancestor_metadata_in_conn(
    conn: &Connection,
    person_id: &str,
    name: &str,
    short_code: &str,
    color: &str,
    notes: &str,
) -> Result<RootAncestorConfig, String> {
    let pid = person_id.trim();
    if pid.is_empty() {
        return Err("person_id must not be empty.".into());
    }
    let updated = conn
        .execute(
            "UPDATE root_ancestors
             SET name = ?1, short_code = ?2, color = ?3, notes = ?4
             WHERE person_id = ?5",
            rusqlite::params![
                name.trim(),
                short_code.trim(),
                color.trim(),
                notes.trim(),
                pid
            ],
        )
        .map_err(|e| e.to_string())?;
    if updated == 0 {
        return Err("Referenced root ancestor does not exist.".into());
    }
    conn.query_row(
        "SELECT r.person_id, r.starting_code, i.given_name, i.surname,
                COALESCE(r.name, ''), COALESCE(r.short_code, ''), COALESCE(r.color, ''), COALESCE(r.notes, '')
         FROM root_ancestors r
         JOIN individuals i ON r.person_id = i.id
         WHERE r.person_id = ?1
         LIMIT 1",
        [pid],
        |row| {
            Ok(RootAncestorConfig {
                person_id: row.get(0)?,
                starting_code: row.get(1)?,
                given_name: row.get(2)?,
                surname: row.get(3)?,
                name: row.get(4)?,
                short_code: row.get(5)?,
                color: row.get(6)?,
                notes: row.get(7)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_root_ancestor_metadata(
    state: State<AppState>,
    person_id: String,
    name: String,
    short_code: Option<String>,
    color: Option<String>,
    notes: Option<String>,
) -> Result<RootAncestorConfig, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    update_root_ancestor_metadata_in_conn(
        &conn,
        &person_id,
        &name,
        short_code.as_deref().unwrap_or(""),
        color.as_deref().unwrap_or(""),
        notes.as_deref().unwrap_or(""),
    )
}

fn remove_root_ancestor_in_conn(
    conn: &Connection,
    person_id: &str,
    delete_branches: bool,
) -> Result<(), String> {
    conn.execute(
        "DELETE FROM root_ancestors WHERE person_id = ?1",
        rusqlite::params![person_id],
    )
    .map_err(|e| e.to_string())?;
    if delete_branches {
        conn.execute(
            "DELETE FROM lineage_branches WHERE root_person_id = ?1",
            rusqlite::params![person_id],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn remove_root_ancestor(
    state: State<AppState>,
    person_id: String,
    delete_branches: Option<bool>,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    remove_root_ancestor_in_conn(&conn, &person_id, delete_branches.unwrap_or(false))
}

fn get_lineage_branches_from_conn(
    conn: &Connection,
    root_person_id: Option<&str>,
) -> Result<Vec<LineageBranchDto>, String> {
    let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<LineageBranchDto> {
        Ok(LineageBranchDto {
            id: row.get(0)?,
            root_person_id: row.get(1)?,
            anchor_person_id: row.get(2)?,
            name: row.get(3)?,
            short_code: row.get(4)?,
            color: row.get(5)?,
            notes: row.get(6)?,
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
        })
    };

    if let Some(rid) = root_person_id.map(str::trim).filter(|s| !s.is_empty()) {
        let mut stmt = conn
            .prepare(
                "SELECT id, root_person_id, anchor_person_id, name, short_code, color, notes, created_at, updated_at
                 FROM lineage_branches
                 WHERE root_person_id = ?1
                 ORDER BY created_at ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([rid], map_row)
            .map_err(|e| e.to_string())?;
        return rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string());
    }

    let mut stmt = conn
        .prepare(
            "SELECT id, root_person_id, anchor_person_id, name, short_code, color, notes, created_at, updated_at
             FROM lineage_branches
             ORDER BY root_person_id ASC, created_at ASC, id ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], map_row)
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

fn upsert_lineage_branch_in_conn(
    conn: &Connection,
    input: &UpsertLineageBranchInput,
) -> Result<LineageBranchDto, String> {
    let root_id = input.root_person_id.trim();
    let anchor_id = input.anchor_person_id.trim();
    if root_id.is_empty() || anchor_id.is_empty() {
        return Err("root_person_id and anchor_person_id must not be empty.".into());
    }
    if root_id == anchor_id {
        return Err("A Stammahn cannot be registered as their own branch anchor.".into());
    }

    let root_exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM individuals WHERE id = ?1)",
            [root_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let anchor_exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM individuals WHERE id = ?1)",
            [anchor_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if !root_exists || !anchor_exists {
        return Err("Referenced root_person_id or anchor_person_id does not exist.".into());
    }

    let now = chrono::Utc::now().to_rfc3339();
    let candidate_id = input
        .id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    conn.execute(
        "INSERT INTO lineage_branches
            (id, root_person_id, anchor_person_id, name, short_code, color, notes, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)
         ON CONFLICT(root_person_id, anchor_person_id) DO UPDATE SET
            name = excluded.name,
            short_code = excluded.short_code,
            color = excluded.color,
            notes = excluded.notes,
            updated_at = excluded.updated_at",
        rusqlite::params![
            candidate_id,
            root_id,
            anchor_id,
            input.name.trim(),
            input.short_code.trim(),
            input.color.trim(),
            input.notes.trim(),
            now,
        ],
    )
    .map_err(|e| e.to_string())?;

    conn.query_row(
        "SELECT id, root_person_id, anchor_person_id, name, short_code, color, notes, created_at, updated_at
         FROM lineage_branches
         WHERE root_person_id = ?1 AND anchor_person_id = ?2
         LIMIT 1",
        rusqlite::params![root_id, anchor_id],
        |row| {
            Ok(LineageBranchDto {
                id: row.get(0)?,
                root_person_id: row.get(1)?,
                anchor_person_id: row.get(2)?,
                name: row.get(3)?,
                short_code: row.get(4)?,
                color: row.get(5)?,
                notes: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

fn delete_lineage_branch_in_conn(conn: &Connection, id: &str) -> Result<(), String> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    conn.execute("DELETE FROM lineage_branches WHERE id = ?1", [trimmed])
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn bulk_create_lineage_branches_in_conn(
    conn: &Connection,
    input: &BulkCreateLineageBranchesInput,
) -> Result<Vec<LineageBranchDto>, String> {
    let root_id = input.root_person_id.trim();
    if root_id.is_empty() {
        return Err("root_person_id must not be empty.".into());
    }
    let root_exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM individuals WHERE id = ?1)",
            [root_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if !root_exists {
        return Err("Referenced root_person_id does not exist.".into());
    }

    let now = chrono::Utc::now().to_rfc3339();
    for raw_anchor in &input.anchor_person_ids {
        let anchor_id = raw_anchor.trim();
        if anchor_id.is_empty() || anchor_id == root_id {
            continue;
        }
        let anchor_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM individuals WHERE id = ?1)",
                [anchor_id],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if !anchor_exists {
            continue;
        }
        let id = uuid::Uuid::new_v4().to_string();
        conn.execute(
            "INSERT OR IGNORE INTO lineage_branches
                (id, root_person_id, anchor_person_id, name, short_code, color, notes, created_at, updated_at)
             VALUES (?1, ?2, ?3, '', '', '', '', ?4, ?4)",
            rusqlite::params![id, root_id, anchor_id, now],
        )
        .map_err(|e| e.to_string())?;
    }

    get_lineage_branches_from_conn(conn, Some(root_id))
}

fn cleanup_orphaned_lineage_branches_in_conn(
    conn: &Connection,
    root_person_id: Option<&str>,
    branch_ids: Option<&[String]>,
) -> Result<usize, String> {
    if let Some(ids) = branch_ids {
        let mut deleted = 0usize;
        for bid in ids {
            let trimmed = bid.trim();
            if trimmed.is_empty() {
                continue;
            }
            let n = if let Some(rid) = root_person_id.map(str::trim).filter(|s| !s.is_empty()) {
                conn.execute(
                    "DELETE FROM lineage_branches WHERE id = ?1 AND root_person_id = ?2",
                    rusqlite::params![trimmed, rid],
                )
                .map_err(|e| e.to_string())?
            } else {
                conn.execute("DELETE FROM lineage_branches WHERE id = ?1", [trimmed])
                    .map_err(|e| e.to_string())?
            };
            deleted += n;
        }
        return Ok(deleted);
    }

    let deleted = if let Some(rid) = root_person_id.map(str::trim).filter(|s| !s.is_empty()) {
        conn.execute(
            "DELETE FROM lineage_branches
             WHERE root_person_id = ?1
               AND root_person_id NOT IN (SELECT person_id FROM root_ancestors)",
            [rid],
        )
        .map_err(|e| e.to_string())?
    } else {
        conn.execute(
            "DELETE FROM lineage_branches
             WHERE root_person_id NOT IN (SELECT person_id FROM root_ancestors)",
            [],
        )
        .map_err(|e| e.to_string())?
    };
    Ok(deleted)
}

#[tauri::command]
fn get_lineage_branches(
    state: State<AppState>,
    root_person_id: Option<String>,
) -> Result<Vec<LineageBranchDto>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    get_lineage_branches_from_conn(&conn, root_person_id.as_deref())
}

#[tauri::command]
fn upsert_lineage_branch(
    state: State<AppState>,
    input: UpsertLineageBranchInput,
) -> Result<LineageBranchDto, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    upsert_lineage_branch_in_conn(&conn, &input)
}

#[tauri::command]
fn delete_lineage_branch(state: State<AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    delete_lineage_branch_in_conn(&conn, &id)
}

#[tauri::command]
fn bulk_create_lineage_branches(
    state: State<AppState>,
    input: BulkCreateLineageBranchesInput,
) -> Result<Vec<LineageBranchDto>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    bulk_create_lineage_branches_in_conn(&conn, &input)
}

#[tauri::command]
fn cleanup_orphaned_lineage_branches(
    state: State<AppState>,
    root_person_id: Option<String>,
    branch_ids: Option<Vec<String>>,
) -> Result<usize, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    cleanup_orphaned_lineage_branches_in_conn(
        &conn,
        root_person_id.as_deref(),
        branch_ids.as_deref(),
    )
}

#[tauri::command]
fn calculate_henry_codes_from_roots(state: State<AppState>) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    calculate_henry_codes_internal(&mut conn)
}

/// Parses heterogeneous date strings (ISO, German DD.MM.YYYY, and GEDCOM date tokens)
/// into a comparable `(year, month, day)` tuple for chronological sibling sorting.
fn parse_birth_sort_key(date: &str) -> (i32, i32, i32) {
    gedcom_date::parse_sort_key(date)
}

/// Computes Henry codes for all configured root ancestors (proband_henry_codes table).
/// Uses bulk queries and parent-indexed adjacency lists to avoid N+1 SQL queries.
fn calculate_henry_codes_internal(conn: &mut Connection) -> Result<(), String> {
    // 1. Geburtsdaten laden für die Sortierung der Geschwister
    let mut birth_dates: HashMap<String, String> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, birth_date FROM individuals")
            .map_err(|e| e.to_string())?;
        let iter = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
            })
            .map_err(|e| e.to_string())?;
        for res in iter {
            let (id, bd_opt) = res.map_err(|e| e.to_string())?;
            if let Some(bd) = bd_opt {
                birth_dates.insert(id, bd);
            }
        }
    }

    // 2. Alle Eltern-Kind-Zuordnungen in einer einzigen Abfrage laden (vermeidet N+1 Queries)
    let mut children_by_family: HashMap<String, Vec<String>> = HashMap::new();
    {
        let mut pc_stmt = conn
            .prepare("SELECT family_id, child_id FROM parent_child")
            .map_err(|e| e.to_string())?;
        let pc_iter = pc_stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| e.to_string())?;
        for pc_res in pc_iter {
            let (fam_id, child_id) = pc_res.map_err(|e| e.to_string())?;
            children_by_family.entry(fam_id).or_default().push(child_id);
        }
    }

    // 3. Familien laden und nach Elternteil indizieren für O(1)-Zugriff während der BFS
    struct FamilyRecord {
        husband: Option<String>,
        wife: Option<String>,
        children: Vec<String>,
    }

    let mut families: Vec<FamilyRecord> = Vec::new();
    let mut parent_to_families: HashMap<String, Vec<usize>> = HashMap::new();
    {
        let mut fam_stmt = conn
            .prepare("SELECT id, husband_id, wife_id FROM families")
            .map_err(|e| e.to_string())?;
        let fam_iter = fam_stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for fam_res in fam_iter {
            let (fam_id, husband, wife) = fam_res.map_err(|e| e.to_string())?;
            let children = children_by_family.remove(&fam_id).unwrap_or_default();
            let idx = families.len();
            if let Some(ref h) = husband {
                parent_to_families.entry(h.clone()).or_default().push(idx);
            }
            if let Some(ref w) = wife {
                parent_to_families.entry(w.clone()).or_default().push(idx);
            }
            families.push(FamilyRecord {
                husband,
                wife,
                children,
            });
        }
    }

    let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM proband_henry_codes", [])
        .map_err(|e| e.to_string())?;

    let mut roots = Vec::new();
    {
        let mut stmt = tx
            .prepare("SELECT person_id, starting_code FROM root_ancestors")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            roots.push(r.map_err(|e| e.to_string())?);
        }
    }

    {
        let mut insert_stmt = tx
            .prepare("INSERT INTO proband_henry_codes (proband_id, person_id, henry_code, generation) VALUES (?1, ?2, ?3, ?4)")
            .map_err(|e| e.to_string())?;

        for (proband_id, start_code) in roots {
            // Schritt A: Alle Nachkommen des gewählten Stammahnen ermitteln (Teil des Stammbaums dieses Stammahnen)
            let mut tree_members = HashSet::new();
            let mut member_queue = VecDeque::new();
            tree_members.insert(proband_id.clone());
            member_queue.push_back(proband_id.clone());

            while let Some(curr) = member_queue.pop_front() {
                if let Some(fam_indices) = parent_to_families.get(&curr) {
                    for &fam_idx in fam_indices {
                        for c in &families[fam_idx].children {
                            if c != &curr && tree_members.insert(c.clone()) {
                                member_queue.push_back(c.clone());
                            }
                        }
                    }
                }
            }

            // Schritt B: Henry-Codes vergeben:
            // - Wenn der Vater Teil des Stammbaums des gewählten Stammahnen ist (auch wenn beide Eltern im Stammbaum sind),
            //   werden die Linien patrilinear unter dem Vater weitergeführt.
            // - Wenn der Vater NICHT Teil des Stammbaums des gewählten Stammahnen ist,
            //   werden die Kinder unter der Mutter weitergeführt.
            let mut queue = VecDeque::new();
            queue.push_back((proband_id.clone(), start_code, 1));
            let mut visited = HashSet::new();

            while let Some((curr_id, code, gen_num)) = queue.pop_front() {
                if !visited.insert(curr_id.clone()) {
                    continue;
                }

                insert_stmt
                    .execute(rusqlite::params![&proband_id, &curr_id, &code, gen_num])
                    .map_err(|e| e.to_string())?;

                let mut all_children = Vec::new();
                if let Some(fam_indices) = parent_to_families.get(&curr_id) {
                    for &fam_idx in fam_indices {
                        let fam = &families[fam_idx];
                        let father_in_tree = fam
                            .husband
                            .as_ref()
                            .is_some_and(|h| tree_members.contains(h));
                        let mother_in_tree =
                            fam.wife.as_ref().is_some_and(|w| tree_members.contains(w));

                        let should_continue_here = if father_in_tree {
                            fam.husband.as_deref() == Some(curr_id.as_str())
                        } else if mother_in_tree {
                            fam.wife.as_deref() == Some(curr_id.as_str())
                        } else {
                            false
                        };

                        if should_continue_here {
                            for c in &fam.children {
                                // Verhindert Zyklen, Rekursion und doppelte Aufnahme
                                if !visited.contains(c) && !all_children.contains(c) && c != &curr_id
                                {
                                    all_children.push(c.clone());
                                }
                            }
                        }
                    }
                }

                // Kinder chronologisch nach Geburtsdatum sortieren (Jahr, Monat, Tag; mit ID als Tie-Breaker)
                all_children.sort_by(|a, b| {
                    let ka = parse_birth_sort_key(birth_dates.get(a).map_or("", String::as_str));
                    let kb = parse_birth_sort_key(birth_dates.get(b).map_or("", String::as_str));
                    ka.cmp(&kb).then_with(|| a.cmp(b))
                });

                for (idx, child_id) in all_children.into_iter().enumerate() {
                    let next_code = crate::db::generate_next_henry_code(&code, idx + 1);
                    queue.push_back((child_id, next_code, gen_num + 1));
                }
            }
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

/// Checks via BFS whether `person_id` is already an ancestor of `parent_candidate_id`
/// to prevent cyclic parent-child relationships.
fn check_parent_recursion(
    conn: &Connection,
    person_id: &str,
    parent_candidate_id: &str,
) -> Result<bool, String> {
    if person_id == parent_candidate_id {
        return Ok(true); // Direkte Selbstreferenz
    }

    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    queue.push_back(parent_candidate_id.to_string());
    visited.insert(parent_candidate_id.to_string());

    let mut stmt = conn
        .prepare(
            "SELECT f.husband_id, f.wife_id 
             FROM parent_child pc 
             JOIN families f ON pc.family_id = f.id 
             WHERE pc.child_id = ?1",
        )
        .map_err(|e| e.to_string())?;

    while let Some(current_id) = queue.pop_front() {
        let parent_rows = stmt
            .query_map([&current_id], |row| {
                Ok((
                    row.get::<_, Option<String>>(0)?,
                    row.get::<_, Option<String>>(1)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for p_res in parent_rows {
            let (h_opt, w_opt) = p_res.map_err(|e| e.to_string())?;
            for pid in [h_opt, w_opt].into_iter().flatten() {
                if pid == person_id {
                    return Ok(true); // Rekursion erkannt! person_id ist ein Vorfahre von parent_candidate_id
                }
                if visited.insert(pid.clone()) {
                    queue.push_back(pid);
                }
            }
        }
    }

    Ok(false)
}

#[tauri::command]
fn update_person_parents(
    state: State<AppState>,
    person_id: String,
    father_id: Option<String>,
    mother_id: Option<String>,
) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;

    let f_opt = father_id.filter(|s| !s.trim().is_empty());
    let m_opt = mother_id.filter(|s| !s.trim().is_empty());

    // 1. Prüfen auf Rekursion (Zyklusprüfung)
    if let Some(fid) = &f_opt {
        if check_parent_recursion(&conn, &person_id, fid)? {
            return Err(
                "Rekursion erkannt: Der gewählte Vater ist bereits ein Nachfahre dieser Person."
                    .to_string(),
            );
        }
    }
    if let Some(mid) = &m_opt {
        if check_parent_recursion(&conn, &person_id, mid)? {
            return Err(
                "Rekursion erkannt: Die gewählte Mutter ist bereits ein Nachfahre dieser Person."
                    .to_string(),
            );
        }
    }

    let tx = db::begin_write_tx(&mut conn).map_err(|e| e.to_string())?;

    // Bisherige Elternschaften des Kindes lösen
    tx.execute(
        "DELETE FROM parent_child WHERE child_id = ?1",
        [&person_id],
    )
    .map_err(|e| e.to_string())?;

    // Falls mindestens ein Elternteil gesetzt ist:
    if f_opt.is_some() || m_opt.is_some() {
        // Prüfen, ob bereits eine Familie mit diesen Eltern existiert
        let existing_fam_id: Option<String> = {
            let mut stmt = tx
                .prepare(
                    "SELECT id FROM families 
                     WHERE (husband_id = ?1 OR (?1 IS NULL AND husband_id IS NULL))
                       AND (wife_id = ?2 OR (?2 IS NULL AND wife_id IS NULL))",
                )
                .map_err(|e| e.to_string())?;
            stmt.query_row(rusqlite::params![f_opt, m_opt], |row| row.get(0))
                .ok()
        };

        let target_fam_id = if let Some(fid) = existing_fam_id {
            fid
        } else {
            let fid = format!("F{}", uuid::Uuid::new_v4().simple());
            tx.execute(
                "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES (?1, ?1, ?2, ?3, 0, '{}')",
                rusqlite::params![fid, f_opt, m_opt],
            )
            .map_err(|e| e.to_string())?;
            fid
        };

        tx.execute(
            "INSERT INTO parent_child (family_id, child_id) VALUES (?1, ?2)",
            rusqlite::params![target_fam_id, person_id],
        )
        .map_err(|e| e.to_string())?;
    }

    // CHAN (Letzte Änderung) auf Person aktualisieren
    let chan = current_gedcom_chan();
    let current_json: Option<String> = tx
        .query_row(
            "SELECT json_data FROM individuals WHERE id = ?1",
            [&person_id],
            |row| row.get(0),
        )
        .ok();
    if let Some(json_str) = current_json {
        let mut root_obj: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&json_str).unwrap_or_default();
        root_obj.insert("CHAN".to_string(), chan);
        if let Ok(new_json) = serde_json::to_string(&root_obj) {
            let _ = tx.execute(
                "UPDATE individuals SET json_data = ?1 WHERE id = ?2",
                rusqlite::params![new_json, person_id],
            );
        }
    }

    tx.commit().map_err(|e| e.to_string())?;

    // Henry-Codes im Baum neu berechnen
    calculate_henry_codes_internal(&mut conn)?;

    Ok(())
}

#[tauri::command]
fn update_family_marriage(
    state: State<AppState>,
    family_id: String,
    marriage_date: Option<String>,
    marriage_place: Option<String>,
    marriage_type: Option<String>,
    divorce_date: Option<String>,
    is_divorced: bool,
    is_unmarried: Option<bool>,
    is_separated: Option<bool>,
    separation_date: Option<String>,
) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    update_family_partnership_internal(
        &mut conn,
        &family_id,
        marriage_date,
        marriage_place,
        marriage_type,
        divorce_date,
        is_divorced,
        is_unmarried.unwrap_or(false),
        is_separated.unwrap_or(false),
        separation_date,
    )
}

#[tauri::command]
fn update_person_restriction(
    state: State<AppState>,
    person_id: String,
    restriction: Option<String>,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let clean = restriction
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    conn.execute(
        "UPDATE individuals SET restriction = ?1 WHERE id = ?2",
        rusqlite::params![clean, person_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn upsert_person_event(
    state: State<AppState>,
    person_id: String,
    event: StructuredEventDto,
) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let ev_id = if event.id.trim().is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        event.id.clone()
    };
    let owner_id = if event.owner_id.trim().is_empty() {
        person_id
    } else {
        event.owner_id
    };
    let owner_type = if event.owner_type == "FAM" { "FAM" } else { "INDI" };
    let norm_date = gedcom_date::normalize_date_for_storage(event.date_str.as_deref());
    let ev_json = if let Some(ref n) = event.notes {
        serde_json::json!({ "notes": n }).to_string()
    } else {
        "{}".to_string()
    };
    conn.execute(
        "INSERT INTO events (id, owner_id, owner_type, tag, date_str, place, json_data, event_kind, event_type, value_text, sort_date, date_time, place_lat, place_lng, cause, age, agency, restriction)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)
         ON CONFLICT(id) DO UPDATE SET
           tag = excluded.tag,
           date_str = excluded.date_str,
           place = excluded.place,
           json_data = excluded.json_data,
           event_kind = excluded.event_kind,
           event_type = excluded.event_type,
           value_text = excluded.value_text,
           sort_date = excluded.sort_date,
           date_time = excluded.date_time,
           place_lat = excluded.place_lat,
           place_lng = excluded.place_lng,
           cause = excluded.cause,
           age = excluded.age,
           agency = excluded.agency,
           restriction = excluded.restriction",
        rusqlite::params![
            ev_id,
            owner_id,
            owner_type,
            event.tag.trim().to_ascii_uppercase(),
            norm_date,
            event.place,
            ev_json,
            event.event_kind,
            event.event_type,
            event.value_text,
            event.sort_date,
            event.date_time,
            event.place_lat,
            event.place_lng,
            event.cause,
            event.age,
            event.agency,
            event.restriction,
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(ev_id)
}

#[tauri::command]
fn delete_person_event(state: State<AppState>, event_id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM associations WHERE event_id = ?1", [&event_id])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM events WHERE id = ?1", [&event_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn upsert_person_name(
    state: State<AppState>,
    person_id: String,
    name: PersonNameDto,
) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    upsert_person_name_internal(&conn, &person_id, name)
}

fn upsert_person_name_internal(
    conn: &Connection,
    person_id: &str,
    name: PersonNameDto,
) -> Result<String, String> {
    let name_id = if name.id.trim().is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        name.id.clone()
    };
    let full_val = name.full_value.unwrap_or_else(|| {
        format!(
            "{} /{}/",
            name.given_name.as_deref().unwrap_or("").trim(),
            name.surname.as_deref().unwrap_or("").trim()
        )
    });
    conn.execute(
        "INSERT INTO person_names (id, person_id, is_primary, full_value, name_type, type_phrase, given_name, surname, prefix, nickname, surname_prefix, suffix, lang, json_data)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, '{}')
         ON CONFLICT(id) DO UPDATE SET
           full_value = excluded.full_value,
           name_type = excluded.name_type,
           type_phrase = excluded.type_phrase,
           given_name = excluded.given_name,
           surname = excluded.surname,
           prefix = excluded.prefix,
           nickname = excluded.nickname,
           surname_prefix = excluded.surname_prefix,
           suffix = excluded.suffix,
           lang = excluded.lang",
        rusqlite::params![
            name_id,
            person_id,
            if name.is_primary { 1 } else { 0 },
            full_val,
            name.name_type,
            name.type_phrase,
            name.given_name,
            name.surname,
            name.prefix,
            name.nickname,
            name.surname_prefix,
            name.suffix,
            name.lang,
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(name_id)
}

#[tauri::command]
fn delete_person_name(state: State<AppState>, name_id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM person_names WHERE id = ?1", [&name_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn upsert_person_association(
    state: State<AppState>,
    person_id: String,
    association: AssociationDto,
) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let aid = if association.id.trim().is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        association.id.clone()
    };
    conn.execute(
        "INSERT INTO associations (id, owner_id, owner_type, event_id, target_person_id, target_phrase, role, role_phrase, notes)
         VALUES (?1, ?2, 'INDI', ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(id) DO UPDATE SET
           event_id = excluded.event_id,
           target_person_id = excluded.target_person_id,
           target_phrase = excluded.target_phrase,
           role = excluded.role,
           role_phrase = excluded.role_phrase,
           notes = excluded.notes",
        rusqlite::params![
            aid,
            person_id,
            association.event_id,
            association.target_person_id,
            association.target_phrase,
            association.role,
            association.role_phrase,
            association.notes,
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(aid)
}

#[tauri::command]
fn delete_person_association(state: State<AppState>, association_id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM associations WHERE id = ?1", [&association_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn upsert_person_external_id(
    state: State<AppState>,
    person_id: String,
    external_id: ExternalIdDto,
) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let eid = if external_id.id.trim().is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        external_id.id.clone()
    };
    conn.execute(
        "INSERT INTO external_ids (id, owner_id, owner_type, kind, value, type_uri)
         VALUES (?1, ?2, 'INDI', ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
           kind = excluded.kind,
           value = excluded.value,
           type_uri = excluded.type_uri",
        rusqlite::params![
            eid,
            person_id,
            external_id.kind.trim().to_ascii_uppercase(),
            external_id.value.trim(),
            external_id.type_uri,
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(eid)
}

#[tauri::command]
fn delete_person_external_id(state: State<AppState>, external_id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM external_ids WHERE id = ?1", [&external_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn update_family_marriage_internal(
    conn: &mut Connection,
    family_id: &str,
    marriage_date: Option<String>,
    divorce_date: Option<String>,
    is_divorced: bool,
) -> Result<(), String> {
    update_family_partnership_internal(
        conn,
        family_id,
        marriage_date,
        None,
        None,
        divorce_date,
        is_divorced,
        false,
        false,
        None,
    )
}

pub fn update_family_partnership_internal(
    conn: &mut Connection,
    family_id: &str,
    marriage_date: Option<String>,
    marriage_place: Option<String>,
    marriage_type: Option<String>,
    divorce_date: Option<String>,
    is_divorced: bool,
    is_unmarried: bool,
    is_separated: bool,
    separation_date: Option<String>,
) -> Result<(), String> {
    let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    let (husband_id, wife_id, current_json): (Option<String>, Option<String>, String) = tx
        .query_row(
            "SELECT husband_id, wife_id, json_data FROM families WHERE id = ?1",
            [family_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| format!("Familie '{}' nicht gefunden: {}", family_id, e))?;

    let mut json_obj: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&current_json).unwrap_or_default();

    let (m_opt, place_clean, type_clean, d_opt, divorced_flag, sep_opt, separated_flag) =
        if is_unmarried {
            // Nicht-eheliche Verbindung: Heirats- und Scheidungsfelder automatisch leeren
            json_obj.remove("MARR");
            json_obj.remove("DIV");
            let s_opt = gedcom_date::normalize_date_for_storage(separation_date.as_deref());
            let s_flag = is_separated || s_opt.is_some();
            if !s_flag {
                if let Some(even_val) = json_obj.get("EVEN") {
                    if even_val
                        .get("TYPE")
                        .and_then(|v| v.as_str())
                        .is_some_and(|s| {
                            matches!(
                                s.trim().to_ascii_lowercase().as_str(),
                                "separation" | "trennung"
                            )
                        })
                    {
                        json_obj.remove("EVEN");
                    }
                }
            }
            (None, None, None, None, false, s_opt, s_flag)
        } else {
            // Ehe: ggf. veralteten NO MARR- und Separation-Eintrag aus json_data entfernen
            if let Some(no_val) = json_obj.get("NO") {
                if no_val
                    .get("_val")
                    .and_then(|v| v.as_str())
                    .is_some_and(|s| s.trim().eq_ignore_ascii_case("MARR"))
                {
                    json_obj.remove("NO");
                }
            }
            if let Some(even_val) = json_obj.get("EVEN") {
                if even_val
                    .get("TYPE")
                    .and_then(|v| v.as_str())
                    .is_some_and(|s| {
                        matches!(
                            s.trim().to_ascii_lowercase().as_str(),
                            "separation" | "trennung"
                        )
                    })
                {
                    json_obj.remove("EVEN");
                }
            }

            let m_opt = gedcom_date::normalize_date_for_storage(marriage_date.as_deref());
            let place_clean = marriage_place
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let type_clean = marriage_type
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

            if m_opt.is_some() || place_clean.is_some() || type_clean.is_some() {
                let mut marr_map = match json_obj.remove("MARR") {
                    Some(serde_json::Value::Object(map)) => map,
                    _ => serde_json::Map::new(),
                };
                if let Some(ref m_date) = m_opt {
                    marr_map.insert("DATE".to_string(), serde_json::Value::String(m_date.clone()));
                } else {
                    marr_map.remove("DATE");
                }
                if let Some(ref mp) = place_clean {
                    marr_map.insert("PLAC".to_string(), serde_json::Value::String(mp.clone()));
                } else {
                    marr_map.remove("PLAC");
                }
                if let Some(ref mt) = type_clean {
                    marr_map.insert("TYPE".to_string(), serde_json::Value::String(mt.clone()));
                } else {
                    marr_map.remove("TYPE");
                }
                json_obj.insert("MARR".to_string(), serde_json::Value::Object(marr_map));
            } else if let Some(serde_json::Value::Object(mut marr_map)) = json_obj.remove("MARR") {
                marr_map.remove("DATE");
                marr_map.remove("PLAC");
                marr_map.remove("TYPE");
                if !marr_map.is_empty() {
                    json_obj.insert("MARR".to_string(), serde_json::Value::Object(marr_map));
                }
            }

            let d_opt = gedcom_date::normalize_date_for_storage(divorce_date.as_deref());
            let divorced_flag = is_divorced || d_opt.is_some();
            if divorced_flag {
                let mut div_map = match json_obj.remove("DIV") {
                    Some(serde_json::Value::Object(map)) => map,
                    _ => serde_json::Map::new(),
                };
                if let Some(ref d_date) = d_opt {
                    div_map.insert("DATE".to_string(), serde_json::Value::String(d_date.clone()));
                } else {
                    div_map.remove("DATE");
                }
                json_obj.insert("DIV".to_string(), serde_json::Value::Object(div_map));
            } else {
                json_obj.remove("DIV");
            }

            (m_opt, place_clean, type_clean, d_opt, divorced_flag, None, false)
        };

    let json_str = serde_json::to_string(&json_obj).unwrap_or_else(|_| "{}".to_string());

    tx.execute(
        "UPDATE families
         SET marriage_date = ?1,
             marriage_place = ?2,
             marriage_type = ?3,
             divorce_date = ?4,
             is_divorced = ?5,
             is_unmarried = ?6,
             is_separated = ?7,
             separation_date = ?8,
             json_data = ?9
         WHERE id = ?10",
        rusqlite::params![
            m_opt,
            place_clean,
            type_clean,
            d_opt,
            divorced_flag,
            is_unmarried,
            separated_flag,
            sep_opt,
            json_str,
            family_id
        ],
    )
    .map_err(|e| e.to_string())?;

    // Synchronisation mit der events-Tabelle für GEDCOM-7.0-Konsistenz
    if is_unmarried {
        tx.execute(
            "DELETE FROM events WHERE owner_id = ?1 AND owner_type = 'FAM' AND event_kind = 'event' AND UPPER(tag) IN ('MARR', 'DIV')",
            [family_id],
        )
        .map_err(|e| e.to_string())?;

        let has_no_marr: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM events WHERE owner_id = ?1 AND owner_type = 'FAM' AND event_kind = 'non_event' AND UPPER(tag) = 'MARR'",
                [family_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if has_no_marr == 0 {
            let ev_id = uuid::Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO events (id, owner_id, owner_type, tag, event_kind, json_data, is_primary, sort_order)
                 VALUES (?1, ?2, 'FAM', 'MARR', 'non_event', '{}', 0, 0)",
                rusqlite::params![ev_id, family_id],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.execute(
            "DELETE FROM events WHERE owner_id = ?1 AND owner_type = 'FAM' AND event_kind = 'event' AND UPPER(tag) = 'EVEN' AND LOWER(COALESCE(event_type, '')) IN ('separation', 'trennung')",
            [family_id],
        )
        .map_err(|e| e.to_string())?;

        if separated_flag {
            let ev_id = uuid::Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO events (id, owner_id, owner_type, tag, date_str, event_kind, event_type, json_data, is_primary, sort_order)
                 VALUES (?1, ?2, 'FAM', 'EVEN', ?3, 'event', 'Separation', '{}', 0, 1)",
                rusqlite::params![ev_id, family_id, sep_opt],
            )
            .map_err(|e| e.to_string())?;
        }
    } else {
        // Bei Wechsel zurück auf Ehe: NO MARR und Separation-Event entfernen (CHIL-Links bleiben unverändert)
        tx.execute(
            "DELETE FROM events WHERE owner_id = ?1 AND owner_type = 'FAM' AND event_kind = 'non_event' AND UPPER(tag) = 'MARR'",
            [family_id],
        )
        .map_err(|e| e.to_string())?;

        tx.execute(
            "DELETE FROM events WHERE owner_id = ?1 AND owner_type = 'FAM' AND event_kind = 'event' AND UPPER(tag) = 'EVEN' AND LOWER(COALESCE(event_type, '')) IN ('separation', 'trennung')",
            [family_id],
        )
        .map_err(|e| e.to_string())?;

        // Vorhandene MARR-/DIV-Events in events aktuell halten, damit der Export keine veralteten Daten emittiert
        if m_opt.is_some() || place_clean.is_some() || type_clean.is_some() {
            tx.execute(
                "UPDATE events SET date_str = ?1, place = ?2, event_type = ?3 WHERE owner_id = ?4 AND owner_type = 'FAM' AND event_kind = 'event' AND UPPER(tag) = 'MARR'",
                rusqlite::params![m_opt, place_clean, type_clean, family_id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            tx.execute(
                "DELETE FROM events WHERE owner_id = ?1 AND owner_type = 'FAM' AND event_kind = 'event' AND UPPER(tag) = 'MARR'",
                [family_id],
            )
            .map_err(|e| e.to_string())?;
        }

        if divorced_flag {
            tx.execute(
                "UPDATE events SET date_str = ?1 WHERE owner_id = ?2 AND owner_type = 'FAM' AND event_kind = 'event' AND UPPER(tag) = 'DIV'",
                rusqlite::params![d_opt, family_id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            tx.execute(
                "DELETE FROM events WHERE owner_id = ?1 AND owner_type = 'FAM' AND event_kind = 'event' AND UPPER(tag) = 'DIV'",
                [family_id],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    // CHAN (Letzte Änderung) auf beiden Ehepartnern aktualisieren
    let chan = current_gedcom_chan();
    for partner_id in [husband_id, wife_id].into_iter().flatten() {
        let cur_ind_json: Option<String> = tx
            .query_row(
                "SELECT json_data FROM individuals WHERE id = ?1",
                [&partner_id],
                |r| r.get(0),
            )
            .ok();
        if let Some(ind_json_str) = cur_ind_json {
            let mut ind_root: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&ind_json_str).unwrap_or_default();
            ind_root.insert("CHAN".to_string(), chan.clone());
            if let Ok(new_ind_json) = serde_json::to_string(&ind_root) {
                let _ = tx.execute(
                    "UPDATE individuals SET json_data = ?1 WHERE id = ?2",
                    rusqlite::params![new_ind_json, partner_id],
                );
            }
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn link_spouses(
    state: State<AppState>,
    person_id: String,
    partner_id: String,
    is_unmarried: Option<bool>,
) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    link_spouses_internal(
        &mut conn,
        &person_id,
        &partner_id,
        is_unmarried.unwrap_or(false),
    )
}

pub fn link_spouses_internal(
    conn: &mut Connection,
    person_id: &str,
    partner_id: &str,
    is_unmarried: bool,
) -> Result<(), String> {
    if person_id == partner_id {
        return Err("Eine Person kann nicht mit sich selbst verknüpft werden.".to_string());
    }

    let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    let p1_sex: String = tx
        .query_row(
            "SELECT sex FROM individuals WHERE id = ?1",
            [person_id],
            |r| r.get(0),
        )
        .map_err(|_| format!("Person '{}' nicht gefunden.", person_id))?;

    let p2_sex: String = tx
        .query_row(
            "SELECT sex FROM individuals WHERE id = ?1",
            [partner_id],
            |r| r.get(0),
        )
        .map_err(|_| format!("Person '{}' nicht gefunden.", partner_id))?;

    let already_spouses: bool = tx
        .query_row(
            "SELECT EXISTS(
                SELECT 1 FROM families 
                WHERE (husband_id = ?1 AND wife_id = ?2) OR (husband_id = ?2 AND wife_id = ?1)
            )",
            rusqlite::params![person_id, partner_id],
            |r| r.get(0),
        )
        .unwrap_or(false);

    if already_spouses {
        return Err("Diese beiden Personen sind bereits als Ehepartner miteinander verknüpft.".to_string());
    }

    let (hid, wid) = if p1_sex == "M" || p2_sex == "F" {
        (Some(person_id.to_string()), Some(partner_id.to_string()))
    } else if p2_sex == "M" || p1_sex == "F" {
        (Some(partner_id.to_string()), Some(person_id.to_string()))
    } else {
        (Some(person_id.to_string()), Some(partner_id.to_string()))
    };

    let fid = format!("F{}", uuid::Uuid::new_v4().simple());
    tx.execute(
        "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, is_unmarried, json_data) VALUES (?1, ?1, ?2, ?3, 0, ?4, '{}')",
        rusqlite::params![fid, hid, wid, if is_unmarried { 1 } else { 0 }],
    )
    .map_err(|e| e.to_string())?;

    if is_unmarried {
        let ev_id = uuid::Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO events (id, owner_id, owner_type, tag, event_kind, json_data, is_primary, sort_order)
             VALUES (?1, ?2, 'FAM', 'MARR', 'non_event', '{}', 0, 0)",
            rusqlite::params![ev_id, fid],
        )
        .map_err(|e| e.to_string())?;
    }

    let chan = current_gedcom_chan();
    for p_id in [person_id, partner_id] {
        let cur_ind_json: Option<String> = tx
            .query_row(
                "SELECT json_data FROM individuals WHERE id = ?1",
                [p_id],
                |r| r.get(0),
            )
            .ok();
        if let Some(ind_json_str) = cur_ind_json {
            let mut ind_root: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&ind_json_str).unwrap_or_default();
            ind_root.insert("CHAN".to_string(), chan.clone());
            if let Ok(new_ind_json) = serde_json::to_string(&ind_root) {
                let _ = tx.execute(
                    "UPDATE individuals SET json_data = ?1 WHERE id = ?2",
                    rusqlite::params![new_ind_json, p_id],
                );
            }
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    calculate_henry_codes_internal(conn)?;
    Ok(())
}

#[tauri::command]
fn unlink_family(
    state: State<AppState>,
    family_id: String,
) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    unlink_family_internal(&mut conn, &family_id)
}

pub fn unlink_family_internal(
    conn: &mut Connection,
    family_id: &str,
) -> Result<(), String> {
    let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    let (husband_id, wife_id): (Option<String>, Option<String>) = tx
        .query_row(
            "SELECT husband_id, wife_id FROM families WHERE id = ?1",
            [family_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| format!("Familie '{}' nicht gefunden: {}", family_id, e))?;

    let child_ids: Vec<String> = {
        let mut stmt = tx
            .prepare("SELECT child_id FROM parent_child WHERE family_id = ?1")
            .map_err(|e| e.to_string())?;
        stmt.query_map([family_id], |r| r.get(0))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect()
    };

    tx.execute("DELETE FROM parent_child WHERE family_id = ?1", [family_id])
        .map_err(|e| e.to_string())?;

    tx.execute("DELETE FROM families WHERE id = ?1", [family_id])
        .map_err(|e| e.to_string())?;

    let chan = current_gedcom_chan();
    for p_id in [husband_id, wife_id].into_iter().flatten().chain(child_ids.into_iter()) {
        let cur_ind_json: Option<String> = tx
            .query_row(
                "SELECT json_data FROM individuals WHERE id = ?1",
                [&p_id],
                |r| r.get(0),
            )
            .ok();
        if let Some(ind_json_str) = cur_ind_json {
            let mut ind_root: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&ind_json_str).unwrap_or_default();
            ind_root.insert("CHAN".to_string(), chan.clone());
            if let Ok(new_ind_json) = serde_json::to_string(&ind_root) {
                let _ = tx.execute(
                    "UPDATE individuals SET json_data = ?1 WHERE id = ?2",
                    rusqlite::params![new_ind_json, p_id],
                );
            }
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    calculate_henry_codes_internal(conn)?;
    Ok(())
}

#[tauri::command]
fn add_child_link(
    state: State<AppState>,
    parent_id: String,
    child_id: String,
) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    add_child_link_internal(&mut conn, &parent_id, &child_id)
}

pub fn add_child_link_internal(
    conn: &mut Connection,
    parent_id: &str,
    child_id: &str,
) -> Result<(), String> {
    if parent_id == child_id {
        return Err("Eine Person kann nicht ihr eigenes Kind sein.".to_string());
    }

    if check_parent_recursion(conn, child_id, parent_id)? {
        return Err(
            "Rekursion erkannt: Die gewählte Person ist bereits ein Vorfahre/Nachfahre in dieser Beziehung."
                .to_string(),
        );
    }

    let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    let already_linked: bool = tx
        .query_row(
            "SELECT EXISTS(
                SELECT 1 FROM parent_child pc 
                JOIN families f ON pc.family_id = f.id 
                WHERE pc.child_id = ?1 AND (f.husband_id = ?2 OR f.wife_id = ?2)
            )",
            rusqlite::params![child_id, parent_id],
            |r| r.get(0),
        )
        .unwrap_or(false);

    if already_linked {
        return Err("Dieses Kind ist diesem Elternteil bereits zugeordnet.".to_string());
    }

    let existing_fam_id: Option<String> = tx
        .query_row(
            "SELECT id FROM families WHERE husband_id = ?1 OR wife_id = ?1 LIMIT 1",
            [parent_id],
            |r| r.get(0),
        )
        .ok();

    let target_fam_id = if let Some(fid) = existing_fam_id {
        fid
    } else {
        let is_male = tx
            .query_row(
                "SELECT sex FROM individuals WHERE id = ?1",
                [parent_id],
                |r| r.get::<_, String>(0),
            )
            .unwrap_or_else(|_| "U".to_string())
            == "M";
        let fid = format!("F{}", uuid::Uuid::new_v4().simple());
        let (hid, wid) = if is_male {
            (Some(parent_id.to_string()), None)
        } else {
            (None, Some(parent_id.to_string()))
        };
        tx.execute(
            "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES (?1, ?1, ?2, ?3, 0, '{}')",
            rusqlite::params![fid, hid, wid],
        )
        .map_err(|e| e.to_string())?;
        fid
    };

    tx.execute(
        "INSERT INTO parent_child (family_id, child_id) VALUES (?1, ?2)",
        rusqlite::params![target_fam_id, child_id],
    )
    .map_err(|e| e.to_string())?;

    let chan = current_gedcom_chan();
    for p_id in [parent_id, child_id] {
        let cur_ind_json: Option<String> = tx
            .query_row(
                "SELECT json_data FROM individuals WHERE id = ?1",
                [p_id],
                |r| r.get(0),
            )
            .ok();
        if let Some(ind_json_str) = cur_ind_json {
            let mut ind_root: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&ind_json_str).unwrap_or_default();
            ind_root.insert("CHAN".to_string(), chan.clone());
            if let Ok(new_ind_json) = serde_json::to_string(&ind_root) {
                let _ = tx.execute(
                    "UPDATE individuals SET json_data = ?1 WHERE id = ?2",
                    rusqlite::params![new_ind_json, p_id],
                );
            }
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    calculate_henry_codes_internal(conn)?;
    Ok(())
}

#[tauri::command]
fn remove_child_link(
    state: State<AppState>,
    parent_id: String,
    child_id: String,
) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    remove_child_link_internal(&mut conn, &parent_id, &child_id)
}

pub fn remove_child_link_internal(
    conn: &mut Connection,
    parent_id: &str,
    child_id: &str,
) -> Result<(), String> {
    let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    tx.execute(
        "DELETE FROM parent_child 
         WHERE child_id = ?1 AND family_id IN (
             SELECT id FROM families WHERE husband_id = ?2 OR wife_id = ?2
         )",
        rusqlite::params![child_id, parent_id],
    )
    .map_err(|e| e.to_string())?;

    let chan = current_gedcom_chan();
    for p_id in [parent_id, child_id] {
        let cur_ind_json: Option<String> = tx
            .query_row(
                "SELECT json_data FROM individuals WHERE id = ?1",
                [p_id],
                |r| r.get(0),
            )
            .ok();
        if let Some(ind_json_str) = cur_ind_json {
            let mut ind_root: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&ind_json_str).unwrap_or_default();
            ind_root.insert("CHAN".to_string(), chan.clone());
            if let Ok(new_ind_json) = serde_json::to_string(&ind_root) {
                let _ = tx.execute(
                    "UPDATE individuals SET json_data = ?1 WHERE id = ?2",
                    rusqlite::params![new_ind_json, p_id],
                );
            }
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    calculate_henry_codes_internal(conn)?;
    Ok(())
}

fn format_person_name(given: Option<&str>, surname: Option<&str>) -> String {
    match (given, surname) {
        (Some(g), Some(s)) if !g.is_empty() && !s.is_empty() => format!("{} {}", g, s),
        (Some(g), _) if !g.is_empty() => g.to_string(),
        (_, Some(s)) if !s.is_empty() => s.to_string(),
        _ => "N.N.".to_string(),
    }
}

/// Validates whether `id_str` conforms to the GEDCOM XREF format (max 20 ASCII chars,
/// starting with an alphanumeric character or `_`).
pub fn is_valid_gedcom_xref(id_str: &str) -> bool {
    let s = id_str.trim();
    if s.is_empty() {
        return false;
    }
    let inner = if s.starts_with('@') && s.ends_with('@') && s.len() >= 3 {
        &s[1..s.len() - 1]
    } else if !s.starts_with('@') && !s.ends_with('@') {
        s
    } else {
        return false;
    };

    if inner.is_empty() || inner.len() > 20 {
        return false;
    }

    let mut chars = inner.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    // Erstes Zeichen muss alphanumerisch oder ein Unterstrich sein (nicht '#' oder sonstige Sonderzeichen)
    if !(first.is_ascii_alphanumeric() || first == '_') {
        return false;
    }

    // Nachfolgende Zeichen: alphanumerisch, Unterstrich, Doppelpunkt, Punkt, Bindestrich
    chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '-'))
}

pub fn normalize_gedcom_xref(id_str: &str) -> String {
    let s = id_str.trim();
    if s.starts_with('@') && s.ends_with('@') && s.len() >= 3 {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

#[tauri::command]
fn get_next_person_id(state: State<AppState>) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    crate::db::get_next_individual_id(&conn)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn add_person(
    state: State<AppState>,
    target_person_id: Option<String>,
    relation_type: Option<String>,
    given_name: String,
    surname: String,
    sex: String,
    birth_date: Option<String>,
    birth_place: Option<String>,
    death_date: Option<String>,
    death_place: Option<String>,
    custom_id: Option<String>,
    is_auto_id: Option<bool>,
    is_unmarried: Option<bool>,
) -> Result<String, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    add_person_internal(
        &mut conn,
        target_person_id,
        relation_type,
        given_name,
        surname,
        sex,
        birth_date,
        birth_place,
        death_date,
        death_place,
        custom_id,
        is_auto_id.unwrap_or(false),
        is_unmarried.unwrap_or(false),
    )
}

#[allow(clippy::too_many_arguments)]
fn add_person_internal(
    conn: &mut Connection,
    target_person_id: Option<String>,
    relation_type: Option<String>,
    given_name: String,
    surname: String,
    sex: String,
    birth_date: Option<String>,
    birth_place: Option<String>,
    death_date: Option<String>,
    death_place: Option<String>,
    custom_id: Option<String>,
    is_auto_id: bool,
    is_unmarried: bool,
) -> Result<String, String> {
    let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    let new_id = if let Some(cid) = custom_id.filter(|s| !s.trim().is_empty()) {
        let trimmed = cid.trim();
        if !is_valid_gedcom_xref(trimmed) {
            return Err(format!(
                "Ungültige XREF-ID '{}'. Entspricht nicht dem GEDCOM-Format.",
                trimmed
            ));
        }
        let normalized = normalize_gedcom_xref(trimmed);
        let existing: Option<(Option<String>, Option<String>)> = tx
            .query_row(
                "SELECT given_name, surname FROM individuals WHERE id = ?1",
                [&normalized],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();
        if let Some((g, s)) = existing {
            if is_auto_id {
                crate::db::get_next_individual_id(&tx)?
            } else {
                let name = format_person_name(g.as_deref(), s.as_deref());
                return Err(format!(
                    "Die ID '{}' wird bereits von '{}' verwendet.",
                    normalized, name
                ));
            }
        } else {
            normalized
        }
    } else {
        crate::db::get_next_individual_id(&tx)?
    };

    let name_val = format!("{} /{}//", given_name, surname);
    let chan = current_gedcom_chan();
    let json_val = serde_json::json!({
        "NAME": name_val, "GIVN": given_name, "SURN": surname, "SEX": sex, "CHAN": chan
    });

    let norm_birth_date = gedcom_date::normalize_date_for_storage(birth_date.as_deref());
    let norm_death_date = gedcom_date::normalize_date_for_storage(death_date.as_deref());

    tx.execute(
        "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, json_data) VALUES (?1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        rusqlite::params![new_id, given_name, surname, sex, norm_birth_date, birth_place, norm_death_date, death_place, json_val.to_string()],
    )
    .map_err(|e| e.to_string())?;

    if let (Some(target_id), Some(rel)) = (target_person_id, relation_type) {
        if rel == "child" {
            let fam_id: Option<String> = tx
                .query_row(
                    "SELECT id FROM families WHERE husband_id = ?1 OR wife_id = ?1",
                    [&target_id],
                    |row| row.get(0),
                )
                .ok();
            let target_fam_id = if let Some(fid) = fam_id {
                fid
            } else {
                let fid = format!("F{}", uuid::Uuid::new_v4().simple());
                let is_male = tx
                    .query_row(
                        "SELECT sex FROM individuals WHERE id = ?1",
                        [&target_id],
                        |row| row.get::<_, String>(0),
                    )
                    .unwrap_or_default()
                    == "M";
                let (h, w) = if is_male {
                    (Some(target_id.as_str()), None)
                } else {
                    (None, Some(target_id.as_str()))
                };
                tx.execute(
                    "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES (?1, ?1, ?2, ?3, 0, ?4)",
                    rusqlite::params![fid, h, w, "{}"],
                )
                .map_err(|e| e.to_string())?;
                fid
            };
            tx.execute(
                "INSERT INTO parent_child (family_id, child_id) VALUES (?1, ?2)",
                rusqlite::params![target_fam_id, new_id],
            )
            .map_err(|e| e.to_string())?;
        } else if rel == "parent" {
            let fam_id = format!("F{}", uuid::Uuid::new_v4().simple());
            let (h, w) = if sex == "M" {
                (Some(new_id.as_str()), None)
            } else {
                (None, Some(new_id.as_str()))
            };
            tx.execute(
                "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES (?1, ?1, ?2, ?3, 0, ?4)",
                rusqlite::params![fam_id, h, w, "{}"],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT INTO parent_child (family_id, child_id) VALUES (?1, ?2)",
                rusqlite::params![fam_id, target_id],
            )
            .map_err(|e| e.to_string())?;
        } else if rel == "spouse" || rel == "unmarried_partner" {
            let unmarried_flag = is_unmarried || rel == "unmarried_partner";
            let fam_id = format!("F{}", uuid::Uuid::new_v4().simple());
            let is_male = tx
                .query_row(
                    "SELECT sex FROM individuals WHERE id = ?1",
                    [&target_id],
                    |row| row.get::<_, String>(0),
                )
                .unwrap_or_default()
                == "M";
            let (h, w) = if is_male {
                (Some(target_id.as_str()), Some(new_id.as_str()))
            } else {
                (Some(new_id.as_str()), Some(target_id.as_str()))
            };
            tx.execute(
                "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, is_unmarried, json_data) VALUES (?1, ?1, ?2, ?3, 0, ?4, ?5)",
                rusqlite::params![fam_id, h, w, if unmarried_flag { 1 } else { 0 }, "{}"],
            )
            .map_err(|e| e.to_string())?;
            if unmarried_flag {
                let ev_id = uuid::Uuid::new_v4().to_string();
                tx.execute(
                    "INSERT INTO events (id, owner_id, owner_type, tag, event_kind, json_data, is_primary, sort_order)
                     VALUES (?1, ?2, 'FAM', 'MARR', 'non_event', '{}', 0, 0)",
                    rusqlite::params![ev_id, fam_id],
                )
                .map_err(|e| e.to_string())?;
            }
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    calculate_henry_codes_internal(conn)?;
    Ok(new_id)
}

fn rewrite_json_id_array(json_str: &str, from_id: &str, to_id: Option<&str>) -> String {
    let Ok(ids) = serde_json::from_str::<Vec<String>>(json_str) else {
        return json_str.to_string();
    };
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let next = if id == from_id {
            match to_id {
                Some(t) => t.to_string(),
                None => continue,
            }
        } else {
            id
        };
        if !next.is_empty() && !out.contains(&next) {
            out.push(next);
        }
    }
    serde_json::to_string(&out).unwrap_or_else(|_| json_str.to_string())
}

fn rewrite_latex_book_config_branch_arrays(
    conn: &Connection,
    from_id: &str,
    to_id: Option<&str>,
) -> Result<(), String> {
    let rows: Vec<(String, String, String)> = {
        let mut stmt = conn
            .prepare(
                "SELECT root_person_id, selected_branch_ids_json, excluded_branch_ids_json
                 FROM latex_book_configs",
            )
            .map_err(|e| e.to_string())?;
        let mapped = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(|e| e.to_string())?;
        mapped.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
    };

    for (root_id, sel_json, excl_json) in rows {
        let new_sel = rewrite_json_id_array(&sel_json, from_id, to_id);
        let new_excl = rewrite_json_id_array(&excl_json, from_id, to_id);
        if new_sel != sel_json || new_excl != excl_json {
            conn.execute(
                "UPDATE latex_book_configs
                 SET selected_branch_ids_json = ?1, excluded_branch_ids_json = ?2
                 WHERE root_person_id = ?3",
                rusqlite::params![new_sel, new_excl, root_id],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn rename_person_references(
    conn: &Connection,
    from_id: &str,
    to_id: &str,
    update_xref: bool,
) -> Result<(), String> {
    if update_xref {
        conn.execute(
            "UPDATE individuals SET id = ?1, xref_id = ?1 WHERE id = ?2",
            rusqlite::params![to_id, from_id],
        )
        .map_err(|e| e.to_string())?;
    } else {
        conn.execute(
            "UPDATE individuals SET id = ?1 WHERE id = ?2",
            rusqlite::params![to_id, from_id],
        )
        .map_err(|e| e.to_string())?;
    }

    let queries = [
        "UPDATE families SET husband_id = ?1 WHERE husband_id = ?2",
        "UPDATE families SET wife_id = ?1 WHERE wife_id = ?2",
        "UPDATE parent_child SET child_id = ?1 WHERE child_id = ?2",
        "UPDATE events SET owner_id = ?1 WHERE owner_id = ?2 AND owner_type = 'INDI'",
        "UPDATE root_ancestors SET person_id = ?1 WHERE person_id = ?2",
        "UPDATE proband_henry_codes SET person_id = ?1 WHERE person_id = ?2",
        "UPDATE proband_henry_codes SET proband_id = ?1 WHERE proband_id = ?2",
        "UPDATE design_layouts SET proband_id = ?1 WHERE proband_id = ?2",
        "UPDATE OR IGNORE lineage_branches SET root_person_id = ?1 WHERE root_person_id = ?2",
        "UPDATE OR IGNORE lineage_branches SET anchor_person_id = ?1 WHERE anchor_person_id = ?2",
        "UPDATE OR IGNORE latex_book_configs SET root_person_id = ?1 WHERE root_person_id = ?2",
        "UPDATE OR IGNORE isolated_branch_states SET anchor_person_id = ?1 WHERE anchor_person_id = ?2",
    ];

    for sql in queries {
        conn.execute(sql, rusqlite::params![to_id, from_id])
            .map_err(|e| e.to_string())?;
    }

    rewrite_latex_book_config_branch_arrays(conn, from_id, Some(to_id))?;
    design_repo::rename_person_design_references(conn, from_id, to_id)?;

    Ok(())
}

/// Atomically updates a batch of persons, supporting cyclic ID swaps via a 2-phase temporary
/// ID rename across all relational tables (including Design Studio relational rules).
fn update_persons_batch_internal(
    conn: &mut Connection,
    updates: Vec<PersonUpdate>,
) -> Result<(), String> {
    if updates.is_empty() {
        return Ok(());
    }

    // 1. Pflichtfeld- und GEDCOM-Allowed-Values-Prüfung: Keine leere ID erlaubt und muss GEDCOM XREF entsprechen
    for u in &updates {
        let trimmed_new_id = u.person.id.trim();
        let name = format_person_name(
            u.person.given_name.as_deref(),
            u.person.surname.as_deref(),
        );
        if trimmed_new_id.is_empty() {
            return Err(format!(
                "Das Feld ID ist ein Pflichtfeld. Die ID von '{}' darf nicht leer sein.",
                name
            ));
        }
        if !is_valid_gedcom_xref(trimmed_new_id) {
            return Err(format!(
                "Ungültige XREF-ID '{}' für '{}'. Entspricht nicht dem GEDCOM-Format.",
                trimmed_new_id, name
            ));
        }
    }

    // IDs normalisieren (z.B. @I123@ -> I123)
    let mut updates = updates;
    for u in &mut updates {
        u.person.id = normalize_gedcom_xref(&u.person.id);
    }

    // 2. Gesamtheitliche Konsistenz: Duplikate innerhalb der geänderten Liste prüfen
    let mut target_id_map: HashMap<String, String> = HashMap::with_capacity(updates.len());
    for u in &updates {
        let name = format_person_name(
            u.person.given_name.as_deref(),
            u.person.surname.as_deref(),
        );
        if let Some(first_name) = target_id_map.get(&u.person.id) {
            return Err(format!(
                "Die ID '{}' wird mehrfach vergeben (an '{}' und '{}').",
                u.person.id, first_name, name
            ));
        }
        target_id_map.insert(u.person.id.clone(), name);
    }

    // 3. Durchführung der Änderungen mit 2-Phasen Rename (unter Deaktivierung der Fremdschlüssel-Prüfung)
    conn.execute_batch("PRAGMA foreign_keys = OFF;")
        .map_err(|e| e.to_string())?;

    let res = (|| -> Result<(), String> {
        let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;

        // Prüfen innerhalb der Schreibtransaktion, dass alle original_ids noch existieren
        for u in &updates {
            let name = format_person_name(
                u.person.given_name.as_deref(),
                u.person.surname.as_deref(),
            );
            let orig_exists: bool = tx
                .query_row(
                    "SELECT count(*) FROM individuals WHERE id = ?1",
                    [&u.original_id],
                    |r| r.get::<_, i64>(0),
                )
                .map_err(|e| e.to_string())?
                > 0;
            if !orig_exists {
                return Err(format!(
                    "Speicherkonflikt: Die Person '{}' ({}) wurde zwischenzeitlich auf einem anderen Rechner gelöscht, zusammengeführt oder umbenannt.",
                    name, u.original_id
                ));
            }
        }

        // Kollision gegen bestehende, unberührte Personen in DB innerhalb der Transaktion prüfen
        let batch_orig_ids: HashSet<&str> = updates.iter().map(|u| u.original_id.as_str()).collect();
        for u in &updates {
            let new_id = u.person.id.as_str();
            if new_id != u.original_id && !batch_orig_ids.contains(new_id) {
                let existing: Option<(Option<String>, Option<String>)> = tx
                    .query_row(
                        "SELECT given_name, surname FROM individuals WHERE id = ?1",
                        [new_id],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .ok();
                if let Some((g, s)) = existing {
                    let name = format_person_name(g.as_deref(), s.as_deref());
                    return Err(format!(
                        "Die ID '{}' wird bereits von '{}' verwendet.",
                        new_id, name
                    ));
                }
            }
        }

        // Phase 1: Vorübergehend auf eindeutige Temp-IDs umbenennen (verhindert Primary-Key-Konflikte bei Zyklen & Tausch)
        let mut temp_renames: Vec<(&PersonUpdate, String)> = Vec::new();
        for u in &updates {
            if u.person.id != u.original_id {
                let temp_id = format!("__TMP_ID_{}__", uuid::Uuid::new_v4().simple());
                rename_person_references(&tx, &u.original_id, &temp_id, false)?;
                temp_renames.push((u, temp_id));
            }
        }

        // Phase 2: Von Temp-IDs auf endgültige neue IDs umbenennen
        for (u, temp_id) in &temp_renames {
            rename_person_references(&tx, temp_id, &u.person.id, true)?;
        }

        // Phase 3: Alle Datensatz-Felder der Personen aktualisieren (inkl. automatischem CHAN-Timestamp)
        let chan = current_gedcom_chan();
        for u in &updates {
            let mut extra_map = match u.person.gedcom_extra {
                serde_json::Value::Object(ref map) => map.clone(),
                _ => serde_json::Map::new(),
            };
            // Normalize any DATE sub-fields in extra_map (e.g., CHR.DATE, BURI.DATE)
            for (tag_key, tag_val) in extra_map.iter_mut() {
                if tag_key.eq_ignore_ascii_case("CHAN") {
                    continue;
                }
                if let Some(sub_obj) = tag_val.as_object_mut() {
                    if let Some(d_str) = sub_obj.get("DATE").and_then(|v| v.as_str()).map(str::to_string) {
                        if let Some(norm) = gedcom_date::normalize_date_for_storage(Some(&d_str)) {
                            sub_obj.insert("DATE".to_string(), serde_json::Value::String(norm));
                        }
                    }
                }
            }
            extra_map.insert("CHAN".to_string(), chan.clone());
            let json_str = serde_json::to_string(&extra_map)
                .unwrap_or_else(|_| "{}".to_string());
            let norm_birth_date = gedcom_date::normalize_date_for_storage(u.person.birth_date.as_deref());
            let norm_death_date = gedcom_date::normalize_date_for_storage(u.person.death_date.as_deref());
            tx.execute(
                "UPDATE individuals SET given_name = ?1, surname = ?2, sex = ?3, birth_date = ?4, birth_place = ?5, death_date = ?6, death_place = ?7, json_data = ?8 WHERE id = ?9",
                rusqlite::params![
                    u.person.given_name,
                    u.person.surname,
                    u.person.sex,
                    norm_birth_date,
                    u.person.birth_place,
                    norm_death_date,
                    u.person.death_place,
                    json_str,
                    u.person.id
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        // Phase 4: Commit transaction and restore foreign keys.
        // Design Studio references were migrated via relational updates in `rename_person_references`.

        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    })();

    let fk_restore = conn.execute_batch("PRAGMA foreign_keys = ON;");
    res?;
    fk_restore.map_err(|e| e.to_string())?;

    // Henry-Codes neu berechnen
    calculate_henry_codes_internal(conn)?;
    Ok(())
}

#[tauri::command]
fn update_persons_batch(state: State<AppState>, updates: Vec<PersonUpdate>) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    update_persons_batch_internal(&mut conn, updates)
}

fn backup_current_tree_db(app_dir: &std::path::Path, active_tree: &str, action_prefix: &str) -> Result<String, String> {
    if active_tree.is_empty() {
        return Ok(String::new());
    }
    let direct_path = app_dir.join(format!("{}.db", active_tree));
    let (src_dir, src_path) = if direct_path.exists() {
        (app_dir.to_path_buf(), direct_path)
    } else {
        let legacy_dir = app_dir.join("databases");
        let legacy_path = legacy_dir.join(format!("{}.db", active_tree));
        if !legacy_path.exists() {
            return Ok(String::new());
        }
        (legacy_dir, legacy_path)
    };
    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let backup_filename = format!("{}_{}_{}.db.bak", active_tree, action_prefix, timestamp);
    let backup_path = src_dir.join(&backup_filename);
    std::fs::copy(&src_path, &backup_path).map_err(|e| format!("Backup fehlgeschlagen: {}", e))?;
    Ok(backup_filename)
}

#[derive(Debug, Clone, Serialize)]
struct TreeBackupInfoDto {
    filename: String,
    action_type: String,
    created_at_ms: u64,
    size_bytes: u64,
}

fn resolve_tree_db_dir(app_dir: &Path, active_tree: &str) -> Option<(PathBuf, PathBuf)> {
    let direct_path = app_dir.join(format!("{}.db", active_tree));
    if direct_path.exists() {
        return Some((app_dir.to_path_buf(), direct_path));
    }
    let legacy_dir = app_dir.join("databases");
    let legacy_path = legacy_dir.join(format!("{}.db", active_tree));
    if legacy_path.exists() {
        return Some((legacy_dir, legacy_path));
    }
    None
}

fn parse_backup_action_type(filename: &str, active_tree: &str) -> String {
    let prefix = format!("{}_", active_tree);
    let rest = filename
        .strip_prefix(&prefix)
        .and_then(|s| s.strip_suffix(".db.bak"))
        .unwrap_or("");
    for known in ["manual", "pre_restore", "pre_delete_batch", "pre_delete", "pre_merge"] {
        if rest.starts_with(known) {
            return known.to_string();
        }
    }
    "other".to_string()
}

fn validate_backup_filename(filename: &str, active_tree: &str) -> Result<(), String> {
    if active_tree.is_empty() {
        return Err("Kein aktiver Stammbaum ausgewählt.".to_string());
    }
    if filename.contains('/') || filename.contains('\\') || filename.contains("..") {
        return Err("Ungültiger Backup-Dateiname.".to_string());
    }
    let expected_prefix = format!("{}_", active_tree);
    if !filename.starts_with(&expected_prefix) || !filename.ends_with(".db.bak") {
        return Err("Backup-Datei gehört nicht zum aktiven Stammbaum.".to_string());
    }
    Ok(())
}

#[tauri::command]
fn list_tree_backups(state: State<AppState>) -> Result<Vec<TreeBackupInfoDto>, String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let active_tree = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    if active_tree.is_empty() {
        return Ok(Vec::new());
    }

    let Some((src_dir, _)) = resolve_tree_db_dir(&app_dir, &active_tree) else {
        return Ok(Vec::new());
    };

    let prefix = format!("{}_", active_tree);
    let mut backups = Vec::new();
    if let Ok(entries) = fs::read_dir(&src_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.starts_with(&prefix) || !name.ends_with(".db.bak") {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let created_at_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            backups.push(TreeBackupInfoDto {
                filename: name.to_string(),
                action_type: parse_backup_action_type(name, &active_tree),
                created_at_ms,
                size_bytes: meta.len(),
            });
        }
    }

    backups.sort_by(|a, b| {
        b.created_at_ms
            .cmp(&a.created_at_ms)
            .then_with(|| b.filename.cmp(&a.filename))
    });
    Ok(backups)
}

#[tauri::command]
fn create_tree_backup(state: State<AppState>) -> Result<String, String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let active_tree = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    if active_tree.is_empty() {
        return Err("Kein aktiver Stammbaum ausgewählt.".to_string());
    }
    {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }
    backup_current_tree_db(&app_dir, &active_tree, "manual")
}

#[tauri::command]
fn restore_tree_backup(state: State<AppState>, filename: String) -> Result<String, String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let active_tree = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    validate_backup_filename(&filename, &active_tree)?;

    let (src_dir, db_path) = resolve_tree_db_dir(&app_dir, &active_tree)
        .ok_or_else(|| "Datenbankdatei für den aktiven Stammbaum nicht gefunden.".to_string())?;
    let backup_path = src_dir.join(&filename);
    if !backup_path.is_file() {
        return Err("Ausgewählte Backup-Datei existiert nicht.".to_string());
    }

    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    *conn = db::init_in_memory_database().map_err(|e| e.to_string())?;

    let safety_backup = backup_current_tree_db(&app_dir, &active_tree, "pre_restore")?;

    for suffix in ["-wal", "-shm"] {
        let sidecar = src_dir.join(format!("{}.db{}", active_tree, suffix));
        if sidecar.exists() {
            let _ = fs::remove_file(&sidecar);
        }
    }

    if let Err(err) = fs::copy(&backup_path, &db_path) {
        if let Ok(reopened) = db::init_database(&db_path) {
            *conn = reopened;
        }
        return Err(format!("Wiederherstellung fehlgeschlagen: {}", err));
    }

    *conn = db::init_database(&db_path).map_err(|e| e.to_string())?;
    Ok(safety_backup)
}

#[tauri::command]
fn delete_tree_backup(state: State<AppState>, filename: String) -> Result<(), String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let active_tree = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    validate_backup_filename(&filename, &active_tree)?;

    let (src_dir, _) = resolve_tree_db_dir(&app_dir, &active_tree)
        .ok_or_else(|| "Stammbaumverzeichnis nicht gefunden.".to_string())?;
    let backup_path = src_dir.join(&filename);
    if backup_path.is_file() {
        fs::remove_file(&backup_path).map_err(|e| format!("Löschen fehlgeschlagen: {}", e))?;
    }
    Ok(())
}

#[tauri::command]
fn backup_all_databases(state: State<AppState>, target_dir: String) -> Result<usize, String> {
    let trimmed = target_dir.trim();
    if trimmed.is_empty() {
        return Err("Kein Zielordner angegeben.".to_string());
    }
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }

    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let dest_root = PathBuf::from(trimmed).join(format!("LineageGraph_Backup_{}", timestamp));
    fs::create_dir_all(&dest_root)
        .map_err(|e| format!("Zielordner konnte nicht erstellt werden: {}", e))?;

    let trees = list_tree_names(&app_dir, None);
    let mut copied_count = 0usize;
    for tree in trees {
        if let Some((_, db_path)) = resolve_tree_db_dir(&app_dir, &tree) {
            let dest_file = dest_root.join(format!("{}.db", tree));
            fs::copy(&db_path, &dest_file)
                .map_err(|e| format!("Fehler beim Sichern von '{}': {}", tree, e))?;
            copied_count += 1;
        }
    }

    Ok(copied_count)
}

pub fn delete_persons_batch_internal(
    conn: &mut Connection,
    person_ids: &[String],
) -> Result<(), String> {
    if person_ids.is_empty() {
        return Ok(());
    }

    let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    for pid in person_ids {
        // 1. Research tasks & isolated branch states
        tx.execute("DELETE FROM research_tasks WHERE person_id = ?1", [pid])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM isolated_branch_states WHERE anchor_person_id = ?1", [pid])
            .map_err(|e| e.to_string())?;

        // 2. Events owned by person
        tx.execute("DELETE FROM events WHERE owner_id = ?1", [pid])
            .map_err(|e| e.to_string())?;

        // 3. Parent-child links where person is child
        tx.execute("DELETE FROM parent_child WHERE child_id = ?1", [pid])
            .map_err(|e| e.to_string())?;

        // 4. Proband Henry codes, root ancestors, lineage branches & book configs
        tx.execute("DELETE FROM proband_henry_codes WHERE person_id = ?1 OR proband_id = ?1", [pid])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM root_ancestors WHERE person_id = ?1", [pid])
            .map_err(|e| e.to_string())?;
        tx.execute(
            "DELETE FROM lineage_branches WHERE root_person_id = ?1 OR anchor_person_id = ?1",
            [pid],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "DELETE FROM latex_book_configs WHERE root_person_id = ?1",
            [pid],
        )
        .map_err(|e| e.to_string())?;
        rewrite_latex_book_config_branch_arrays(&tx, pid, None)?;

        // 5. Families where person is husband or wife
        tx.execute("UPDATE families SET husband_id = NULL WHERE husband_id = ?1", [pid])
            .map_err(|e| e.to_string())?;
        tx.execute("UPDATE families SET wife_id = NULL WHERE wife_id = ?1", [pid])
            .map_err(|e| e.to_string())?;

        // 6. Delete individual
        tx.execute("DELETE FROM individuals WHERE id = ?1", [pid])
            .map_err(|e| e.to_string())?;
    }

    // 7. Clean up orphan families (neither husband nor wife, and no children)
    tx.execute(
        "DELETE FROM families 
         WHERE husband_id IS NULL 
           AND wife_id IS NULL 
           AND id NOT IN (SELECT family_id FROM parent_child)",
        [],
    )
    .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;

    // 8. Recalculate Henry codes
    calculate_henry_codes_internal(conn)?;

    Ok(())
}

pub fn delete_person_internal(conn: &mut Connection, person_id: &str) -> Result<(), String> {
    delete_persons_batch_internal(conn, &[person_id.to_string()])
}

pub fn get_person_events_internal(conn: &Connection, person_id: &str) -> Result<Vec<PersonEventDto>, String> {
    let mut stmt = conn
        .prepare("SELECT id, owner_id, tag, date_str, place, json_data FROM events WHERE owner_id = ?1")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([person_id], |r| {
            let json_str: String = r.get(5)?;
            let desc = serde_json::from_str::<serde_json::Value>(&json_str)
                .ok()
                .and_then(|val| {
                    val.get("NOTE")
                        .and_then(|n| n.as_str().or_else(|| n.get("_val")?.as_str()))
                        .map(|s| s.to_string())
                });

            Ok(PersonEventDto {
                id: r.get(0)?,
                owner_id: r.get(1)?,
                tag: r.get(2)?,
                date_str: r.get(3)?,
                place: r.get(4)?,
                description: desc,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut list = Vec::new();
    for r in rows {
        list.push(r.map_err(|e| e.to_string())?);
    }
    Ok(list)
}

pub fn merge_persons_internal(
    conn: &mut Connection,
    target_id: &str,
    source_id: &str,
    fields: &PersonMergeFieldsDto,
) -> Result<(), String> {
    if target_id == source_id {
        return Err("Ziel- und Quellperson dürfen nicht identisch sein.".to_string());
    }

    let tx = db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    let target_exists: bool = tx
        .query_row("SELECT count(*) FROM individuals WHERE id = ?1", [target_id], |r| r.get::<_, i64>(0))
        .map_err(|e| e.to_string())? > 0;
    if !target_exists {
        return Err(format!("Zielperson '{}' existiert nicht.", target_id));
    }

    let source_exists: bool = tx
        .query_row("SELECT count(*) FROM individuals WHERE id = ?1", [source_id], |r| r.get::<_, i64>(0))
        .map_err(|e| e.to_string())? > 0;
    if !source_exists {
        return Err(format!("Quellperson '{}' existiert nicht.", source_id));
    }

    // 1. Target json_data & audit note
    let mut target_json_val: serde_json::Value = {
        let cur_json: String = tx
            .query_row("SELECT json_data FROM individuals WHERE id = ?1", [target_id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        serde_json::from_str(&cur_json).unwrap_or_else(|_| serde_json::json!({}))
    };

    if let Some(ref note_text) = fields.audit_note {
        if !note_text.trim().is_empty() {
            let existing_note = target_json_val
                .get("NOTE")
                .and_then(|n| {
                    if let Some(s) = n.as_str() {
                        Some(s.to_string())
                    } else if let Some(map) = n.as_object() {
                        map.get("_val").and_then(|x| x.as_str()).map(|s| s.to_string())
                    } else {
                        None
                    }
                });

            let combined = if let Some(ex) = existing_note {
                format!("{}\n\n{}", ex, note_text.trim())
            } else {
                note_text.trim().to_string()
            };

            target_json_val["NOTE"] = serde_json::json!({ "_val": combined });
        }
    }

    let chan = current_gedcom_chan();
    target_json_val["CHAN"] = chan;

    // 2. Update target person's fields
    tx.execute(
        "UPDATE individuals SET
            given_name = ?1,
            surname = ?2,
            sex = ?3,
            birth_date = ?4,
            birth_place = ?5,
            death_date = ?6,
            death_place = ?7,
            json_data = ?8
         WHERE id = ?9",
        rusqlite::params![
            fields.given_name,
            fields.surname,
            fields.sex,
            fields.birth_date,
            fields.birth_place,
            fields.death_date,
            fields.death_place,
            serde_json::to_string(&target_json_val).unwrap_or_else(|_| "{}".to_string()),
            target_id,
        ],
    )
    .map_err(|e| e.to_string())?;

    // 3. Parents handling
    match fields.parent_family_source.as_str() {
        "source" => {
            tx.execute("DELETE FROM parent_child WHERE child_id = ?1", [target_id])
                .map_err(|e| e.to_string())?;
            tx.execute(
                "UPDATE OR IGNORE parent_child SET child_id = ?1 WHERE child_id = ?2",
                rusqlite::params![target_id, source_id],
            )
            .map_err(|e| e.to_string())?;
            tx.execute("DELETE FROM parent_child WHERE child_id = ?1", [source_id])
                .map_err(|e| e.to_string())?;
        }
        "target" => {
            tx.execute("DELETE FROM parent_child WHERE child_id = ?1", [source_id])
                .map_err(|e| e.to_string())?;
        }
        "none" => {
            tx.execute("DELETE FROM parent_child WHERE child_id IN (?1, ?2)", [target_id, source_id])
                .map_err(|e| e.to_string())?;
        }
        _ => {}
    }

    // 4. Spouses & Families handling
    // Resolve any self-marriage between target and source
    let self_fam_ids: Vec<String> = {
        let mut stmt = tx
            .prepare(
                "SELECT id FROM families 
                 WHERE (husband_id = ?1 AND wife_id = ?2) 
                    OR (husband_id = ?2 AND wife_id = ?1)",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(rusqlite::params![target_id, source_id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let mut list = Vec::new();
        for r in rows {
            list.push(r.map_err(|e| e.to_string())?);
        }
        list
    };

    for fam_id in self_fam_ids {
        tx.execute(
            "UPDATE families SET husband_id = ?1, wife_id = NULL WHERE id = ?2",
            rusqlite::params![target_id, fam_id],
        )
        .map_err(|e| e.to_string())?;
    }

    // Process source families
    let source_fam_rows: Vec<(String, Option<String>, Option<String>, Option<String>)> = {
        let mut stmt = tx
            .prepare("SELECT id, husband_id, wife_id, marriage_date FROM families WHERE husband_id = ?1 OR wife_id = ?1")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([source_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut list = Vec::new();
        for r in rows {
            list.push(r.map_err(|e| e.to_string())?);
        }
        list
    };

    for (fam_id, h_opt, w_opt, m_date) in source_fam_rows {
        let partner_id = if h_opt.as_deref() == Some(source_id) {
            w_opt.clone()
        } else {
            h_opt.clone()
        };

        if let Some(ref pid) = partner_id {
            let target_fam_id: Option<String> = tx
                .query_row(
                    "SELECT id FROM families 
                     WHERE (husband_id = ?1 AND wife_id = ?2) 
                        OR (husband_id = ?2 AND wife_id = ?1)",
                    rusqlite::params![target_id, pid],
                    |r| r.get(0),
                )
                .ok();

            if let Some(ref t_fam) = target_fam_id {
                let res = fields
                    .spouse_resolutions
                    .iter()
                    .find(|sr| sr.partner_id == *pid)
                    .map(|sr| sr.resolution.as_str())
                    .unwrap_or("merge");

                match res {
                    "keep_separate" => {
                        if h_opt.as_deref() == Some(source_id) {
                            tx.execute("UPDATE families SET husband_id = ?1 WHERE id = ?2", rusqlite::params![target_id, fam_id])
                                .map_err(|e| e.to_string())?;
                        } else {
                            tx.execute("UPDATE families SET wife_id = ?1 WHERE id = ?2", rusqlite::params![target_id, fam_id])
                                .map_err(|e| e.to_string())?;
                        }
                    }
                    _ => {
                        // "merge"
                        tx.execute(
                            "UPDATE OR IGNORE parent_child SET family_id = ?1 WHERE family_id = ?2",
                            rusqlite::params![t_fam, fam_id],
                        )
                        .map_err(|e| e.to_string())?;
                        tx.execute("DELETE FROM parent_child WHERE family_id = ?1", [&fam_id])
                            .map_err(|e| e.to_string())?;

                        let custom_date = fields
                            .spouse_resolutions
                            .iter()
                            .find(|sr| sr.partner_id == *pid)
                            .and_then(|sr| sr.marriage_date.clone())
                            .or(m_date);

                        if let Some(ref md) = custom_date {
                            tx.execute(
                                "UPDATE families SET marriage_date = ?1 WHERE id = ?2 AND (marriage_date IS NULL OR marriage_date = '')",
                                rusqlite::params![md, t_fam],
                            )
                            .map_err(|e| e.to_string())?;
                        }

                        tx.execute("DELETE FROM families WHERE id = ?1", [&fam_id])
                            .map_err(|e| e.to_string())?;
                    }
                }
                continue;
            }
        }

        // No partner conflict
        if h_opt.as_deref() == Some(source_id) {
            tx.execute("UPDATE families SET husband_id = ?1 WHERE id = ?2", rusqlite::params![target_id, fam_id])
                .map_err(|e| e.to_string())?;
        } else {
            tx.execute("UPDATE families SET wife_id = ?1 WHERE id = ?2", rusqlite::params![target_id, fam_id])
                .map_err(|e| e.to_string())?;
        }
    }

    // 5. Events handling
    let source_events: Vec<String> = {
        let mut stmt = tx.prepare("SELECT id FROM events WHERE owner_id = ?1").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([source_id], |r| r.get(0)).map_err(|e| e.to_string())?;
        let mut list = Vec::new();
        for r in rows {
            list.push(r.map_err(|e| e.to_string())?);
        }
        list
    };

    for eid in source_events {
        if fields.selected_event_ids.contains(&eid) {
            tx.execute("UPDATE events SET owner_id = ?1 WHERE id = ?2", rusqlite::params![target_id, eid])
                .map_err(|e| e.to_string())?;
        } else {
            tx.execute("DELETE FROM events WHERE id = ?1", [&eid])
                .map_err(|e| e.to_string())?;
        }
    }

    // 6. Research tasks handling
    tx.execute(
        "UPDATE OR IGNORE research_tasks SET person_id = ?1 WHERE person_id = ?2",
        rusqlite::params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM research_tasks WHERE person_id = ?1", [source_id])
        .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM isolated_branch_states WHERE anchor_person_id = ?1",
        [source_id],
    )
    .map_err(|e| e.to_string())?;

    // 6.5 Design Studio v2 Referenzen übertragen
    design_repo::reconcile_design_on_person_merge(&tx, target_id, source_id)?;

    // 6.6 Lineage branches & book configs reconciliation on merge
    tx.execute(
        "UPDATE OR IGNORE lineage_branches SET anchor_person_id = ?1 WHERE anchor_person_id = ?2",
        rusqlite::params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM lineage_branches WHERE anchor_person_id = ?1",
        [source_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE OR IGNORE lineage_branches SET root_person_id = ?1 WHERE root_person_id = ?2",
        rusqlite::params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM lineage_branches WHERE root_person_id = ?1",
        [source_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM lineage_branches WHERE root_person_id = anchor_person_id",
        [],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE OR IGNORE latex_book_configs SET root_person_id = ?1 WHERE root_person_id = ?2",
        rusqlite::params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM latex_book_configs WHERE root_person_id = ?1",
        [source_id],
    )
    .map_err(|e| e.to_string())?;
    rewrite_latex_book_config_branch_arrays(&tx, source_id, Some(target_id))?;

    // 7. Cleanup source from root_ancestors & proband_henry_codes
    tx.execute("DELETE FROM proband_henry_codes WHERE person_id = ?1 OR proband_id = ?1", [source_id])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM root_ancestors WHERE person_id = ?1", [source_id])
        .map_err(|e| e.to_string())?;

    // 8. Delete source individual
    tx.execute("DELETE FROM individuals WHERE id = ?1", [source_id])
        .map_err(|e| e.to_string())?;

    // 9. Clean up orphan families
    tx.execute(
        "DELETE FROM families 
         WHERE husband_id IS NULL 
           AND wife_id IS NULL 
           AND id NOT IN (SELECT family_id FROM parent_child)",
        [],
    )
    .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;

    // 10. Recalculate Henry codes
    calculate_henry_codes_internal(conn)?;

    Ok(())
}

#[tauri::command]
fn delete_person(
    state: State<AppState>,
    person_id: String,
) -> Result<(), String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let active_tree = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    let _ = backup_current_tree_db(&app_dir, &active_tree, "pre_delete");
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    delete_person_internal(&mut conn, &person_id)
}

#[tauri::command]
fn delete_persons_batch(
    state: State<AppState>,
    person_ids: Vec<String>,
) -> Result<(), String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let active_tree = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    let _ = backup_current_tree_db(&app_dir, &active_tree, "pre_delete_batch");
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    delete_persons_batch_internal(&mut conn, &person_ids)
}

#[tauri::command]
fn merge_persons(
    state: State<AppState>,
    target_id: String,
    source_id: String,
    fields: PersonMergeFieldsDto,
) -> Result<(), String> {
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let active_tree = state.active_tree.lock().map_err(|e| e.to_string())?.clone();
    let _ = backup_current_tree_db(&app_dir, &active_tree, "pre_merge");
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    merge_persons_internal(&mut conn, &target_id, &source_id, &fields)
}

#[tauri::command]
fn get_person_events(
    state: State<AppState>,
    person_id: String,
) -> Result<Vec<PersonEventDto>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    get_person_events_internal(&conn, &person_id)
}

#[tauri::command]
fn import_gedcom_file(state: State<AppState>, file_path: String) -> Result<usize, String> {
    let path = validate_user_file_path(&file_path, &["ged", "gedcom", "gdz"])?;
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    let mut active = state.active_tree.lock().map_err(|e| e.to_string())?;

    if active.is_empty() {
        let tree_name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| validate_tree_name(s).ok())
            .unwrap_or("lineagegraph")
            .to_string();
        let db_path = app_dir.join(format!("{}.db", tree_name));
        *conn = db::init_database(&db_path).map_err(|e| e.to_string())?;
        *active = tree_name.clone();
        persist_last_active_tree(&state.default_app_dir, Some(&tree_name));
    }

    let count = parser::import_gedcom(&mut conn, path)?;
    // Henry-Codes für eventuell bestehende Probanden berechnen
    calculate_henry_codes_internal(&mut conn)?;
    Ok(count)
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MediaAssetPayloadDto {
    pub meta: design_repo::MediaAssetMetaDto,
    pub data_url: String,
}

#[tauri::command]
fn list_design_documents(
    state: State<'_, AppState>,
    root_person_id: Option<String>,
    document_kind: Option<String>,
) -> Result<Vec<design_repo::DesignDocumentSummaryDto>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::list_design_documents(
        &conn,
        root_person_id.as_deref(),
        document_kind.as_deref(),
    )
}

#[tauri::command]
fn load_design_tree_bundle(
    state: State<'_, AppState>,
    document_id: String,
) -> Result<design_repo::DesignTreeBundleDto, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::load_design_tree_bundle(&conn, &document_id)
}

#[tauri::command]
fn save_design_document_v2(
    state: State<'_, AppState>,
    document: design_repo::DesignDocumentDto,
    overwrite_same_name: Option<bool>,
    expected_updated_at: Option<String>,
    force_overwrite: Option<bool>,
) -> Result<design_repo::DesignDocumentSummaryDto, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::save_design_document_checked(
        &mut conn,
        document,
        overwrite_same_name.unwrap_or(false),
        expected_updated_at.as_deref(),
        force_overwrite.unwrap_or(false),
    )
}

#[tauri::command]
fn delete_design_document_v2(state: State<'_, AppState>, document_id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::delete_design_document(&conn, &document_id)
}

#[tauri::command]
fn upsert_design_target_zone(
    state: State<'_, AppState>,
    document_id: String,
    zone: design_repo::DesignTargetZoneDto,
) -> Result<design_repo::DesignTargetZoneDto, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::upsert_design_target_zone(&mut conn, &document_id, zone)
}

#[tauri::command]
fn delete_design_target_zone(
    state: State<'_, AppState>,
    document_id: String,
    zone_id: String,
) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::delete_design_target_zone(&mut conn, &document_id, &zone_id)
}

#[tauri::command]
fn update_design_card_display_config(
    state: State<'_, AppState>,
    document_id: String,
    config: design_repo::CardDisplayConfigDto,
) -> Result<String, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::update_card_display_config(&mut conn, &document_id, config)
}

#[tauri::command]
fn upsert_person_layout_override(
    state: State<'_, AppState>,
    document_id: String,
    person_id: String,
    layout_override: design_repo::LayoutOverrideDto,
    auto_pin_on_change: Option<bool>,
) -> Result<design_repo::PersonDesignRuleDto, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::upsert_person_layout_override(
        &mut conn,
        &document_id,
        &person_id,
        layout_override,
        auto_pin_on_change.unwrap_or(true),
    )
}

#[tauri::command]
fn update_design_placement_settings(
    state: State<'_, AppState>,
    document_id: String,
    settings: design_repo::PlacementSettingsDto,
) -> Result<String, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::update_placement_settings(&mut conn, &document_id, settings)
}

#[tauri::command]
fn upsert_subtree_mount_override(
    state: State<'_, AppState>,
    parent_document_id: String,
    anchor_person_id: String,
    layout_override: design_repo::LayoutOverrideDto,
    target_zone_id: Option<String>,
    detach_from_level_bands: Option<bool>,
    auto_pin_on_change: Option<bool>,
) -> Result<design_repo::SubtreeMountRuleDto, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::upsert_subtree_mount_override(
        &mut conn,
        &parent_document_id,
        &anchor_person_id,
        layout_override,
        target_zone_id,
        detach_from_level_bands,
        auto_pin_on_change.unwrap_or(true),
    )
}

#[tauri::command]
fn upsert_group_layout_override(
    state: State<'_, AppState>,
    document_id: String,
    group_key: String,
    layout_override: design_repo::LayoutOverrideDto,
    auto_pin_on_change: Option<bool>,
) -> Result<design_repo::GroupDesignRuleDto, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::upsert_group_layout_override(
        &mut conn,
        &document_id,
        &group_key,
        layout_override,
        auto_pin_on_change.unwrap_or(true),
    )
}

#[tauri::command]
async fn solve_design_layout(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request: design_solver::DesignSolveRequest,
) -> Result<design_solver::DesignSolveResult, String> {
    let (bundle, persons) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let bundle = design_repo::load_design_tree_bundle(&conn, &request.document_id)?;
        let persons = get_all_persons_internal(&conn)?;
        (bundle, persons)
    };

    let doc_id_for_solve = request.document_id.clone();
    let app_for_solve = app.clone();
    let mut solved = tauri::async_runtime::spawn_blocking(move || {
        design_solver::solve_design_bundle_in_memory(bundle, &persons, &request, |progress| {
            let _ = app_for_solve.emit("design-solver-progress", progress);
        })
    })
    .await
    .map_err(|e| format!("Solver-Task fehlgeschlagen: {}", e))??;

    {
        let mut conn = state.db.lock().map_err(|e| e.to_string())?;
        design_solver::persist_solved_bundle(&mut conn, &solved.bundle)?;
        solved.bundle = design_repo::load_design_tree_bundle(&conn, &doc_id_for_solve)?;
    }

    Ok(solved)
}

#[tauri::command]
fn upsert_edge_waypoint(
    state: State<'_, AppState>,
    document_id: String,
    waypoint: design_repo::EdgeWaypointRuleDto,
) -> Result<design_repo::EdgeWaypointRuleDto, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::upsert_edge_waypoint(&mut conn, &document_id, waypoint)
}

#[tauri::command]
fn delete_edge_waypoint(
    state: State<'_, AppState>,
    document_id: String,
    edge_key: String,
) -> Result<(), String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::delete_edge_waypoint(&mut conn, &document_id, &edge_key)
}

#[tauri::command]
async fn route_design_edges_global(
    request: design_router::GlobalRoutingRequest,
) -> Result<design_router::GlobalRoutingResult, String> {
    tauri::async_runtime::spawn_blocking(move || design_router::route_global_edges(&request))
        .await
        .map_err(|e| format!("Globales Routing fehlgeschlagen: {}", e))
}

#[tauri::command]
fn resolve_review_flag(
    state: State<'_, AppState>,
    document_id: String,
    person_ids: Vec<String>,
    mark_resolved: Option<bool>,
    reason: Option<String>,
) -> Result<usize, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::resolve_review_flag(
        &mut conn,
        &document_id,
        &person_ids,
        mark_resolved.unwrap_or(true),
        reason.as_deref(),
    )
}

#[tauri::command]
fn upload_design_media_asset(
    state: State<'_, AppState>,
    file_name: String,
    data_url: String,
    width: i32,
    height: i32,
) -> Result<design_repo::MediaAssetMetaDto, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::store_media_asset_from_data_url(&conn, &file_name, &data_url, width, height)
}

#[tauri::command]
fn get_design_media_asset(
    state: State<'_, AppState>,
    asset_id: String,
) -> Result<Option<MediaAssetPayloadDto>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    match design_repo::get_media_asset_data_url(&conn, &asset_id)? {
        Some((meta, data_url)) => Ok(Some(MediaAssetPayloadDto { meta, data_url })),
        None => Ok(None),
    }
}

#[tauri::command]
fn build_design_ai_envelope(
    state: State<'_, AppState>,
    request: design_ai_bridge::BuildAiEnvelopeRequest,
) -> Result<design_ai_bridge::LgAiEnvelopeV1, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    design_ai_bridge::build_design_ai_envelope(&conn, &request)
}

#[tauri::command]
fn preview_design_ai_import(
    state: State<'_, AppState>,
    request: design_ai_bridge::AiImportRequest,
) -> Result<design_ai_bridge::AiImportValidationReport, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    design_ai_bridge::preview_design_ai_import(&conn, &request)
}

#[tauri::command]
fn apply_design_ai_import(
    state: State<'_, AppState>,
    request: design_ai_bridge::AiImportRequest,
) -> Result<design_ai_bridge::AiImportApplyResult, String> {
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    design_ai_bridge::apply_design_ai_import(&mut conn, &request)
}

#[tauri::command]
fn reset_design_ai_tokens(
    state: State<'_, AppState>,
    document_id: String,
) -> Result<usize, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    design_ai_bridge::reset_document_tokens(&conn, &document_id)
}

fn local_ai_pull_cancel_flag() -> std::sync::Arc<std::sync::atomic::AtomicBool> {
    static FLAG: std::sync::OnceLock<std::sync::Arc<std::sync::atomic::AtomicBool>> =
        std::sync::OnceLock::new();
    FLAG.get_or_init(|| std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)))
        .clone()
}

#[tauri::command]
async fn detect_local_ai_hardware() -> Result<design_ai_local::LocalAiHardwareReport, String> {
    tauri::async_runtime::spawn_blocking(design_ai_local::detect_local_ai_hardware)
        .await
        .map_err(|e| format!("Hardware-Erkennung fehlgeschlagen: {}", e))
}

#[tauri::command]
async fn check_local_ai_engine(
    endpoint_url: Option<String>,
) -> Result<design_ai_local::LocalAiEngineStatus, String> {
    let ep = endpoint_url
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| design_ai_local::DEFAULT_OLLAMA_ENDPOINT.to_string());
    design_ai_local::check_local_ai_engine(&ep).await
}

#[tauri::command]
async fn install_or_start_local_ai_engine(action: String) -> Result<String, String> {
    design_ai_local::install_or_start_local_ai_engine(&action).await
}

#[tauri::command]
async fn pull_local_ai_model(
    app: tauri::AppHandle,
    endpoint_url: Option<String>,
    model_id: String,
) -> Result<String, String> {
    let ep = endpoint_url
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| design_ai_local::DEFAULT_OLLAMA_ENDPOINT.to_string());
    let flag = local_ai_pull_cancel_flag();
    design_ai_local::pull_local_ai_model(&ep, &model_id, flag, move |payload| {
        let _ = app.emit("local-ai-pull-progress", payload);
    })
    .await
}

#[tauri::command]
fn cancel_local_ai_pull() -> Result<(), String> {
    local_ai_pull_cancel_flag().store(true, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
async fn delete_local_ai_model(
    endpoint_url: Option<String>,
    model_id: String,
) -> Result<String, String> {
    let ep = endpoint_url
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| design_ai_local::DEFAULT_OLLAMA_ENDPOINT.to_string());
    design_ai_local::delete_local_ai_model(&ep, &model_id).await
}

#[tauri::command]
async fn run_local_ai_layout_pass(
    state: State<'_, AppState>,
    request: design_ai_local::LocalAiLayoutRunRequest,
) -> Result<design_ai_local::LocalAiLayoutRunResult, String> {
    let envelope = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        design_ai_bridge::build_design_ai_envelope(&conn, &request.export_request)?
    };

    let preview_fn = |check_req: &design_ai_bridge::AiImportRequest| {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        design_ai_bridge::preview_design_ai_import(&conn, check_req)
    };
    let apply_fn = |_env: design_ai_bridge::LgAiEnvelopeV1,
                    import_req: design_ai_bridge::AiImportRequest| {
        let mut conn = state.db.lock().map_err(|e| e.to_string())?;
        design_ai_bridge::apply_design_ai_import(&mut conn, &import_req)
    };

    design_ai_local::run_local_ai_layout_pass(apply_fn, preview_fn, envelope, &request).await
}

#[tauri::command]
fn export_encrypted_project(
    state: State<'_, AppState>,
    file_path: String,
    password: String,
) -> Result<String, String> {
    let target_path = validate_user_file_path(&file_path, &["lgproj"])?;
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    design_repo::export_encrypted_project(&conn, target_path, &password)?;
    Ok(target_path.to_string_lossy().into_owned())
}

#[tauri::command]
fn import_encrypted_project(
    state: State<'_, AppState>,
    file_path: String,
    target_tree_name: String,
    password: String,
) -> Result<String, String> {
    let src_path = validate_user_file_path(&file_path, &["lgproj"])?;
    let valid_name = validate_tree_name(&target_tree_name)?.to_string();
    let db_bytes = design_repo::decrypt_project_to_temp_db(src_path, &password)?;

    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let final_db_path = app_dir.join(format!("{}.db", valid_name));
    if final_db_path.exists() {
        return Err(format!(
            "Ein Stammbaum mit dem Namen '{}' existiert bereits.",
            valid_name
        ));
    }

    let tmp_path = app_dir.join(format!(
        ".import_{}_{}.tmp",
        valid_name,
        uuid::Uuid::new_v4().simple()
    ));
    fs::write(&tmp_path, &db_bytes).map_err(|e| format!("Fehler beim Schreiben: {}", e))?;

    let test_conn = match db::init_database(&tmp_path) {
        Ok(c) => c,
        Err(e) => {
            let _ = remove_file_with_retry(&tmp_path);
            let _ = remove_db_sidecars(&tmp_path);
            return Err(format!("Ungültige importierte Datenbank: {}", e));
        }
    };
    drop(test_conn);
    let _ = db::prepare_db_for_transfer(&tmp_path);
    let _ = remove_db_sidecars(&tmp_path);

    if db::is_network_path(&final_db_path) || fs::rename(&tmp_path, &final_db_path).is_err() {
        fs::copy(&tmp_path, &final_db_path).map_err(|e| {
            let _ = remove_file_with_retry(&tmp_path);
            let _ = remove_db_sidecars(&tmp_path);
            format!("Konnte Zieldatei nicht anlegen: {}", e)
        })?;
        let _ = remove_file_with_retry(&tmp_path);
    }

    let new_conn = db::init_database(&final_db_path).map_err(|e| e.to_string())?;
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    *conn = new_conn;
    let mut active = state.active_tree.lock().map_err(|e| e.to_string())?;
    *active = valid_name.clone();
    persist_last_active_tree(&state.default_app_dir, Some(&valid_name));

    Ok(valid_name)
}

#[tauri::command]
fn save_latex_template(
    state: State<'_, AppState>,
    name: String,
    created_at: String,
    config_data: String,
    overwrite_id: Option<String>,
) -> Result<LatexTemplateEntry, String> {
    let trimmed_name = name.trim().to_string();
    if trimmed_name.is_empty() {
        return Err("Vorlagenname darf nicht leer sein.".into());
    }
    let conn = state.db.lock().map_err(|e| e.to_string())?;

    if let Some(oid) = overwrite_id.filter(|s| !s.is_empty()) {
        conn.execute(
            "UPDATE latex_export_templates SET name = ?1, created_at = ?2, config_data = ?3 WHERE id = ?4",
            [&trimmed_name, &created_at, &config_data, &oid],
        )
        .map_err(|e| e.to_string())?;
        return Ok(LatexTemplateEntry {
            id: oid,
            name: trimmed_name,
            created_at,
            config_data,
        });
    }

    let existing_id: Option<String> = conn
        .query_row(
            "SELECT id FROM latex_export_templates WHERE name = ?1 LIMIT 1",
            [&trimmed_name],
            |r| r.get(0),
        )
        .ok();

    if let Some(eid) = existing_id {
        conn.execute(
            "UPDATE latex_export_templates SET created_at = ?1, config_data = ?2 WHERE id = ?3",
            [&created_at, &config_data, &eid],
        )
        .map_err(|e| e.to_string())?;
        return Ok(LatexTemplateEntry {
            id: eid,
            name: trimmed_name,
            created_at,
            config_data,
        });
    }

    let id = uuid::Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO latex_export_templates (id, name, created_at, config_data) VALUES (?1, ?2, ?3, ?4)",
        [&id, &trimmed_name, &created_at, &config_data],
    )
    .map_err(|e| e.to_string())?;
    Ok(LatexTemplateEntry {
        id,
        name: trimmed_name,
        created_at,
        config_data,
    })
}

#[tauri::command]
fn get_latex_templates(state: State<'_, AppState>) -> Result<Vec<LatexTemplateEntry>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, created_at, config_data FROM latex_export_templates ORDER BY created_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(LatexTemplateEntry {
                id: r.get(0)?,
                name: r.get(1)?,
                created_at: r.get(2)?,
                config_data: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_latex_template(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM latex_export_templates WHERE id = ?1", [&id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn get_latex_book_config_from_conn(
    conn: &Connection,
    root_person_id: &str,
) -> Result<Option<LatexBookConfigDto>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT root_person_id, selected_branch_ids_json, excluded_branch_ids_json, \
             branches_migrated, lineage_policy, template_id, \
             template_config_json, max_generations, include_ancestors_block, export_locale, \
             book_title, book_subtitle, updated_at \
             FROM latex_book_configs WHERE root_person_id = ?1 LIMIT 1",
        )
        .map_err(|e| e.to_string())?;
    let mut rows = stmt
        .query_map([root_person_id], |r| {
            let migrated: i64 = r.get(3)?;
            let inc_anc: i64 = r.get(8)?;
            Ok(LatexBookConfigDto {
                root_person_id: r.get(0)?,
                selected_branch_ids_json: r.get(1)?,
                excluded_branch_ids_json: r.get(2)?,
                branches_migrated: migrated != 0,
                lineage_policy: r.get(4)?,
                template_id: r.get(5)?,
                template_config_json: r.get(6)?,
                max_generations: r.get(7)?,
                include_ancestors_block: inc_anc != 0,
                export_locale: r.get(9)?,
                book_title: r.get(10)?,
                book_subtitle: r.get(11)?,
                updated_at: r.get(12)?,
            })
        })
        .map_err(|e| e.to_string())?;

    if let Some(row) = rows.next() {
        return row.map(Some).map_err(|e| e.to_string());
    }
    Ok(None)
}

fn save_latex_book_config_to_conn(
    conn: &Connection,
    config: &LatexBookConfigDto,
) -> Result<LatexBookConfigDto, String> {
    let root_id = config.root_person_id.trim();
    if root_id.is_empty() {
        return Err("root_person_id darf nicht leer sein.".into());
    }
    let inc_anc: i64 = if config.include_ancestors_block { 1 } else { 0 };
    let migrated_flag: i64 = if config.branches_migrated { 1 } else { 0 };
    conn.execute(
        "INSERT INTO latex_book_configs (
            root_person_id, selected_branch_ids_json, excluded_branch_ids_json, branches_migrated,
            lineage_policy, template_id, template_config_json, max_generations,
            include_ancestors_block, export_locale, book_title, book_subtitle, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
        ON CONFLICT(root_person_id) DO UPDATE SET
            selected_branch_ids_json = excluded.selected_branch_ids_json,
            excluded_branch_ids_json = excluded.excluded_branch_ids_json,
            branches_migrated = excluded.branches_migrated,
            lineage_policy = excluded.lineage_policy,
            template_id = excluded.template_id,
            template_config_json = excluded.template_config_json,
            max_generations = excluded.max_generations,
            include_ancestors_block = excluded.include_ancestors_block,
            export_locale = excluded.export_locale,
            book_title = excluded.book_title,
            book_subtitle = excluded.book_subtitle,
            updated_at = excluded.updated_at",
        rusqlite::params![
            root_id,
            config.selected_branch_ids_json,
            config.excluded_branch_ids_json,
            migrated_flag,
            config.lineage_policy,
            config.template_id,
            config.template_config_json,
            config.max_generations.clamp(1, 50),
            inc_anc,
            config.export_locale,
            config.book_title,
            config.book_subtitle,
            config.updated_at,
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(config.clone())
}

#[tauri::command]
fn get_latex_book_config(
    state: State<'_, AppState>,
    root_person_id: String,
) -> Result<Option<LatexBookConfigDto>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    get_latex_book_config_from_conn(&conn, root_person_id.trim())
}

#[tauri::command]
fn save_latex_book_config(
    state: State<'_, AppState>,
    config: LatexBookConfigDto,
) -> Result<LatexBookConfigDto, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    save_latex_book_config_to_conn(&conn, &config)
}

#[tauri::command]
async fn save_design_file(file_path: String, content: String) -> Result<(), String> {
    validate_user_file_path(&file_path, &["json", "svg", "html", "htm", "tex", "md", "lgview"])?;
    tauri::async_runtime::spawn_blocking(move || {
        fs::write(&file_path, content).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

fn validate_latex_relative_subpath(rel_path: &str) -> Result<PathBuf, String> {
    let trimmed = rel_path.trim();
    if trimmed.is_empty()
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.contains('\0')
        || trimmed.starts_with('/')
    {
        return Err(format!("Ungültiger relativer Dateipfad '{}'.", rel_path));
    }

    let mut clean = PathBuf::new();
    for seg in trimmed.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return Err(format!("Ungültiges Pfadsegment in '{}'.", rel_path));
        }
        clean.push(seg);
    }

    let ext_ok = clean
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("tex"))
        .unwrap_or(false);
    if !ext_ok {
        return Err(format!("Nur .tex-Dateien sind erlaubt ('{}').", rel_path));
    }

    Ok(clean)
}

/// Strikte Pfadprüfung für den Alltags-Sync: erlaubt ausschließlich .tex-Dateien unterhalb von `export/`.
fn validate_latex_export_subpath(rel_path: &str) -> Result<PathBuf, String> {
    let trimmed = rel_path.trim();
    let clean = validate_latex_relative_subpath(trimmed)?;
    let segments: Vec<&str> = trimmed.split('/').collect();
    if segments.len() < 2 || segments[0] != "export" {
        return Err(format!(
            "Alltags-Sync darf nur Dateien unter 'export/' schreiben ('{}').",
            rel_path
        ));
    }
    Ok(clean)
}

/// Strikte Pfadprüfung für optionale Intro-Fragmente: erlaubt ausschließlich `texte/intros/intro_*.tex`.
fn validate_latex_intro_subpath(rel_path: &str) -> Result<PathBuf, String> {
    let trimmed = rel_path.trim();
    let clean = validate_latex_relative_subpath(trimmed)?;
    let segments: Vec<&str> = trimmed.split('/').collect();
    if segments.len() != 3
        || segments[0] != "texte"
        || segments[1] != "intros"
        || !segments[2].starts_with("intro_")
    {
        return Err(format!(
            "Intro-Dateien müssen unter 'texte/intros/intro_*.tex' liegen ('{}').",
            rel_path
        ));
    }
    Ok(clean)
}

fn extract_latex_intro_anchor(path: &Path) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    let reader = std::io::BufReader::new(file);
    for line in std::io::BufRead::lines(reader).take(8).flatten() {
        let trimmed = line.trim_start_matches('\u{FEFF}').trim();
        if trimmed.is_empty() {
            continue;
        }
        if !trimmed.starts_with('%') {
            break;
        }
        let after_pct = trimmed[1..].trim_start();
        if let Some(rest) = after_pct.strip_prefix("lg-anchor:") {
            let anchor = rest.trim();
            if !anchor.is_empty() {
                return Some(anchor.to_string());
            }
        }
    }
    None
}

fn validate_latex_master_filename(file_name: Option<&str>) -> Result<String, String> {
    let trimmed = file_name.map(str::trim).unwrap_or("");
    if trimmed.is_empty() {
        return Ok("main.tex".to_string());
    }
    if trimmed.contains('\0')
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.contains("..")
        || trimmed.starts_with('.')
    {
        return Err(format!(
            "Ungültiger Master-Dateiname '{}': Nur ein einfacher Dateiname ohne Unterordner ist erlaubt.",
            trimmed
        ));
    }

    let p = Path::new(trimmed);
    let ext_ok = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("tex"))
        .unwrap_or(false);
    let stem_ok = p
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    if !ext_ok || !stem_ok {
        return Err(format!(
            "Nur .tex-Dateien mit gültigem Namen sind erlaubt ('{}').",
            trimmed
        ));
    }

    Ok(trimmed.to_string())
}

fn strip_latex_line_comment(line: &str) -> &str {
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '%' {
            return &line[..idx];
        }
    }
    line
}

fn is_latex_master_file_candidate(path: &Path) -> bool {
    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return false,
    };
    let reader = std::io::BufReader::new(file);
    let mut in_header = true;
    let mut header_comment_lines = 0usize;

    for (idx, line) in std::io::BufRead::lines(reader).take(2000).flatten().enumerate() {
        let line_clean = if idx == 0 {
            line.trim_start_matches('\u{FEFF}')
        } else {
            line.as_str()
        };
        let trimmed = line_clean.trim();

        if in_header {
            if trimmed.is_empty() {
                continue;
            }
            if let Some(rest) = trimmed.strip_prefix('%') {
                header_comment_lines += 1;
                let after_pct = rest.trim_start();
                if after_pct == "lg-master"
                    || after_pct.starts_with("lg-master ")
                    || after_pct.starts_with("lg-master:")
                    || after_pct.starts_with("lg-master\t")
                {
                    return true;
                }
                if header_comment_lines >= 20 {
                    in_header = false;
                }
                continue;
            }
            in_header = false;
        }

        let active = strip_latex_line_comment(line_clean);
        if active.contains("\\input{export/stammfolge}")
            || active.contains("\\input{export/stammfolge.tex}")
        {
            return true;
        }
    }
    false
}

fn detect_latex_master_files(dir: &Path) -> Vec<String> {
    if !dir.exists() || !dir.is_dir() {
        return Vec::new();
    }

    let mut has_exact_main = false;
    let mut secondary_matches = Vec::new();

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let ext_ok = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("tex"))
                .unwrap_or(false);
            if !ext_ok {
                continue;
            }

            if name == "main.tex" {
                has_exact_main = true;
            } else if is_latex_master_file_candidate(&path) {
                secondary_matches.push(name);
            }
        }
    }

    secondary_matches.sort();
    let mut detected = Vec::new();
    if has_exact_main {
        detected.push("main.tex".to_string());
    }
    detected.extend(secondary_matches);
    detected
}

fn inspect_latex_book_directory_impl(
    dir: &Path,
    expected_files: Vec<LatexBookFileCheckRequest>,
) -> Result<LatexDirectoryInspectionDto, String> {
    let dir_exists = dir.exists() && dir.is_dir();
    let detected_master_files = if dir_exists {
        detect_latex_master_files(dir)
    } else {
        Vec::new()
    };
    let master_tex_name = detected_master_files.first().cloned();
    let main_tex_exists = !detected_master_files.is_empty();
    let (is_writable, error) = match probe_writable_without_creating(dir) {
        Ok(()) => (true, None),
        Err(err) => (false, Some(err)),
    };

    let mut expected_set: HashSet<String> = HashSet::with_capacity(expected_files.len());
    let mut files = Vec::with_capacity(expected_files.len());

    for req in expected_files {
        let fname = req.file_name.trim().to_string();
        let rel = validate_latex_export_subpath(&fname)?;
        expected_set.insert(fname.clone());
        let exists = dir_exists && dir.join(&rel).exists();
        let action = if exists {
            "update".to_string()
        } else {
            "create".to_string()
        };
        files.push(LatexBookFileStatusDto {
            file_name: fname,
            role: req.role,
            exists,
            action,
        });
    }

    // Verwaiste stamm_*.tex unter export/stammbaum/ erkennen
    let mut obsolete_files = Vec::new();
    let stammbaum_dir = dir.join("export").join("stammbaum");
    if dir_exists && stammbaum_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&stammbaum_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(name) = entry.file_name().to_str() {
                        if name.starts_with("stamm_") && name.ends_with(".tex") {
                            let rel_str = format!("export/stammbaum/{}", name);
                            if !expected_set.contains(&rel_str) {
                                obsolete_files.push(rel_str.clone());
                                files.push(LatexBookFileStatusDto {
                                    file_name: rel_str,
                                    role: "data".to_string(),
                                    exists: true,
                                    action: "delete".to_string(),
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    obsolete_files.sort();

    // Bestehende Intro-Fragmente unter texte/intros/ scannen (inkl. % lg-anchor-Header)
    let mut existing_intro_files = Vec::new();
    let mut existing_intro_anchors = Vec::new();
    let intros_dir = dir.join("texte").join("intros");
    if dir_exists && intros_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&intros_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(name) = entry.file_name().to_str() {
                        if name.starts_with("intro_") && name.ends_with(".tex") {
                            let rel = format!("texte/intros/{}", name);
                            if let Some(anchor_person_id) = extract_latex_intro_anchor(&path) {
                                existing_intro_anchors.push(LatexIntroAnchorDto {
                                    rel_path: rel.clone(),
                                    anchor_person_id,
                                });
                            }
                            existing_intro_files.push(rel);
                        }
                    }
                }
            }
        }
    }
    existing_intro_files.sort();
    existing_intro_anchors.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));

    Ok(LatexDirectoryInspectionDto {
        dir_path: dir.to_string_lossy().into_owned(),
        dir_exists,
        is_writable,
        main_tex_exists,
        master_tex_name,
        detected_master_files,
        files,
        obsolete_files,
        existing_intro_files,
        existing_intro_anchors,
        error,
    })
}

fn sync_latex_export_directory_impl(
    dir: &Path,
    files: Vec<LatexExportFilePayload>,
    prune_obsolete_stamm_files: bool,
) -> Result<LatexDirectorySyncResultDto, String> {
    if files.is_empty() {
        return Err("Keine Exportdateien übergeben.".into());
    }
    for item in &files {
        validate_latex_export_subpath(&item.file_name)?;
    }

    verify_directory_writable(dir)?;

    let mut expected_set: HashSet<String> = HashSet::with_capacity(files.len());
    let mut written_files = Vec::with_capacity(files.len());

    for item in files {
        let fname = item.file_name.trim().to_string();
        let rel = validate_latex_export_subpath(&fname)?;
        expected_set.insert(fname);
        let target = dir.join(&rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                format!("Konnte Unterverzeichnis '{}' nicht anlegen: {}", parent.display(), e)
            })?;
        }
        fs::write(&target, item.content).map_err(|e| {
            format!("Konnte Datei '{}' nicht schreiben: {}", target.display(), e)
        })?;
        written_files.push(target.to_string_lossy().into_owned());
    }

    let mut deleted_files = Vec::new();
    if prune_obsolete_stamm_files {
        let stammbaum_dir = dir.join("export").join("stammbaum");
        if stammbaum_dir.is_dir() {
            if let Ok(entries) = fs::read_dir(&stammbaum_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        if let Some(name) = entry.file_name().to_str() {
                            if name.starts_with("stamm_") && name.ends_with(".tex") {
                                let rel_str = format!("export/stammbaum/{}", name);
                                if !expected_set.contains(&rel_str) {
                                    fs::remove_file(&path).map_err(|e| {
                                        format!(
                                            "Konnte veraltete Datei '{}' nicht entfernen: {}",
                                            path.display(),
                                            e
                                        )
                                    })?;
                                    deleted_files.push(rel_str);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    deleted_files.sort();

    Ok(LatexDirectorySyncResultDto {
        written_files,
        deleted_files,
        skipped_protected_files: Vec::new(),
    })
}

fn init_latex_starter_project_impl(
    dir: &Path,
    main_tex_content: &str,
    overwrite_main: bool,
    master_file_name: Option<&str>,
) -> Result<LatexStarterProjectResultDto, String> {
    verify_directory_writable(dir)?;
    let target_name = validate_latex_master_filename(master_file_name)?;

    let main_path = dir.join(&target_name);
    if main_path.exists() && !overwrite_main {
        return Err(format!(
            "'{}' existiert bereits im Zielordner. Aktiviere die Überschreib-Option, um sie neu anzulegen.",
            target_name
        ));
    }

    let mut created_dirs = Vec::new();
    for rel_dir in ["export/stammbaum", "texte/intros"] {
        let full = dir.join(rel_dir);
        if !full.exists() {
            fs::create_dir_all(&full).map_err(|e| {
                format!("Konnte Ordner '{}' nicht anlegen: {}", full.display(), e)
            })?;
            created_dirs.push(rel_dir.to_string());
        }
    }

    fs::write(&main_path, main_tex_content).map_err(|e| {
        format!("Konnte '{}' nicht schreiben: {}", target_name, e)
    })?;

    Ok(LatexStarterProjectResultDto {
        main_tex_path: main_path.to_string_lossy().into_owned(),
        created_main: true,
        created_dirs,
    })
}

fn ensure_latex_intro_file_impl(
    dir: &Path,
    rel_intro_path: &str,
    heading_comment: &str,
    anchor_person_id: Option<&str>,
) -> Result<LatexIntroFileResultDto, String> {
    let trimmed_rel = rel_intro_path.trim().to_string();
    let rel = validate_latex_intro_subpath(&trimmed_rel)?;
    verify_directory_writable(dir)?;

    let target = dir.join(&rel);
    let mut created = false;
    if !target.exists() {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                format!("Konnte Intro-Ordner '{}' nicht anlegen: {}", parent.display(), e)
            })?;
        }
        let anchor_line = anchor_person_id
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("% lg-anchor: {}\n", s.replace(['\r', '\n'], " ")))
            .unwrap_or_default();
        let initial_content = format!(
            "{}% Einleitungstext: {}\n% Reines Inhaltsfragment (kein \\chapter, kein \\input).\n% Text und Bilder (\\includegraphics{{...}}) einfach direkt hier schreiben.\n\n",
            anchor_line,
            heading_comment.replace(['\r', '\n'], " ")
        );
        fs::write(&target, initial_content).map_err(|e| {
            format!("Konnte Intro-Datei '{}' nicht anlegen: {}", target.display(), e)
        })?;
        created = true;
    }

    Ok(LatexIntroFileResultDto {
        file_path: target.to_string_lossy().into_owned(),
        rel_path: trimmed_rel,
        created,
    })
}

fn export_latex_one_shot_bundle_impl(
    dir: &Path,
    export_files: Vec<LatexExportFilePayload>,
    main_tex_content: &str,
) -> Result<LatexDirectorySyncResultDto, String> {
    let mut sync_res = sync_latex_export_directory_impl(dir, export_files, false)?;
    let intros_dir = dir.join("texte").join("intros");
    fs::create_dir_all(&intros_dir).map_err(|e| {
        format!("Konnte Ordner '{}' nicht anlegen: {}", intros_dir.display(), e)
    })?;

    let existing_masters = detect_latex_master_files(dir);
    if !existing_masters.is_empty() {
        sync_res.skipped_protected_files.extend(existing_masters);
    } else {
        let main_path = dir.join("main.tex");
        fs::write(&main_path, main_tex_content)
            .map_err(|e| format!("Konnte main.tex nicht schreiben: {}", e))?;
        sync_res
            .written_files
            .push(main_path.to_string_lossy().into_owned());
    }
    Ok(sync_res)
}

#[tauri::command]
async fn inspect_latex_book_directory(
    dir_path: String,
    expected_files: Vec<LatexBookFileCheckRequest>,
) -> Result<LatexDirectoryInspectionDto, String> {
    let trimmed_dir = dir_path.trim().to_string();
    if trimmed_dir.is_empty() || trimmed_dir.contains('\0') {
        return Err("Ungültiger Verzeichnispfad.".into());
    }
    for item in &expected_files {
        validate_latex_export_subpath(&item.file_name)?;
    }

    tauri::async_runtime::spawn_blocking(move || {
        let dir = PathBuf::from(&trimmed_dir);
        inspect_latex_book_directory_impl(&dir, expected_files)
    })
    .await
    .map_err(|e| format!("Hintergrund-Task fehlgeschlagen: {}", e))?
}

#[tauri::command]
async fn sync_latex_export_directory(
    dir_path: String,
    files: Vec<LatexExportFilePayload>,
    prune_obsolete_stamm_files: Option<bool>,
) -> Result<LatexDirectorySyncResultDto, String> {
    let trimmed_dir = dir_path.trim().to_string();
    if trimmed_dir.is_empty() || trimmed_dir.contains('\0') {
        return Err("Ungültiger Verzeichnispfad.".into());
    }
    let prune = prune_obsolete_stamm_files.unwrap_or(true);
    tauri::async_runtime::spawn_blocking(move || {
        let dir = PathBuf::from(&trimmed_dir);
        sync_latex_export_directory_impl(&dir, files, prune)
    })
    .await
    .map_err(|e| format!("Hintergrund-Task fehlgeschlagen: {}", e))?
}

#[tauri::command]
async fn init_latex_starter_project(
    dir_path: String,
    main_tex_content: String,
    overwrite_main: Option<bool>,
    master_file_name: Option<String>,
) -> Result<LatexStarterProjectResultDto, String> {
    let trimmed_dir = dir_path.trim().to_string();
    if trimmed_dir.is_empty() || trimmed_dir.contains('\0') {
        return Err("Ungültiger Verzeichnispfad.".into());
    }
    let overwrite = overwrite_main.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || {
        let dir = PathBuf::from(&trimmed_dir);
        init_latex_starter_project_impl(
            &dir,
            &main_tex_content,
            overwrite,
            master_file_name.as_deref(),
        )
    })
    .await
    .map_err(|e| format!("Hintergrund-Task fehlgeschlagen: {}", e))?
}

#[tauri::command]
async fn create_or_open_latex_intro_file(
    app: tauri::AppHandle,
    dir_path: String,
    rel_intro_path: String,
    heading_comment: String,
    anchor_person_id: Option<String>,
) -> Result<LatexIntroFileResultDto, String> {
    let trimmed_dir = dir_path.trim().to_string();
    if trimmed_dir.is_empty() || trimmed_dir.contains('\0') {
        return Err("Ungültiger Verzeichnispfad.".into());
    }
    let res = tauri::async_runtime::spawn_blocking(move || {
        let dir = PathBuf::from(&trimmed_dir);
        ensure_latex_intro_file_impl(
            &dir,
            &rel_intro_path,
            &heading_comment,
            anchor_person_id.as_deref(),
        )
    })
    .await
    .map_err(|e| format!("Hintergrund-Task fehlgeschlagen: {}", e))??;

    app.opener()
        .open_path(&res.file_path, None::<&str>)
        .map_err(|e| format!("Datei wurde angelegt, konnte aber nicht geöffnet werden: {}", e))?;

    Ok(res)
}

#[tauri::command]
async fn export_latex_one_shot_bundle(
    dir_path: String,
    export_files: Vec<LatexExportFilePayload>,
    main_tex_content: String,
) -> Result<LatexDirectorySyncResultDto, String> {
    let trimmed_dir = dir_path.trim().to_string();
    if trimmed_dir.is_empty() || trimmed_dir.contains('\0') {
        return Err("Ungültiger Verzeichnispfad.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let dir = PathBuf::from(&trimmed_dir);
        export_latex_one_shot_bundle_impl(&dir, export_files, &main_tex_content)
    })
    .await
    .map_err(|e| format!("Hintergrund-Task fehlgeschlagen: {}", e))?
}

#[tauri::command]
async fn read_design_file(file_path: String) -> Result<String, String> {
    validate_user_file_path(&file_path, &["json"])?;
    tauri::async_runtime::spawn_blocking(move || {
        fs::read_to_string(&file_path).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Deserialize)]
struct WebViewerBundleFile {
    path: String,
    #[serde(default)]
    data: Option<Vec<u8>>,
    #[serde(default)]
    data_base64: Option<String>,
    #[serde(default)]
    text: Option<String>,
}

#[tauri::command]
async fn save_binary_file(file_path: String, data: Vec<u8>) -> Result<(), String> {
    validate_user_file_path(&file_path, &["png", "pdf", "jpg", "jpeg", "svg", "lgview"])?;
    tauri::async_runtime::spawn_blocking(move || {
        fs::write(&file_path, data).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn export_web_viewer_zip(
    file_path: String,
    files: Vec<WebViewerBundleFile>,
) -> Result<(), String> {
    validate_user_file_path(&file_path, &["zip"])?;
    if files.is_empty() {
        return Err("ZIP bundle contains no files.".to_string());
    }
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
        use chrono::{Datelike, Timelike};
        use std::io::Write;
        let out_file = fs::File::create(&file_path).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipWriter::new(out_file);
        let now = chrono::Local::now();
        let zip_dt = zip::DateTime::from_date_and_time(
            now.year().clamp(1980, 2107) as u16,
            now.month() as u8,
            now.day() as u8,
            now.hour() as u8,
            now.minute() as u8,
            now.second().min(59) as u8,
        )
        .unwrap_or_default();
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .last_modified_time(zip_dt);
        for f in files {
            let clean_path = f.path.replace('\\', "/");
            if clean_path.is_empty()
                || clean_path.starts_with('/')
                || clean_path.split('/').any(|seg| seg == "..")
            {
                return Err(format!("Invalid archive entry path: {}", f.path));
            }
            let payload_bytes: Vec<u8> = if let Some(text) = f.text {
                text.into_bytes()
            } else if let Some(b64) = f.data_base64 {
                B64.decode(b64.as_bytes())
                    .map_err(|e| format!("Invalid base64 payload for {}: {}", f.path, e))?
            } else if let Some(raw) = f.data {
                raw
            } else {
                return Err(format!("Missing payload for archive entry: {}", f.path));
            };
            zip.start_file(&clean_path, options)
                .map_err(|e| e.to_string())?;
            zip.write_all(&payload_bytes).map_err(|e| e.to_string())?;
        }
        zip.finish().map_err(|e| e.to_string())?;
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn create_tree_and_import(
    state: State<AppState>,
    file_path: String,
    tree_name: String,
) -> Result<usize, String> {
    let path = validate_user_file_path(&file_path, &["ged", "gedcom", "gdz"])?;
    let valid_name = validate_tree_name(&tree_name)?;
    let app_dir = state.app_dir.lock().map_err(|e| e.to_string())?.clone();
    let db_path = app_dir.join(format!("{}.db", valid_name));
    let new_conn = db::init_database(&db_path).map_err(|e| e.to_string())?;

    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    *conn = new_conn;
    let mut active = state.active_tree.lock().map_err(|e| e.to_string())?;
    *active = valid_name.to_string();
    persist_last_active_tree(&state.default_app_dir, Some(valid_name));

    let count = parser::import_gedcom(&mut conn, path)?;
    calculate_henry_codes_internal(&mut conn)?;
    Ok(count)
}

#[tauri::command]
fn stage_gedcom_for_merge(
    state: State<AppState>,
    file_path: String,
) -> Result<gedcom_import_merge::GedcomMergePlan, String> {
    let path = validate_user_file_path(&file_path, &["ged", "gedcom", "gdz"])?;
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let staged = gedcom_import_merge::parse_gedcom_in_memory(path)?;
    gedcom_import_merge::analyze_gedcom_merge(&conn, &file_path, &staged)
}

#[tauri::command]
fn apply_gedcom_merge(
    state: State<AppState>,
    resolution: gedcom_import_merge::GedcomMergeResolution,
) -> Result<gedcom_import_merge::MergeResultStats, String> {
    let path = validate_user_file_path(&resolution.file_path, &["ged", "gedcom", "gdz"])?;
    let staged = gedcom_import_merge::parse_gedcom_in_memory(path)?;
    let mut conn = state.db.lock().map_err(|e| e.to_string())?;
    gedcom_import_merge::execute_gedcom_merge(&mut conn, &staged, &resolution)
}

#[tauri::command]
fn preview_gedcom_export(
    state: State<AppState>,
    scope: gedcom_export::GedcomExportScope,
) -> Result<gedcom_export::GedcomExportPreview, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let (content, total_persons, total_families) = gedcom_export::generate_gedcom(&conn, &scope)?;

    let preview_lines: Vec<&str> = content.lines().take(60).collect();
    let preview_text = preview_lines.join("\n");

    Ok(gedcom_export::GedcomExportPreview {
        total_persons,
        total_families,
        preview_text,
        full_content: Some(content),
    })
}

#[tauri::command]
fn export_gedzip_bytes(
    state: State<AppState>,
    scope: gedcom_export::GedcomExportScope,
) -> Result<Vec<u8>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let (content, _, _) = gedcom_export::generate_gedcom(&conn, &scope)?;
    gedcom_export::build_gedzip_bytes(&content)
}

#[tauri::command]
async fn export_gedcom_to_file(
    state: State<'_, AppState>,
    file_path: String,
    scope: gedcom_export::GedcomExportScope,
) -> Result<gedcom_export::GedcomExportResult, String> {
    validate_user_file_path(&file_path, &["ged", "gdz"])?;

    let (content, total_persons, total_families) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        gedcom_export::generate_gedcom(&conn, &scope)?
    };

    let target_path = PathBuf::from(file_path.trim());
    tauri::async_runtime::spawn_blocking(move || {
        let is_gdz = target_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("gdz"));
        if is_gdz {
            let zip_bytes = gedcom_export::build_gedzip_bytes(&content)?;
            fs::write(&target_path, zip_bytes)
                .map_err(|e| format!("Fehler beim Schreiben der GEDZIP-Datei: {}", e))?;
        } else {
            fs::write(&target_path, content.as_bytes())
                .map_err(|e| format!("Fehler beim Schreiben der Datei: {}", e))?;
        }
        Ok(gedcom_export::GedcomExportResult {
            total_persons,
            total_families,
            file_path: target_path.to_string_lossy().to_string(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn preview_csv_export(
    state: State<AppState>,
    scope: gedcom_export::GedcomExportScope,
    delimiter: Option<String>,
    include_bom: Option<bool>,
) -> Result<csv_export::CsvExportPreview, String> {
    let delim_char = delimiter
        .and_then(|s| s.chars().next())
        .unwrap_or(';');
    let with_bom = include_bom.unwrap_or(true);

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let (content, total_persons) = csv_export::generate_csv(&conn, &scope, delim_char, with_bom)?;

    let preview_lines: Vec<&str> = content.lines().take(60).collect();
    let preview_text = preview_lines.join("\n");

    Ok(csv_export::CsvExportPreview {
        total_persons,
        preview_text,
        full_content: Some(content),
    })
}

#[tauri::command]
async fn export_csv_to_file(
    state: State<'_, AppState>,
    file_path: String,
    scope: gedcom_export::GedcomExportScope,
    delimiter: Option<String>,
    include_bom: Option<bool>,
) -> Result<csv_export::CsvExportResult, String> {
    validate_user_file_path(&file_path, &["csv"])?;

    let delim_char = delimiter
        .and_then(|s| s.chars().next())
        .unwrap_or(';');
    let with_bom = include_bom.unwrap_or(true);

    let (content, total_persons) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        csv_export::generate_csv(&conn, &scope, delim_char, with_bom)?
    };

    let target_path = PathBuf::from(file_path.trim());
    tauri::async_runtime::spawn_blocking(move || {
        fs::write(&target_path, content.as_bytes())
            .map_err(|e| format!("Fehler beim Schreiben der CSV-Datei: {}", e))?;
        Ok(csv_export::CsvExportResult {
            total_persons,
            file_path: target_path.to_string_lossy().to_string(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

fn check_connectivity() -> bool {
    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::Duration;

    let timeout = Duration::from_millis(1500);
    let targets = ["1.1.1.1:53", "8.8.8.8:53", "github.com:443"];
    for target in targets {
        if let Ok(mut addrs) = target.to_socket_addrs() {
            if let Some(addr) = addrs.next() {
                if TcpStream::connect_timeout(&addr, timeout).is_ok() {
                    return true;
                }
            }
        }
    }
    false
}

#[tauri::command]
async fn check_internet_connection() -> bool {
    tauri::async_runtime::spawn_blocking(check_connectivity)
        .await
        .unwrap_or(false)
}

pub fn build_user_guide_url(anchor: Option<&str>) -> String {
    let sanitized = anchor
        .map(|a| a.trim().trim_start_matches('#'))
        .filter(|a| !a.is_empty() && a.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_'));
    match sanitized {
        Some(id) => format!("index.html?view=user-guide#{}", id),
        None => "index.html?view=user-guide".to_string(),
    }
}

#[tauri::command]
async fn open_user_guide(
    app: tauri::AppHandle,
    anchor: Option<String>,
) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("user-guide") {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        if let Some(ref target) = anchor {
            let clean = target.trim().trim_start_matches('#');
            if !clean.is_empty()
                && clean
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
            {
                let _ = app.emit_to("user-guide", "user-guide:navigate", clean.to_string());
            }
        }
        return Ok(());
    }

    let url = build_user_guide_url(anchor.as_deref());
    tauri::WebviewWindowBuilder::new(
        &app,
        "user-guide",
        tauri::WebviewUrl::App(url.into()),
    )
    .title("LineageGraph – Anwenderhandbuch")
    .inner_size(1060.0, 780.0)
    .min_inner_size(640.0, 480.0)
    .resizable(true)
    .center()
    .build()
    .map_err(|e| format!("Failed to open user guide window: {e}"))?;

    Ok(())
}

#[tauri::command]
async fn analyze_research_gaps(
    state: State<'_, AppState>,
    scope: research::ResearchScope,
    settings: research::ResearchSettings,
) -> Result<Vec<research::ResearchTaskDto>, String> {
    let db = std::sync::Arc::clone(&state.db);
    let diag = std::sync::Arc::clone(&state.diagnostics);
    tauri::async_runtime::spawn_blocking(move || {
        let record = diag.is_recording();
        let t0 = std::time::Instant::now();
        let conn = db.lock().map_err(|e| e.to_string())?;
        let t_lock = t0.elapsed().as_secs_f64() * 1000.0;

        let t_load_start = std::time::Instant::now();
        let all_persons = get_all_persons_internal(&conn)?;
        let t_load = t_load_start.elapsed().as_secs_f64() * 1000.0;

        let t_algo_start = std::time::Instant::now();
        let result = research::analyze_gaps(&conn, &all_persons, &scope, &settings);
        if record {
            let t_algo = t_algo_start.elapsed().as_secs_f64() * 1000.0;
            let total = t0.elapsed().as_secs_f64() * 1000.0;
            let mut phases = HashMap::new();
            phases.insert("mutex_wait_ms".to_string(), t_lock);
            phases.insert("db_load_ms".to_string(), t_load);
            phases.insert("algo_ms".to_string(), t_algo);
            let mut meta = HashMap::new();
            meta.insert("scope_type".to_string(), scope.scope_type.clone());
            if let Ok(ref tasks) = result {
                meta.insert("tasks_out".to_string(), tasks.len().to_string());
            }
            diag.record_event(
                "rust",
                "analyze_research_gaps",
                total,
                Some(all_persons.len()),
                Some(phases),
                Some(meta),
            );
        }
        result
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn update_research_task_status(
    state: State<AppState>,
    task_id: String,
    person_id: String,
    gap_type: String,
    context_json: String,
    status: String,
    notes: Option<String>,
    priority_score: i32,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    research::upsert_task_status(
        &conn,
        &task_id,
        &person_id,
        &gap_type,
        &context_json,
        &status,
        notes.as_deref(),
        priority_score,
    )
}

#[tauri::command]
async fn get_isolated_branches(
    state: State<'_, AppState>,
    active_proband_id: Option<String>,
) -> Result<research::IsolatedBranchesResultDto, String> {
    let db = std::sync::Arc::clone(&state.db);
    let diag = std::sync::Arc::clone(&state.diagnostics);
    tauri::async_runtime::spawn_blocking(move || {
        let record = diag.is_recording();
        let t0 = std::time::Instant::now();
        let conn = db.lock().map_err(|e| e.to_string())?;
        let t_lock = t0.elapsed().as_secs_f64() * 1000.0;

        let t_load_start = std::time::Instant::now();
        let all_persons = get_all_persons_internal(&conn)?;
        let t_load = t_load_start.elapsed().as_secs_f64() * 1000.0;

        let t_algo_start = std::time::Instant::now();
        let result = research::find_isolated_branches(&conn, &all_persons, active_proband_id.as_deref());
        if record {
            let t_algo = t_algo_start.elapsed().as_secs_f64() * 1000.0;
            let total = t0.elapsed().as_secs_f64() * 1000.0;
            let mut phases = HashMap::new();
            phases.insert("mutex_wait_ms".to_string(), t_lock);
            phases.insert("db_load_ms".to_string(), t_load);
            phases.insert("algo_ms".to_string(), t_algo);
            let mut meta = HashMap::new();
            if let Ok(ref dto) = result {
                meta.insert("branches".to_string(), dto.branches.len().to_string());
                meta.insert("components".to_string(), dto.total_components.to_string());
            }
            diag.record_event(
                "rust",
                "get_isolated_branches",
                total,
                Some(all_persons.len()),
                Some(phases),
                Some(meta),
            );
        }
        result
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn update_isolated_branch_state(
    state: State<AppState>,
    anchor_person_id: String,
    member_person_ids: Vec<String>,
    status: String,
    notes: Option<String>,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    research::upsert_isolated_branch_state(
        &conn,
        &anchor_person_id,
        &member_person_ids,
        &status,
        notes.as_deref(),
    )
}

// ============================================================================
// Eingebetteter MCP-Server (Stufe 2 – manuelle Aktivierung & Zero-PII Tier 0)
// ============================================================================

#[tauri::command]
fn get_mcp_server_status(state: State<AppState>) -> Result<mcp_server::McpServerStatusDto, String> {
    let rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
    Ok(rt.status_dto())
}

#[tauri::command]
fn start_mcp_server(
    app: tauri::AppHandle,
    state: State<AppState>,
) -> Result<mcp_server::McpServerStatusDto, String> {
    let handle_design = app.clone();
    let cb: mcp_server::DesignUpdatedCallback = std::sync::Arc::new(move |doc_id: &str| {
        let _ = handle_design.emit("mcp://design-document-updated", doc_id);
    });
    let handle_staging = app.clone();
    let staging_cb: mcp_server::StagingUpdatedCallback = std::sync::Arc::new(move |count: usize| {
        let _ = handle_staging.emit("mcp://staging-updated", count);
    });
    let status = {
        let mut rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
        rt.set_staging_updated_callback(Some(staging_cb));
        rt.start(
            std::sync::Arc::clone(&state.db),
            state.default_app_dir.clone(),
            Some(cb),
        )?
    };
    let _ = app.emit("mcp://status-changed", &status);
    Ok(status)
}

#[tauri::command]
fn stop_mcp_server(
    app: tauri::AppHandle,
    state: State<AppState>,
) -> Result<mcp_server::McpServerStatusDto, String> {
    let status = {
        let mut rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
        rt.stop()
    };
    let _ = app.emit("mcp://status-changed", &status);
    Ok(status)
}

#[tauri::command]
fn emergency_stop_mcp_server(
    app: tauri::AppHandle,
    state: State<AppState>,
) -> Result<mcp_server::McpServerStatusDto, String> {
    let status = {
        let mut rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
        let mut cfg = rt.config.lock().map_err(|e| e.to_string())?;
        cfg.auto_start_on_launch = false;
        let _ = mcp_config::save_mcp_config(&state.default_app_dir, &cfg);
        drop(cfg);
        rt.stop()
    };
    let _ = app.emit("mcp://status-changed", &status);
    Ok(status)
}

#[tauri::command]
fn update_mcp_server_settings(
    app: tauri::AppHandle,
    state: State<AppState>,
    port: u16,
    auto_start_on_launch: bool,
) -> Result<mcp_server::McpServerStatusDto, String> {
    let valid_port = mcp_config::validate_mcp_port(port)?;
    let status = {
        let rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
        if rt.is_running() {
            let current_port = rt.config.lock().map_err(|e| e.to_string())?.port;
            if current_port != valid_port {
                return Err(
                    "Bitte den MCP-Server zuerst stoppen, bevor der Port geändert wird."
                        .to_string(),
                );
            }
        }
        let mut cfg = rt.config.lock().map_err(|e| e.to_string())?;
        cfg.port = valid_port;
        cfg.auto_start_on_launch = auto_start_on_launch;
        mcp_config::save_mcp_config(&state.default_app_dir, &cfg)?;
        drop(cfg);
        rt.status_dto()
    };
    let _ = app.emit("mcp://status-changed", &status);
    Ok(status)
}

#[tauri::command]
fn create_mcp_client_profile(
    app: tauri::AppHandle,
    state: State<AppState>,
    input: mcp_config::CreateMcpProfileInput,
) -> Result<mcp_config::McpProfileTokenCreatedDto, String> {
    let (created, status) = {
        let rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
        let mut cfg = rt.config.lock().map_err(|e| e.to_string())?;
        let created = mcp_config::create_profile(&mut cfg, input)?;
        mcp_config::save_mcp_config(&state.default_app_dir, &cfg)?;
        drop(cfg);
        (created, rt.status_dto())
    };
    let _ = app.emit("mcp://status-changed", &status);
    Ok(created)
}

#[tauri::command]
fn update_mcp_client_profile(
    app: tauri::AppHandle,
    state: State<AppState>,
    input: mcp_config::UpdateMcpProfileInput,
) -> Result<mcp_config::McpClientProfilePublicDto, String> {
    let (updated, status) = {
        let rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
        let mut cfg = rt.config.lock().map_err(|e| e.to_string())?;
        let updated = mcp_config::update_profile(&mut cfg, input)?;
        mcp_config::save_mcp_config(&state.default_app_dir, &cfg)?;
        drop(cfg);
        (updated, rt.status_dto())
    };
    let _ = app.emit("mcp://status-changed", &status);
    Ok(updated)
}

#[tauri::command]
fn rotate_mcp_client_profile_token(
    app: tauri::AppHandle,
    state: State<AppState>,
    profile_id: String,
) -> Result<mcp_config::McpProfileTokenCreatedDto, String> {
    let (rotated, status) = {
        let rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
        let mut cfg = rt.config.lock().map_err(|e| e.to_string())?;
        let rotated = mcp_config::rotate_profile_token(&mut cfg, &profile_id)?;
        mcp_config::save_mcp_config(&state.default_app_dir, &cfg)?;
        drop(cfg);
        (rotated, rt.status_dto())
    };
    let _ = app.emit("mcp://status-changed", &status);
    Ok(rotated)
}

#[tauri::command]
fn delete_mcp_client_profile(
    app: tauri::AppHandle,
    state: State<AppState>,
    profile_id: String,
) -> Result<mcp_server::McpServerStatusDto, String> {
    let status = {
        let mut rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
        let active_remaining = {
            let mut cfg = rt.config.lock().map_err(|e| e.to_string())?;
            mcp_config::delete_profile(&mut cfg, &profile_id)?;
            mcp_config::save_mcp_config(&state.default_app_dir, &cfg)?;
            cfg.profiles.iter().filter(|p| p.is_active).count()
        };
        if active_remaining == 0 && rt.is_running() {
            rt.stop()
        } else {
            rt.status_dto()
        }
    };
    let _ = app.emit("mcp://status-changed", &status);
    Ok(status)
}

#[tauri::command]
fn list_mcp_audit_log(
    state: State<AppState>,
    limit: Option<usize>,
) -> Result<Vec<mcp_data_layer::McpAuditEntryDto>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    mcp_data_layer::list_mcp_audit_entries(&conn, limit.or(Some(200)))
}

#[tauri::command]
fn export_mcp_audit_log(
    state: State<AppState>,
    format: String,
    limit: Option<usize>,
) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    match format.trim().to_ascii_lowercase().as_str() {
        "csv" => mcp_data_layer::export_mcp_audit_log_csv(&conn, limit),
        "json" => mcp_data_layer::export_mcp_audit_log_json(&conn, limit),
        other => Err(format!("Nicht unterstütztes Exportformat '{}'. Erlaubt: json, csv.", other)),
    }
}

#[tauri::command]
fn clear_mcp_audit_log(state: State<AppState>) -> Result<usize, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    mcp_data_layer::clear_mcp_audit_log(&conn)
}

#[tauri::command]
fn sync_design_live_metrics(
    state: State<AppState>,
    mut snapshot: mcp_server::DesignLiveMetricsSnapshot,
) -> Result<(), String> {
    let rt = state.mcp_runtime.lock().map_err(|e| e.to_string())?;
    let mut map = rt.live_metrics.lock().map_err(|e| e.to_string())?;
    snapshot.updated_at = chrono::Utc::now().to_rfc3339();
    map.insert(snapshot.document_id.clone(), snapshot);
    Ok(())
}

#[tauri::command]
fn list_ai_staging_proposals(
    state: State<AppState>,
    status: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<mcp_staging::AiStagingProposalDto>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    mcp_staging::list_proposals(&conn, status.as_deref(), None, limit)
}

#[tauri::command]
fn import_guest_patch_input(
    app: tauri::AppHandle,
    state: State<AppState>,
    raw_input: String,
) -> Result<mcp_staging::GuestPatchImportResultDto, String> {
    let (res, pending) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let res = mcp_staging::import_guest_patch_input(&conn, &raw_input)?;
        let pending = mcp_staging::count_pending_proposals(&conn).unwrap_or(0);
        (res, pending)
    };
    let _ = app.emit("mcp://staging-updated", pending);
    Ok(res)
}

#[tauri::command]
fn count_pending_ai_staging_proposals(state: State<AppState>) -> Result<usize, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    mcp_staging::count_pending_proposals(&conn)
}

#[tauri::command]
fn accept_ai_staging_proposal(
    app: tauri::AppHandle,
    state: State<AppState>,
    proposal_id: String,
) -> Result<mcp_staging::ProposalAcceptResultDto, String> {
    let (res, pending) = {
        let mut conn = state.db.lock().map_err(|e| e.to_string())?;
        let res = mcp_staging::accept_proposal(&mut conn, &proposal_id)?;
        let pending = mcp_staging::count_pending_proposals(&conn).unwrap_or(0);
        (res, pending)
    };
    let _ = app.emit("mcp://staging-updated", pending);
    Ok(res)
}

#[tauri::command]
fn reject_ai_staging_proposal(
    app: tauri::AppHandle,
    state: State<AppState>,
    proposal_id: String,
) -> Result<usize, String> {
    let pending = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let _ = mcp_staging::reject_proposal(&conn, &proposal_id)?;
        mcp_staging::count_pending_proposals(&conn).unwrap_or(0)
    };
    let _ = app.emit("mcp://staging-updated", pending);
    Ok(pending)
}

#[tauri::command]
fn get_diagnostics_status(state: State<AppState>) -> Result<diagnostics::DiagnosticsStatusDto, String> {
    let journal_mode = state
        .db
        .lock()
        .ok()
        .and_then(|conn| {
            conn.query_row("PRAGMA journal_mode;", [], |row| row.get::<_, String>(0))
                .ok()
        })
        .unwrap_or_else(|| "unknown".to_string());
    let is_net = state
        .app_dir
        .lock()
        .map(|d| db::is_network_path(&d))
        .unwrap_or(false);
    Ok(state.diagnostics.status_dto(journal_mode, is_net))
}

#[tauri::command]
fn get_diagnostics_events(state: State<AppState>) -> Vec<diagnostics::PerfEventEntry> {
    state.diagnostics.get_events()
}

#[tauri::command]
fn record_frontend_perf_event(
    state: State<AppState>,
    source: String,
    operation: String,
    duration_ms: f64,
    item_count: Option<usize>,
    phases_ms: Option<HashMap<String, f64>>,
    meta: Option<HashMap<String, String>>,
) {
    state.diagnostics.record_event(
        &source,
        &operation,
        duration_ms,
        item_count,
        phases_ms,
        meta,
    );
}

#[tauri::command]
fn set_diagnostics_paused(state: State<AppState>, paused: bool) {
    state.diagnostics.set_paused(paused);
}

#[tauri::command]
fn clear_diagnostics_events(state: State<AppState>) {
    state.diagnostics.clear_events();
}

#[tauri::command]
fn reload_diagnostics_config(state: State<AppState>) -> diagnostics::DiagnosticsConfig {
    state.diagnostics.reload_config()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let default_app_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Kein App-Verzeichnis verfügbar: {}", e))?;
            fs::create_dir_all(&default_app_dir)
                .map_err(|e| format!("App-Verzeichnis konnte nicht erstellt werden: {}", e))?;

            let storage_cfg = load_storage_config(&default_app_dir);
            let mut storage_warning: Option<String> = None;

            let active_app_dir = if let Some(custom_str) = storage_cfg
                .custom_data_dir
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let custom_path = PathBuf::from(custom_str);
                if verify_directory_writable(&custom_path).is_ok() {
                    custom_path
                } else {
                    storage_warning = Some(format!(
                        "Das konfigurierte Speicherverzeichnis '{}' ist aktuell nicht erreichbar oder nicht beschreibbar. Es wird vorübergehend das lokale Standardverzeichnis verwendet.",
                        custom_str
                    ));
                    default_app_dir.clone()
                }
            } else {
                default_app_dir.clone()
            };

            let existing_trees = list_tree_names(&active_app_dir, None);
            let preferred_tree = resolve_initial_tree_name(
                &existing_trees,
                storage_cfg.last_active_tree.as_deref(),
            );

            let (conn, initial_tree) = if let Some(selected_tree) = preferred_tree {
                let c =
                    crate::db::init_database(&active_app_dir.join(format!("{}.db", selected_tree)))
                        .map_err(|e| format!("DB Init Fehler: {}", e))?;
                (c, selected_tree)
            } else {
                let c = crate::db::init_in_memory_database()
                    .map_err(|e| format!("In-Memory DB Init Fehler: {}", e))?;
                (c, String::new())
            };

            let initial_mcp_cfg = mcp_config::load_mcp_config(&default_app_dir);
            let should_auto_start_mcp = initial_mcp_cfg.auto_start_on_launch
                && initial_mcp_cfg.profiles.iter().any(|p| p.is_active);
            let db_arc = std::sync::Arc::new(Mutex::new(conn));
            let mut mcp_runtime = mcp_server::McpServerRuntime::new(initial_mcp_cfg);
            let handle_staging = app.handle().clone();
            mcp_runtime.set_staging_updated_callback(Some(std::sync::Arc::new(move |count: usize| {
                let _ = handle_staging.emit("mcp://staging-updated", count);
            })));
            if should_auto_start_mcp {
                let handle = app.handle().clone();
                let cb: mcp_server::DesignUpdatedCallback =
                    std::sync::Arc::new(move |doc_id: &str| {
                        let _ = handle.emit("mcp://design-document-updated", doc_id);
                    });
                let _ = mcp_runtime.start(
                    std::sync::Arc::clone(&db_arc),
                    default_app_dir.clone(),
                    Some(cb),
                );
            }

            let diagnostics_state =
                std::sync::Arc::new(diagnostics::DiagnosticsState::new(default_app_dir.clone()));

            app.manage(AppState {
                db: db_arc,
                default_app_dir,
                app_dir: Mutex::new(active_app_dir),
                active_tree: Mutex::new(initial_tree),
                storage_warning: Mutex::new(storage_warning),
                instance_id: uuid::Uuid::new_v4().simple().to_string(),
                hostname: detect_hostname(),
                mcp_runtime: Mutex::new(mcp_runtime),
                diagnostics: diagnostics_state,
            });
            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            if window.label() == "main"
                && matches!(
                    event,
                    tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed
                )
            {
                if let Some(state) = window.app_handle().try_state::<AppState>() {
                    if let Ok(mut rt) = state.mcp_runtime.lock() {
                        let _ = rt.stop();
                    }
                }
                if let Some(guide_win) = window.app_handle().get_webview_window("user-guide") {
                    let _ = guide_win.close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_trees,
            get_active_tree,
            switch_tree,
            delete_tree,
            list_tree_backups,
            create_tree_backup,
            restore_tree_backup,
            delete_tree_backup,
            backup_all_databases,
            get_storage_info,
            inspect_storage_directory,
            change_storage_directory,
            open_storage_directory,
            poll_storage_sync_state,
            close_peer_session,
            get_all_persons,
            get_person_details,
            import_gedcom_file,
            update_persons_batch,
            get_next_person_id,
            update_person_parents,
            update_family_marriage,
            link_spouses,
            unlink_family,
            add_child_link,
            remove_child_link,
            add_person,
            get_root_ancestors,
            add_root_ancestor,
            update_root_ancestor_metadata,
            remove_root_ancestor,
            calculate_henry_codes_from_roots,
            list_design_documents,
            load_design_tree_bundle,
            save_design_document_v2,
            delete_design_document_v2,
            upsert_design_target_zone,
            delete_design_target_zone,
            update_design_card_display_config,
            update_design_placement_settings,
            upsert_person_layout_override,
            upsert_subtree_mount_override,
            upsert_group_layout_override,
            upsert_edge_waypoint,
            delete_edge_waypoint,
            route_design_edges_global,
            solve_design_layout,
            build_design_ai_envelope,
            preview_design_ai_import,
            apply_design_ai_import,
            reset_design_ai_tokens,
            detect_local_ai_hardware,
            check_local_ai_engine,
            install_or_start_local_ai_engine,
            pull_local_ai_model,
            cancel_local_ai_pull,
            delete_local_ai_model,
            run_local_ai_layout_pass,
            get_mcp_server_status,
            start_mcp_server,
            stop_mcp_server,
            emergency_stop_mcp_server,
            update_mcp_server_settings,
            create_mcp_client_profile,
            update_mcp_client_profile,
            rotate_mcp_client_profile_token,
            delete_mcp_client_profile,
            list_mcp_audit_log,
            export_mcp_audit_log,
            clear_mcp_audit_log,
            sync_design_live_metrics,
            list_ai_staging_proposals,
            import_guest_patch_input,
            count_pending_ai_staging_proposals,
            accept_ai_staging_proposal,
            reject_ai_staging_proposal,
            resolve_review_flag,
            upload_design_media_asset,
            get_design_media_asset,
            export_encrypted_project,
            import_encrypted_project,
            save_latex_template,
            get_latex_templates,
            delete_latex_template,
            get_latex_book_config,
            save_latex_book_config,
            get_lineage_branches,
            upsert_lineage_branch,
            delete_lineage_branch,
            bulk_create_lineage_branches,
            cleanup_orphaned_lineage_branches,
            save_design_file,
            inspect_latex_book_directory,
            sync_latex_export_directory,
            init_latex_starter_project,
            create_or_open_latex_intro_file,
            export_latex_one_shot_bundle,
            read_design_file,
            save_binary_file,
            export_web_viewer_zip,
            preview_gedcom_export,
            export_gedcom_to_file,
            export_gedzip_bytes,
            create_tree_and_import,
            stage_gedcom_for_merge,
            apply_gedcom_merge,
            preview_csv_export,
            export_csv_to_file,
            check_internet_connection,
            open_user_guide,
            analyze_research_gaps,
            update_research_task_status,
            get_isolated_branches,
            update_isolated_branch_state,
            delete_person,
            delete_persons_batch,
            merge_persons,
            get_person_events,
            update_person_restriction,
            upsert_person_event,
            delete_person_event,
            upsert_person_name,
            delete_person_name,
            upsert_person_association,
            delete_person_association,
            upsert_person_external_id,
            delete_person_external_id,
            get_diagnostics_status,
            get_diagnostics_events,
            record_frontend_perf_event,
            set_diagnostics_paused,
            clear_diagnostics_events,
            reload_diagnostics_config
        ])
        .run(tauri::generate_context!())
        .expect("Tauri Error");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_delete_tree_removes_database_and_preserves_others() {
        let temp_dir = std::env::temp_dir().join(format!(
            "test_stammbaum_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&temp_dir).unwrap();

        // 1. Zwei Bäume anlegen
        let db1_path = temp_dir.join("baum_a.db");
        let db2_path = temp_dir.join("baum_b.db");

        {
            let conn1 = db::init_database(&db1_path).unwrap();
            conn1.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', '@I1@', 'Max', 'Mustermann', 'M', '{}')", []).unwrap();
        }
        {
            let conn2 = db::init_database(&db2_path).unwrap();
            conn2.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', '@I2@', 'Erika', 'Musterfrau', 'F', '{}')", []).unwrap();
        }

        let mut active = "baum_a".to_string();
        let mut conn = db::init_database(&db1_path).unwrap();

        // 2. baum_a löschen
        let remaining =
            delete_tree_internal(&temp_dir, &mut conn, &mut active, "baum_a").unwrap();

        // 3. Prüfen: baum_a.db existiert nicht mehr
        assert!(!db1_path.exists(), "baum_a.db muss physisch gelöscht sein!");
        assert!(!temp_dir.join("baum_a.db-wal").exists());
        assert!(!temp_dir.join("baum_a.db-shm").exists());

        // 4. Prüfen: baum_b.db existiert weiterhin unberührt
        assert!(
            db2_path.exists(),
            "baum_b.db darf nicht gelöscht worden sein!"
        );
        assert_eq!(active, "baum_b");
        assert_eq!(remaining, vec!["baum_b".to_string()]);

        // 5. In conn darf jetzt nur noch Erika aus baum_b existieren
        let count_b: i64 = conn
            .query_row(
                "SELECT count(*) FROM individuals WHERE id = 'I2'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count_b, 1);
        let count_a: i64 = conn
            .query_row(
                "SELECT count(*) FROM individuals WHERE id = 'I1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count_a, 0);

        // 6. Nun auch baum_b löschen (letzter Baum)
        let remaining2 =
            delete_tree_internal(&temp_dir, &mut conn, &mut active, "baum_b").unwrap();
        assert!(!db2_path.exists(), "baum_b.db muss physisch gelöscht sein!");
        assert!(
            !temp_dir.join("stammbaum.db").exists(),
            "Es darf kein neuer leerer Stammbaum auf Disk angelegt werden!"
        );
        assert_eq!(active, "");
        assert!(
            remaining2.is_empty(),
            "Nach Löschen des letzten Baums muss die Liste der Bäume leer sein!"
        );

        // In-Memory-DB muss 0 Personen haben
        let count_fresh: i64 = conn
            .query_row("SELECT count(*) FROM individuals", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count_fresh, 0);

        // Aufräumen
        drop(conn);
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_henry_code_matrilinear_when_father_not_in_tree_and_patrilinear_when_both_in_tree() {
        let mut conn = db::init_in_memory_database().unwrap();

        // Proband I1 (Vater)
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('I1', 'I1', 'Stamm', 'Ahne', 'M', '1850', '{}')", []).unwrap();
        // Sohn I2 (11) und Tochter I3 (12)
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('I2', 'I2', 'Sohn', 'Ahne', 'M', '1880', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('I3', 'I3', 'Tochter', 'Ahne', 'F', '1882', '{}')", []).unwrap();
        // Externer Ehemann I_EXT von Tochter I3 (NICHT Teil des Stammbaums von I1!)
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('I_EXT', 'I_EXT', 'Externer', 'Mann', 'M', '1880', '{}')", []).unwrap();
        // Kind I4 von Tochter I3 und externem Mann I_EXT -> muss unter Mutter I3 als 121 weitergeführt werden!
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('I4', 'I4', 'Tochterkind', 'Mann', 'F', '1905', '{}')", []).unwrap();
        // Kind I5 von Sohn I2 -> wird 111
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('I5', 'I5', 'Sohneskind', 'Ahne', 'M', '1904', '{}')", []).unwrap();
        // Kind I6 von I5 (111, Vater im Baum) und I4 (121, Mutter im Baum) -> beide Eltern im Baum -> patrilinear unter Vater I5 als 1111!
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('I6', 'I6', 'Urenkel', 'Ahne', 'M', '1930', '{}')", []).unwrap();

        // Familien anlegen
        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES ('F1', 'F1', 'I1', NULL, 0, '{}')", []).unwrap();
        conn.execute(
            "INSERT INTO parent_child (family_id, child_id) VALUES ('F1', 'I2')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO parent_child (family_id, child_id) VALUES ('F1', 'I3')",
            [],
        )
        .unwrap();

        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES ('F2', 'F2', 'I_EXT', 'I3', 0, '{}')", []).unwrap();
        conn.execute(
            "INSERT INTO parent_child (family_id, child_id) VALUES ('F2', 'I4')",
            [],
        )
        .unwrap();

        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES ('F3', 'F3', 'I2', NULL, 0, '{}')", []).unwrap();
        conn.execute(
            "INSERT INTO parent_child (family_id, child_id) VALUES ('F3', 'I5')",
            [],
        )
        .unwrap();

        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES ('F4', 'F4', 'I5', 'I4', 0, '{}')", []).unwrap();
        conn.execute(
            "INSERT INTO parent_child (family_id, child_id) VALUES ('F4', 'I6')",
            [],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO root_ancestors (person_id, starting_code) VALUES ('I1', '1')",
            [],
        )
        .unwrap();
        calculate_henry_codes_internal(&mut conn).unwrap();

        let get_code = |pid: &str| -> Option<String> {
            conn.query_row(
                "SELECT henry_code FROM proband_henry_codes WHERE proband_id = 'I1' AND person_id = ?1",
                [pid],
                |r| r.get(0),
            )
            .ok()
        };

        assert_eq!(get_code("I1"), Some("1".to_string()));
        assert_eq!(get_code("I2"), Some("11".to_string()));
        assert_eq!(get_code("I3"), Some("12".to_string()));
        assert_eq!(get_code("I_EXT"), None);
        assert_eq!(
            get_code("I4"),
            Some("121".to_string()),
            "Kind muss unter der Mutter weitergeführt werden, da Vater nicht im Stammbaum ist"
        );
        assert_eq!(get_code("I5"), Some("111".to_string()));
        assert_eq!(
            get_code("I6"),
            Some("1111".to_string()),
            "Wenn beide Eltern im Stammbaum sind, muss die Linie patrilinear unter dem Vater weitergeführt werden"
        );
    }

    #[test]
    fn test_birth_date_sorting_of_descendants() {
        assert!(parse_birth_sort_key("10 JAN 1950") < parse_birth_sort_key("20 MAY 1950"));
        assert!(parse_birth_sort_key("05.03.1950") < parse_birth_sort_key("1950-03-12"));
        assert!(parse_birth_sort_key("1948") < parse_birth_sort_key("01 JAN 1950"));
        assert!(parse_birth_sort_key("1950") < parse_birth_sort_key(""));
    }

    #[test]
    fn test_get_next_individual_id() {
        let conn = db::init_in_memory_database().unwrap();
        // Leere DB -> I1
        assert_eq!(crate::db::get_next_individual_id(&conn).unwrap(), "I1");

        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'A', 'B', 'M', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', 'I2', 'C', 'D', 'F', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I10', 'I10', 'E', 'F', 'M', '{}')", []).unwrap();
        assert_eq!(crate::db::get_next_individual_id(&conn).unwrap(), "I11");

        // Höhere numerische ID
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I191141', 'I191141', 'G', 'H', 'M', '{}')", []).unwrap();
        assert_eq!(
            crate::db::get_next_individual_id(&conn).unwrap(),
            "I191142"
        );
    }

    #[test]
    fn test_update_persons_batch_and_traceability() {
        let mut conn = db::init_in_memory_database().unwrap();

        // 1. Zwei Personen und eine Familie anlegen
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Vater', 'Ahne', 'M', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', 'I2', 'Kind', 'Ahne', 'M', '{}')", []).unwrap();
        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES ('F1', 'F1', 'I1', NULL, 0, '{}')", []).unwrap();
        conn.execute(
            "INSERT INTO parent_child (family_id, child_id) VALUES ('F1', 'I2')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO root_ancestors (person_id, starting_code) VALUES ('I1', '1')",
            [],
        )
        .unwrap();
        calculate_henry_codes_internal(&mut conn).unwrap();

        // 2. Prüfung auf leere ID (Pflichtfeld)
        let empty_id_update = vec![PersonUpdate {
            original_id: "I1".to_string(),
            person: Person {
                id: "   ".to_string(),
                given_name: Some("Vater".to_string()),
                surname: Some("Ahne".to_string()),
                sex: Some("M".to_string()),
                ..Default::default()
            },
        }];
        let err_empty = update_persons_batch_internal(&mut conn, empty_id_update);
        assert!(err_empty.is_err());
        assert!(err_empty.unwrap_err().contains("Pflichtfeld"));

        // 3. Prüfung auf Kollision mit existierender ID (Nennung von ID und Name)
        let collision_update = vec![PersonUpdate {
            original_id: "I2".to_string(),
            person: Person {
                id: "I1".to_string(), // I1 existiert bereits (Vater Ahne)
                given_name: Some("Kind".to_string()),
                surname: Some("Ahne".to_string()),
                sex: Some("M".to_string()),
                ..Default::default()
            },
        }];
        let err_col = update_persons_batch_internal(&mut conn, collision_update);
        assert!(err_col.is_err());
        let msg = err_col.unwrap_err();
        assert!(msg.contains("I1"));
        assert!(msg.contains("Vater Ahne"));

        // 4. Erfolgreiche ID-Änderung von I1 -> I100 (inklusive Referenzen)
        let rename_update = vec![PersonUpdate {
            original_id: "I1".to_string(),
            person: Person {
                id: "I100".to_string(),
                given_name: Some("VaterNeu".to_string()),
                surname: Some("Ahne".to_string()),
                sex: Some("M".to_string()),
                ..Default::default()
            },
        }];
        update_persons_batch_internal(&mut conn, rename_update).unwrap();

        // Überprüfen: individuals hat jetzt I100 und nicht mehr I1
        let count_i1: i64 = conn
            .query_row(
                "SELECT count(*) FROM individuals WHERE id = 'I1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count_i1, 0);
        let count_i100: i64 = conn
            .query_row(
                "SELECT count(*) FROM individuals WHERE id = 'I100'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count_i100, 1);

        // Überprüfen: families.husband_id wurde auf I100 aktualisiert
        let husband: String = conn
            .query_row(
                "SELECT husband_id FROM families WHERE id = 'F1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(husband, "I100");

        // Überprüfen: root_ancestors wurde auf I100 aktualisiert
        let root_p: String = conn
            .query_row("SELECT person_id FROM root_ancestors", [], |r| r.get(0))
            .unwrap();
        assert_eq!(root_p, "I100");

        // 5. Tausch zweier IDs (Swap) im Mass Edit: I100 <-> I2
        let swap_updates = vec![
            PersonUpdate {
                original_id: "I100".to_string(),
                person: Person {
                    id: "I2".to_string(),
                    given_name: Some("VaterNeu".to_string()),
                    surname: Some("Ahne".to_string()),
                    sex: Some("M".to_string()),
                    ..Default::default()
                },
            },
            PersonUpdate {
                original_id: "I2".to_string(),
                person: Person {
                    id: "I100".to_string(),
                    given_name: Some("Kind".to_string()),
                    surname: Some("Ahne".to_string()),
                    sex: Some("M".to_string()),
                    ..Default::default()
                },
            },
        ];
        update_persons_batch_internal(&mut conn, swap_updates).unwrap();

        // Vater hat jetzt I2
        let vater_id: String = conn
            .query_row(
                "SELECT id FROM individuals WHERE given_name = 'VaterNeu'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(vater_id, "I2");
        // Kind hat jetzt I100
        let kind_id: String = conn
            .query_row(
                "SELECT id FROM individuals WHERE given_name = 'Kind'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(kind_id, "I100");
        // Familie husband ist jetzt I2, child_id ist jetzt I100
        let h: String = conn
            .query_row(
                "SELECT husband_id FROM families WHERE id = 'F1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(h, "I2");
        let c: String = conn
            .query_row(
                "SELECT child_id FROM parent_child WHERE family_id = 'F1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(c, "I100");
    }

    #[test]
    fn test_is_valid_gedcom_xref() {
        // Gültige IDs
        assert!(is_valid_gedcom_xref("I1"));
        assert!(is_valid_gedcom_xref("@I1@"));
        assert!(is_valid_gedcom_xref("191141"));
        assert!(is_valid_gedcom_xref("@191141@"));
        assert!(is_valid_gedcom_xref("INDI_1-2.3:4"));
        assert!(is_valid_gedcom_xref("@INDI_1-2.3:4@"));
        assert!(is_valid_gedcom_xref("_CUSTOM_ID"));
        assert!(is_valid_gedcom_xref("@_CUSTOM_ID@"));
        assert!(is_valid_gedcom_xref("12345678901234567890")); // Genau 20 Zeichen
        assert!(is_valid_gedcom_xref("@12345678901234567890@")); // 20 Zeichen in @

        // Ungültige IDs
        assert!(!is_valid_gedcom_xref("")); // Leer
        assert!(!is_valid_gedcom_xref("   ")); // Nur Whitespace
        assert!(!is_valid_gedcom_xref("@")); // Nur ein @
        assert!(!is_valid_gedcom_xref("@@")); // Leer in @
        assert!(!is_valid_gedcom_xref("@I1")); // Fehlendes abschließendes @
        assert!(!is_valid_gedcom_xref("I1@")); // Fehlendes führendes @
        assert!(!is_valid_gedcom_xref("#I1")); // Darf nicht mit # beginnen
        assert!(!is_valid_gedcom_xref("@#I1@")); // Darf nicht mit # beginnen
        assert!(!is_valid_gedcom_xref("-I1")); // Darf nicht mit - beginnen
        assert!(!is_valid_gedcom_xref(".I1")); // Darf nicht mit . beginnen
        assert!(!is_valid_gedcom_xref(":I1")); // Darf nicht mit : beginnen
        assert!(!is_valid_gedcom_xref("I 1")); // Leerzeichen nicht erlaubt
        assert!(!is_valid_gedcom_xref("@I 1@")); // Leerzeichen nicht erlaubt
        assert!(!is_valid_gedcom_xref("I@1")); // Internes @ nicht erlaubt
        assert!(!is_valid_gedcom_xref("I!1")); // Sonderzeichen wie ! nicht erlaubt
        assert!(!is_valid_gedcom_xref("123456789012345678901")); // 21 Zeichen (> 20)
        assert!(!is_valid_gedcom_xref("@123456789012345678901@")); // > 20 Zeichen
    }

    #[test]
    fn test_normalize_gedcom_xref() {
        assert_eq!(normalize_gedcom_xref("I1"), "I1");
        assert_eq!(normalize_gedcom_xref("@I1@"), "I1");
        assert_eq!(normalize_gedcom_xref("  @I123@  "), "I123");
        assert_eq!(normalize_gedcom_xref("  INDI_1  "), "INDI_1");
    }

    #[test]
    fn test_update_persons_batch_rejects_invalid_xref() {
        let mut conn = db::init_in_memory_database().unwrap();
        let invalid_update = vec![PersonUpdate {
            original_id: "I1".to_string(),
            person: Person {
                id: "Ungültige ID mit Leerzeichen!".to_string(),
                given_name: Some("Test".to_string()),
                surname: Some("Person".to_string()),
                sex: Some("M".to_string()),
                ..Default::default()
            },
        }];
        let res = update_persons_batch_internal(&mut conn, invalid_update);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("Ungültige XREF-ID"));
    }

    #[test]
    fn test_system_fields_chan_and_uid() {
        let mut conn = db::init_in_memory_database().unwrap();

        let gedcom_content = "0 HEAD\n\
1 SOUR TEST\n\
0 @I1@ INDI\n\
1 NAME Max /Mustermann/\n\
1 SEX M\n\
1 _UID AABBCCDD11223344\n\
1 CHAN\n\
2 DATE 10 JAN 2020\n\
3 TIME 12:00:00\n\
0 TRLR\n";

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_chan_uid.ged");
        fs::write(&test_file, gedcom_content).unwrap();
        let count = parser::import_gedcom(&mut conn, &test_file).unwrap();
        assert_eq!(count, 1);

        let json_str: String = conn
            .query_row("SELECT json_data FROM individuals WHERE id = 'I1'", [], |r| r.get(0))
            .unwrap();
        let val: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(val["_UID"]["_val"], "AABBCCDD11223344");
        assert_eq!(val["CHAN"]["DATE"], "10 JAN 2020");
        assert_eq!(val["CHAN"]["TIME"], "12:00:00");

        let updates = vec![PersonUpdate {
            original_id: "I1".to_string(),
            person: Person {
                id: "I1".to_string(),
                given_name: Some("Maximilian".to_string()),
                surname: Some("Mustermann".to_string()),
                sex: Some("M".to_string()),
                gedcom_extra: val,
                ..Default::default()
            },
        }];
        update_persons_batch_internal(&mut conn, updates).unwrap();

        let updated_json: String = conn
            .query_row("SELECT json_data FROM individuals WHERE id = 'I1'", [], |r| r.get(0))
            .unwrap();
        let updated_val: serde_json::Value = serde_json::from_str(&updated_json).unwrap();
        assert_eq!(updated_val["_UID"]["_val"], "AABBCCDD11223344");
        assert_ne!(updated_val["CHAN"]["DATE"], "10 JAN 2020");
        assert!(updated_val["CHAN"]["TIME"].is_string());

        let _ = fs::remove_file(test_file);
    }

    #[test]
    fn test_update_family_marriage() {
        let mut conn = db::init_in_memory_database().unwrap();

        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Johann', 'Bach', 'M', '{}')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', 'I2', 'Anna', 'Wülcken', 'F', '{}')",
            [],
        ).unwrap();

        conn.execute(
            "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES ('F1', 'F1', 'I1', 'I2', 0, '{}')",
            [],
        ).unwrap();

        update_family_marriage_internal(
            &mut conn,
            "F1",
            Some("03 DEC 1721".to_string()),
            None,
            false,
        ).unwrap();

        let (m_date, is_div): (Option<String>, bool) = conn.query_row(
            "SELECT marriage_date, is_divorced FROM families WHERE id = 'F1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        ).unwrap();
        assert_eq!(m_date.as_deref(), Some("03 DEC 1721"));
        assert!(!is_div);

        let h_json: String = conn.query_row("SELECT json_data FROM individuals WHERE id = 'I1'", [], |r| r.get(0)).unwrap();
        let w_json: String = conn.query_row("SELECT json_data FROM individuals WHERE id = 'I2'", [], |r| r.get(0)).unwrap();
        let h_val: serde_json::Value = serde_json::from_str(&h_json).unwrap();
        let w_val: serde_json::Value = serde_json::from_str(&w_json).unwrap();
        assert!(h_val["CHAN"]["DATE"].is_string());
        assert!(w_val["CHAN"]["DATE"].is_string());

        update_family_marriage_internal(
            &mut conn,
            "F1",
            Some("03 DEC 1721".to_string()),
            Some("10 MAY 1730".to_string()),
            true,
        ).unwrap();

        let (m_date2, d_date, is_div2): (Option<String>, Option<String>, bool) = conn.query_row(
            "SELECT marriage_date, divorce_date, is_divorced FROM families WHERE id = 'F1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        ).unwrap();
        assert_eq!(m_date2.as_deref(), Some("03 DEC 1721"));
        assert_eq!(d_date.as_deref(), Some("10 MAY 1730"));
        assert!(is_div2);
    }

    #[test]
    fn test_link_and_unlink_spouses() {
        let mut conn = db::init_in_memory_database().unwrap();

        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Friedrich', 'Schiller', 'M', '{}')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', 'I2', 'Charlotte', 'von Lengefeld', 'F', '{}')",
            [],
        ).unwrap();

        // 1. Verheiraten
        link_spouses_internal(&mut conn, "I1", "I2", false).unwrap();

        let fam_id: String = conn.query_row(
            "SELECT id FROM families WHERE husband_id = 'I1' AND wife_id = 'I2'",
            [],
            |r| r.get(0),
        ).unwrap();

        // Zweiter Versuch muss fehlschlagen
        let duplicate = link_spouses_internal(&mut conn, "I2", "I1", false);
        assert!(duplicate.is_err());

        // 2. Ehe auflösen
        unlink_family_internal(&mut conn, &fam_id).unwrap();

        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM families WHERE id = ?1",
            [&fam_id],
            |r| r.get(0),
        ).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn test_add_and_remove_child_link() {
        let mut conn = db::init_in_memory_database().unwrap();

        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('P1', 'P1', 'Vater', 'Test', 'M', '{}')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('C1', 'C1', 'Kind', 'Test', 'M', '{}')",
            [],
        ).unwrap();

        // 1. Kind zuweisen
        add_child_link_internal(&mut conn, "P1", "C1").unwrap();

        let pc_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM parent_child pc JOIN families f ON pc.family_id = f.id WHERE pc.child_id = 'C1' AND f.husband_id = 'P1'",
            [],
            |r| r.get(0),
        ).unwrap();
        assert_eq!(pc_count, 1);

        // Rekursionsprüfung: P1 kann nicht als Kind von C1 zugewiesen werden
        let rec_err = add_child_link_internal(&mut conn, "C1", "P1");
        assert!(rec_err.is_err());

        // 2. Kind entfernen
        remove_child_link_internal(&mut conn, "P1", "C1").unwrap();

        let pc_count2: i64 = conn.query_row(
            "SELECT COUNT(*) FROM parent_child pc JOIN families f ON pc.family_id = f.id WHERE pc.child_id = 'C1' AND f.husband_id = 'P1'",
            [],
            |r| r.get(0),
        ).unwrap();
        assert_eq!(pc_count2, 0);
    }

    #[test]
    fn test_load_persons_relations() {
        let conn = db::init_in_memory_database().unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('V1', 'V1', 'Vater', 'Ahne', 'M', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('M1', 'M1', 'Mutter', 'Ahne', 'F', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('K1', 'K1', 'Kind1', 'Ahne', 'M', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('K2', 'K2', 'Kind2', 'Ahne', 'F', '{}')", []).unwrap();
        
        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) VALUES ('FAM1', 'FAM1', 'V1', 'M1', 0, '{}')", []).unwrap();
        conn.execute("INSERT INTO parent_child (family_id, child_id) VALUES ('FAM1', 'K1')", []).unwrap();
        conn.execute("INSERT INTO parent_child (family_id, child_id) VALUES ('FAM1', 'K2')", []).unwrap();

        let persons = get_all_persons_internal(&conn).unwrap();
        let k1 = persons.iter().find(|p| p.id == "K1").unwrap();
        assert_eq!(k1.father_id.as_deref(), Some("V1"));
        assert_eq!(k1.mother_id.as_deref(), Some("M1"));

        let v1 = persons.iter().find(|p| p.id == "V1").unwrap();
        assert_eq!(v1.children_ids.len(), 2);
        assert!(v1.children_ids.contains(&"K1".to_string()));
        assert!(v1.children_ids.contains(&"K2".to_string()));
        assert_eq!(v1.spouses.len(), 1);
        assert_eq!(v1.spouses[0].id, "M1");
        assert_eq!(v1.spouses[0].family_id.as_deref(), Some("FAM1"));

        let m1 = persons.iter().find(|p| p.id == "M1").unwrap();
        assert_eq!(m1.children_ids.len(), 2);
        assert_eq!(m1.spouses[0].id, "V1");
        assert_eq!(m1.spouses[0].family_id.as_deref(), Some("FAM1"));
    }

    #[test]
    fn test_gedcom_export_scopes() {
        let conn = db::init_in_memory_database().unwrap();
        // GP1 + GP2 -> P1
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('GP1', 'GP1', 'Großvater', 'Ahne', 'M', '1900', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('GP2', 'GP2', 'Großmutter', 'Ahne', 'F', '1905', '{}')", []).unwrap();
        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, is_divorced, json_data) VALUES ('F1', 'F1', 'GP1', 'GP2', '1925', 0, '{}')", []).unwrap();
        
        // P1
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('P1', 'P1', 'Vater', 'Ahne', 'M', '1930', '{}')", []).unwrap();
        conn.execute("INSERT INTO parent_child (family_id, child_id) VALUES ('F1', 'P1')", []).unwrap();

        // P1 + SP1 -> C1, C2
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('SP1', 'SP1', 'Mutter', 'Ahne', 'F', '1935', '{}')", []).unwrap();
        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, is_divorced, json_data) VALUES ('F2', 'F2', 'P1', 'SP1', '1955', 0, '{}')", []).unwrap();
        
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('C1', 'C1', 'Kind1', 'Ahne', 'M', '1960', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('C2', 'C2', 'Kind2', 'Ahne', 'F', '1962', '{}')", []).unwrap();
        conn.execute("INSERT INTO parent_child (family_id, child_id) VALUES ('F2', 'C1')", []).unwrap();
        conn.execute("INSERT INTO parent_child (family_id, child_id) VALUES ('F2', 'C2')", []).unwrap();

        // Unrelated
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('U1', 'U1', 'Fremder', 'Gast', 'M', '{}')", []).unwrap();

        // 1. Scope All
        let (ged_all, n_p_all, n_f_all) = gedcom_export::generate_gedcom(&conn, &gedcom_export::GedcomExportScope::All).unwrap();
        assert_eq!(n_p_all, 7);
        assert_eq!(n_f_all, 2);
        assert!(ged_all.contains("0 HEAD"));
        assert!(ged_all.contains("0 @GP1@ INDI"));
        assert!(ged_all.contains("0 @U1@ INDI"));
        assert!(ged_all.contains("0 @F1@ FAM"));
        assert!(ged_all.contains("0 @F2@ FAM"));
        assert!(ged_all.contains("0 TRLR"));

        // 2. Scope Descendants of GP1 (with spouses)
        let (ged_desc, n_p_desc, n_f_desc) = gedcom_export::generate_gedcom(
            &conn,
            &gedcom_export::GedcomExportScope::Descendants {
                person_id: "GP1".to_string(),
                include_spouses: true,
            },
        ).unwrap();
        assert_eq!(n_p_desc, 6); // GP1, GP2, P1, SP1, C1, C2
        assert_eq!(n_f_desc, 2);
        assert!(!ged_desc.contains("@U1@"));
        assert!(ged_desc.contains("@C1@"));
        assert!(ged_desc.contains("@C2@"));

        // Scope Descendants without spouses
        let (_, n_p_desc_no_sp, _) = gedcom_export::generate_gedcom(
            &conn,
            &gedcom_export::GedcomExportScope::Descendants {
                person_id: "GP1".to_string(),
                include_spouses: false,
            },
        ).unwrap();
        assert_eq!(n_p_desc_no_sp, 4); // GP1, P1, C1, C2

        // 3. Scope Ancestors of C1
        let (ged_anc, n_p_anc, n_f_anc) = gedcom_export::generate_gedcom(
            &conn,
            &gedcom_export::GedcomExportScope::Ancestors {
                person_id: "C1".to_string(),
            },
        ).unwrap();
        assert_eq!(n_p_anc, 5); // C1, P1, SP1, GP1, GP2
        assert_eq!(n_f_anc, 2);
        assert!(!ged_anc.contains("@C2@"));
        assert!(!ged_anc.contains("@U1@"));
        assert!(ged_anc.contains("@GP1@"));

        // 4. Scope SpecificList
        let (ged_spec, n_p_spec, n_f_spec) = gedcom_export::generate_gedcom(
            &conn,
            &gedcom_export::GedcomExportScope::SpecificList {
                person_ids: vec!["P1".to_string(), "C1".to_string()],
            },
        ).unwrap();
        assert_eq!(n_p_spec, 2);
        assert_eq!(n_f_spec, 2); // F1 (P1 als Kind) und F2 (P1 als Vater mit C1 als Kind)
        assert!(ged_spec.contains("@P1@"));
        assert!(ged_spec.contains("@C1@"));
        assert!(!ged_spec.contains("@C2@"));
        assert!(!ged_spec.contains("@GP1@"));
    }

    #[test]
    fn test_gedcom7_export_compliance_and_gedzip_roundtrip() {
        let conn = db::init_in_memory_database().unwrap();
        let test_uuid = "550e8400-e29b-41d4-a716-446655440000";
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, json_data)
             VALUES ('I1', 'I1', 'Alex', 'Weber', 'X', '(Frühjahr 1920)', 'Münster', ?1)",
            [format!(
                "{{\"_UID\":{{\"_val\":\"{}\"}},\"EMAIL\":{{\"_val\":\"alex@example.com\"}},\"NOTE\":{{\"_val\":\"Zeile 1\\nZeile 2\\n@Hinweis\"}},\"_CUSTOM\":{{\"_val\":\"Wert\"}}}}",
                test_uuid
            )],
        ).unwrap();

        let (ged, count_p, count_f) =
            gedcom_export::generate_gedcom(&conn, &gedcom_export::GedcomExportScope::All).unwrap();
        assert_eq!(count_p, 1);
        assert_eq!(count_f, 0);

        // Strikte GEDCOM-7.0-Header- und Syntax-Checks
        assert!(ged.contains("1 GEDC\n2 VERS 7.0\n"));
        assert!(!ged.contains("1 CHAR "));
        assert!(!ged.contains("2 FORM LINEAGE-LINKED"));
        assert!(!ged.contains("CONC "));
        assert!(ged.contains("1 SCHMA\n2 TAG _CUSTOM "));
        assert!(ged.contains("1 SEX X\n"));
        assert!(ged.contains(&format!("1 UID {}\n", test_uuid)));
        assert!(ged.contains("2 DATE\n3 PHRASE Frühjahr 1920\n"));
        assert!(ged.contains("1 EMAIL alex@example.com\n"));
        assert!(ged.contains("1 NOTE Zeile 1\n2 CONT Zeile 2\n2 CONT @@Hinweis\n"));

        // GEDZIP (.gdz) Export & Re-Import Roundtrip
        let gdz_path = std::env::temp_dir().join("test_export_roundtrip.gdz");
        gedcom_export::export_gedcom_to_file(
            &conn,
            &gdz_path,
            &gedcom_export::GedcomExportScope::All,
        )
        .unwrap();

        let mut reimport_conn = db::init_in_memory_database().unwrap();
        let reimported = parser::import_gedcom(&mut reimport_conn, &gdz_path).unwrap();
        let _ = std::fs::remove_file(&gdz_path);
        assert_eq!(reimported, 1);

        let (sex, b_date, json_str): (String, Option<String>, String) = reimport_conn
            .query_row(
                "SELECT sex, birth_date, json_data FROM individuals WHERE id = 'I1'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(sex, "X");
        assert_eq!(b_date.as_deref(), Some("(Frühjahr 1920)"));
        let parsed_json: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(parsed_json["EMAIL"]["_val"], "alex@example.com");
        assert_eq!(parsed_json["NOTE"]["_val"], "Zeile 1\nZeile 2\n@Hinweis");
        assert_eq!(parsed_json["UID"]["_val"], test_uuid);
    }

    #[test]
    fn test_gedcom7_phase1_phase2_full_structures_roundtrip() {
        let ged = "0 HEAD\n\
1 GEDC\n\
2 VERS 7.0\n\
0 @I1@ INDI\n\
1 RESN CONFIDENTIAL, LOCKED\n\
1 NAME Maria /Weber/\n\
2 TYPE MARRIED\n\
2 NICK Mizzi\n\
1 NAME Maria /Schulte/\n\
2 TYPE MAIDEN\n\
1 SEX X\n\
1 BIRT\n\
2 DATE JULIAN 12 MAY 1550\n\
2 PLAC Münster\n\
3 MAP\n\
4 LATI N51.960665\n\
4 LONG E7.626135\n\
1 OCCU Bäckerin\n\
2 DATE 1570\n\
1 OCCU Gastwirtin\n\
2 DATE 1580\n\
1 EVEN\n\
2 TYPE Meisterbrief\n\
2 DATE 1575\n\
1 FACT O+\n\
2 TYPE Blutgruppe\n\
1 NO CHIL\n\
1 ASSO @I2@\n\
2 ROLE GODP\n\
1 EXID Q42\n\
2 TYPE https://www.wikidata.org/entity/\n\
1 NOTE <p>Wichtige <b>Notiz</b></p>\n\
2 MIME text/html\n\
2 LANG de\n\
1 FAMC @F1@\n\
2 PEDI ADOPTED\n\
2 STAT PROVEN\n\
0 @I2@ INDI\n\
1 NAME Johann /Schulte/\n\
1 SEX M\n\
0 @F1@ FAM\n\
1 HUSB @I2@\n\
1 CHIL @I1@\n\
1 MARR\n\
2 TYPE Kirchlich\n\
2 DATE 1548\n\
2 PLAC St. Lamberti\n\
0 TRLR\n";

        let in_path = std::env::temp_dir().join("test_phase12_in.ged");
        fs::write(&in_path, ged).unwrap();

        let mut conn = db::init_in_memory_database().unwrap();
        let count = parser::import_gedcom(&mut conn, &in_path).unwrap();
        let _ = fs::remove_file(&in_path);
        assert_eq!(count, 2);

        // Prüfen: Mehrfachnamen, Mehrfach-OCCU, EVEN.TYPE, FACT.TYPE, NO CHIL, ASSO, EXID, RESN, PEDI, MARR.PLAC/TYPE
        let names_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM person_names WHERE person_id = 'I1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(names_count, 2);

        let occu_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM events WHERE owner_id = 'I1' AND tag = 'OCCU'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(occu_count, 2);

        let pedi: String = conn
            .query_row("SELECT pedigree FROM parent_child WHERE family_id = 'F1' AND child_id = 'I1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(pedi, "ADOPTED");

        let (m_place, m_type): (Option<String>, Option<String>) = conn
            .query_row("SELECT marriage_place, marriage_type FROM families WHERE id = 'F1'", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!(m_place.as_deref(), Some("St. Lamberti"));
        assert_eq!(m_type.as_deref(), Some("Kirchlich"));

        // Export nach GEDCOM 7.0 & verlustfreien Inhalt prüfen
        let (exported, _, _) =
            gedcom_export::generate_gedcom(&conn, &gedcom_export::GedcomExportScope::All).unwrap();
        assert!(exported.contains("1 RESN CONFIDENTIAL, LOCKED\n"));
        assert!(exported.contains("2 TYPE MARRIED\n"));
        assert!(exported.contains("2 TYPE MAIDEN\n"));
        assert!(exported.contains("2 NICK Mizzi\n"));
        assert!(exported.contains("2 DATE JULIAN 12 MAY 1550\n"));
        assert!(exported.contains("4 LATI N51.960665\n"));
        assert!(exported.contains("1 OCCU Bäckerin\n"));
        assert!(exported.contains("1 OCCU Gastwirtin\n"));
        assert!(exported.contains("1 EVEN\n2 TYPE Meisterbrief\n"));
        assert!(exported.contains("1 FACT O+\n2 TYPE Blutgruppe\n"));
        assert!(exported.contains("1 NO CHIL\n"));
        assert!(exported.contains("1 ASSO @I2@\n2 ROLE GODP\n"));
        assert!(exported.contains("1 EXID Q42\n2 TYPE https://www.wikidata.org/entity/\n"));
        assert!(exported.contains("2 PEDI ADOPTED\n2 STAT PROVEN\n"));
        assert!(exported.contains("2 MIME text/html\n"));
    }

    #[test]
    fn test_gedcom_merge_matching_diff_and_execution() {
        let mut conn = db::init_in_memory_database().unwrap();
        // 1. Vorhandene Person in DB: I10 mit Johann Heinrich Weber, geboren 1850 in Münster
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, json_data) 
             VALUES ('I10', 'I10', 'Johann Heinrich', 'Weber', 'M', '1850', 'Münster', '{\"_UID\":{\"_val\":\"UID12345\"},\"NOTE\":{\"_val\":\"Alte Notiz\"}}')",
            [],
        ).unwrap();

        // Kind C1 von I10 in DB
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) 
             VALUES ('C1', 'C1', 'Kind', 'Weber', 'M', '{}')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO families (id, xref_id, husband_id, wife_id, is_divorced, json_data) 
             VALUES ('FAM_DB', 'FAM_DB', 'I10', NULL, 0, '{}')",
            [],
        ).unwrap();
        conn.execute("INSERT INTO parent_child (family_id, child_id) VALUES ('FAM_DB', 'C1')", []).unwrap();

        // 2. GEDCOM zum Importieren erzeugen:
        // - @IMP1@: UID12345 (Match mit I10), Name "Johann Weber" (Teilvorname!), Geburtsdatum "15 MAI 1850", Sterbedatum "1920" (Neu)
        // - @IMP2@: Neue Person "Maria Meier"
        // - Familie @F_IMP@ mit IMP1 + IMP2, Kind @C1@ (hat schon Eltern) und Kind @NEW_C@
        let gedcom_content = "0 HEAD\n\
1 SOUR TEST\n\
0 @IMP1@ INDI\n\
1 NAME Johann /Weber/\n\
1 SEX M\n\
1 BIRT\n\
2 DATE 15 MAI 1850\n\
1 DEAT\n\
2 DATE 1920\n\
1 _UID UID12345\n\
1 NOTE Neue Notiz aus Import\n\
1 FAMS @F_IMP@\n\
0 @IMP2@ INDI\n\
1 NAME Maria /Meier/\n\
1 SEX F\n\
1 FAMS @F_IMP@\n\
0 @NEW_C@ INDI\n\
1 NAME Anna /Weber/\n\
1 SEX F\n\
1 FAMC @F_IMP@\n\
0 @C1@ INDI\n\
1 NAME Kind /Weber/\n\
1 SEX M\n\
1 FAMC @F_IMP@\n\
0 @F_IMP@ FAM\n\
1 HUSB @IMP1@\n\
1 WIFE @IMP2@\n\
1 MARR\n\
2 DATE 1875\n\
1 CHIL @C1@\n\
1 CHIL @NEW_C@\n\
0 TRLR\n";

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_merge.ged");
        fs::write(&test_file, gedcom_content).unwrap();

        let staged = gedcom_import_merge::parse_gedcom_in_memory(&test_file).unwrap();
        assert_eq!(staged.individuals.len(), 4);
        assert_eq!(staged.families.len(), 1);

        // Analyze Merge
        let plan = gedcom_import_merge::analyze_gedcom_merge(&conn, test_file.to_str().unwrap(), &staged).unwrap();
        
        // IMP1 matched I10 über UID (Confidence 100)
        let imp1_diff = plan.mapped_persons.iter().find(|p| p.staged_xref == "IMP1").unwrap();
        assert_eq!(imp1_diff.db_person_id, "I10");
        assert_eq!(imp1_diff.match_confidence, 100);

        // C1 matched C1 über XREF (Confidence 90)
        let c1_diff = plan.mapped_persons.iter().find(|p| p.staged_xref == "C1").unwrap();
        assert_eq!(c1_diff.db_person_id, "C1");
        assert_eq!(c1_diff.match_confidence, 90);

        // IMP2 und NEW_C sind neue Personen
        assert!(plan.new_persons.iter().any(|p| p.staged_xref == "IMP2"));
        assert!(plan.new_persons.iter().any(|p| p.staged_xref == "NEW_C"));

        // Diffs für IMP1 prüfen:
        // - birth_date: DB="1850", Import="15 MAI 1850" -> conflict, default "db"
        assert_eq!(imp1_diff.fields.get("birth_date").unwrap().diff_type, "conflict");
        assert_eq!(imp1_diff.fields.get("birth_date").unwrap().chosen_source, "db");
        // - death_date: DB=None, Import="1920" -> addition, default "import"
        assert_eq!(imp1_diff.fields.get("death_date").unwrap().diff_type, "addition");
        assert_eq!(imp1_diff.fields.get("death_date").unwrap().chosen_source, "import");

        // Resolution bauen:
        // Für IMP1 übernehmen wir das neue Geburtsdatum ("import") und Append für Notizen
        let mut field_choices = HashMap::new();
        field_choices.insert("birth_date".to_string(), "import".to_string());
        field_choices.insert("death_date".to_string(), "import".to_string());

        let res = gedcom_import_merge::GedcomMergeResolution {
            file_path: test_file.to_str().unwrap().to_string(),
            mappings: vec![
                gedcom_import_merge::PersonResolution {
                    staged_xref: "IMP1".to_string(),
                    target_db_id: "I10".to_string(),
                    field_choices,
                    extra_action: "append".to_string(),
                    expected_db_values: HashMap::new(),
                },
                gedcom_import_merge::PersonResolution {
                    staged_xref: "C1".to_string(),
                    target_db_id: "C1".to_string(),
                    field_choices: HashMap::new(),
                    extra_action: "db".to_string(),
                    expected_db_values: HashMap::new(),
                },
            ],
            new_person_xrefs: vec!["IMP2".to_string(), "NEW_C".to_string()],
            ignored_xrefs: vec![],
        };

        let stats = gedcom_import_merge::execute_gedcom_merge(&mut conn, &staged, &res).unwrap();
        assert_eq!(stats.updated_persons_count, 2);
        assert_eq!(stats.new_persons_count, 2);
        assert_eq!(stats.new_families_count, 1);
        assert_eq!(stats.new_parent_child_count, 1); // NEW_C bekommt Eltern
        assert_eq!(stats.preserved_parents_count, 1); // C1 behält bestehende Eltern (Option A)!

        // Prüfen in DB:
        let (b_date, d_date, json_str): (Option<String>, Option<String>, String) = conn.query_row(
            "SELECT birth_date, death_date, json_data FROM individuals WHERE id = 'I10'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        ).unwrap();

        assert_eq!(b_date.as_deref(), Some("15 MAI 1850"));
        assert_eq!(d_date.as_deref(), Some("1920"));
        assert!(json_str.contains("Alte Notiz"));
        assert!(json_str.contains("Neue Notiz aus Import"));
        assert!(json_str.contains("CHAN")); // CHAN gesetzt!
    }

    #[test]
    fn test_csv_export_scopes_and_formatting() {
        let conn = db::init_in_memory_database().unwrap();
        // GP1 (Großvater)
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('GP1', 'GP1', 'Karl', 'Müller', 'M', '1900', '{}')", []).unwrap();
        // P1 (Sohn von GP1)
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('P1', 'P1', 'Hans', 'Müller', 'M', '1925', '{}')", []).unwrap();
        conn.execute("INSERT INTO families (id, xref_id, husband_id, is_divorced, json_data) VALUES ('F1', 'F1', 'GP1', 0, '{}')", []).unwrap();
        conn.execute("INSERT INTO parent_child (family_id, child_id) VALUES ('F1', 'P1')", []).unwrap();

        // C1 (Kind von P1)
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES ('C1', 'C1', 'Anna; Klara', 'Müller', 'F', '1950', '{}')", []).unwrap();
        conn.execute("INSERT INTO families (id, xref_id, husband_id, is_divorced, json_data) VALUES ('F2', 'F2', 'P1', 0, '{}')", []).unwrap();
        conn.execute("INSERT INTO parent_child (family_id, child_id) VALUES ('F2', 'C1')", []).unwrap();

        // U1 (Unrelated)
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('U1', 'U1', 'Gast', 'Fremd', 'M', '{}')", []).unwrap();

        // 1. Scope All
        let (csv_all, count_all) = csv_export::generate_csv(
            &conn,
            &gedcom_export::GedcomExportScope::All,
            ';',
            true,
        ).unwrap();
        assert_eq!(count_all, 4);
        assert!(csv_all.starts_with('\u{FEFF}'));
        assert!(csv_all.contains("ID;Nachname;Vorname"));
        assert!(csv_all.contains("GP1;Müller;Karl"));
        assert!(csv_all.contains("\"Anna; Klara\"")); // Semikolon im Namen wird sauber escaped!

        // 2. Scope Descendants of GP1
        let (csv_desc, count_desc) = csv_export::generate_csv(
            &conn,
            &gedcom_export::GedcomExportScope::Descendants {
                person_id: "GP1".to_string(),
                include_spouses: false,
            },
            ';',
            false,
        ).unwrap();
        assert_eq!(count_desc, 3); // GP1, P1, C1
        assert!(!csv_desc.contains("U1"));
        assert!(csv_desc.contains("GP1"));
        assert!(csv_desc.contains("C1"));

        // 3. Scope Ancestors of C1
        let (csv_anc, count_anc) = csv_export::generate_csv(
            &conn,
            &gedcom_export::GedcomExportScope::Ancestors {
                person_id: "C1".to_string(),
            },
            ',',
            false,
        ).unwrap();
        assert_eq!(count_anc, 3); // C1, P1, GP1
        assert!(csv_anc.contains("ID,Nachname,Vorname")); // Komma-Delimiter!
        assert!(!csv_anc.contains("U1"));

        // 4. Scope SpecificList
        let (csv_spec, count_spec) = csv_export::generate_csv(
            &conn,
            &gedcom_export::GedcomExportScope::SpecificList {
                person_ids: vec!["C1".to_string()],
            },
            ';',
            false,
        ).unwrap();
        assert_eq!(count_spec, 1);
        assert!(csv_spec.contains("C1"));
        assert!(csv_spec.contains("P1")); // P1 als Vater_ID in der Zeile von C1!
    }

    #[test]
    fn test_check_internet_connection() {
        // Runs the sync internet check helper - returns either true or false without panic/crash
        let is_connected = check_connectivity();
        assert!(is_connected == true || is_connected == false);
    }

    #[test]
    fn test_build_user_guide_url() {
        assert_eq!(build_user_guide_url(None), "index.html?view=user-guide");
        assert_eq!(
            build_user_guide_url(Some("kapitel-1-einstieg--workspace-verwaltung")),
            "index.html?view=user-guide#kapitel-1-einstieg--workspace-verwaltung"
        );
        assert_eq!(
            build_user_guide_url(Some("#11-die-programmoberfläche-im-überblick")),
            "index.html?view=user-guide#11-die-programmoberfläche-im-überblick"
        );
        assert_eq!(
            build_user_guide_url(Some("glossar-proband")),
            "index.html?view=user-guide#glossar-proband"
        );
        // Unsichere / ungültige Zeichen werden verworfen
        assert_eq!(
            build_user_guide_url(Some("../evil?x=1")),
            "index.html?view=user-guide"
        );
        assert_eq!(
            build_user_guide_url(Some("   ")),
            "index.html?view=user-guide"
        );
    }

    #[test]
    fn test_delete_person_and_cleanup_empty_families() {
        let mut conn = db::init_in_memory_database().unwrap();

        // 1. Setup I1 (husband), I2 (wife), I3 (child) and family F1
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Johann', 'Meier', 'M', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', 'I2', 'Maria', 'Lindner', 'F', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I3', 'I3', 'Fritz', 'Meier', 'M', '{}')", []).unwrap();

        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, json_data) VALUES ('F1', 'F1', 'I1', 'I2', '{}')", []).unwrap();
        conn.execute("INSERT INTO parent_child (family_id, child_id) VALUES ('F1', 'I3')", []).unwrap();
        conn.execute("INSERT INTO events (id, owner_id, owner_type, tag, date_str, place, json_data) VALUES ('E1', 'I1', 'INDI', 'BIRT', '1850', 'Münster', '{}')", []).unwrap();

        // 2. Delete I1
        delete_person_internal(&mut conn, "I1").unwrap();

        // I1 and event E1 should be gone
        let count_i1: i64 = conn.query_row("SELECT count(*) FROM individuals WHERE id = 'I1'", [], |r| r.get(0)).unwrap();
        assert_eq!(count_i1, 0);
        let count_e1: i64 = conn.query_row("SELECT count(*) FROM events WHERE id = 'E1'", [], |r| r.get(0)).unwrap();
        assert_eq!(count_e1, 0);

        // Family F1 should have husband_id NULL, but wife I2 remains
        let h_id: Option<String> = conn.query_row("SELECT husband_id FROM families WHERE id = 'F1'", [], |r| r.get(0)).unwrap();
        assert_eq!(h_id, None);
        let w_id: Option<String> = conn.query_row("SELECT wife_id FROM families WHERE id = 'F1'", [], |r| r.get(0)).unwrap();
        assert_eq!(w_id, Some("I2".to_string()));

        // 3. Delete remaining I2 and I3 -> F1 becomes orphan and should be automatically deleted
        delete_persons_batch_internal(&mut conn, &["I2".to_string(), "I3".to_string()]).unwrap();
        let count_f1: i64 = conn.query_row("SELECT count(*) FROM families WHERE id = 'F1'", [], |r| r.get(0)).unwrap();
        assert_eq!(count_f1, 0);
    }

    #[test]
    fn test_merge_persons_selective_fields() {
        let mut conn = db::init_in_memory_database().unwrap();

        // 1. Target T1 and Source S1
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, json_data) VALUES ('T1', 'T1', 'Max', 'Mustermann', 'M', '1850', 'Münster', '{\"NOTE\":\"Altnotiz\"}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, json_data) VALUES ('S1', 'S1', 'Maximilian', 'Muster', 'M', '1849', 'Dortmund', '1920', 'Köln', '{}')", []).unwrap();

        // Partner SP1 married to S1
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('SP1', 'SP1', 'Anna', 'Schmidt', 'F', '{}')", []).unwrap();
        conn.execute("INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, json_data) VALUES ('FAM_S1', 'FAM_S1', 'S1', 'SP1', '1875', '{}')", []).unwrap();

        // Event for S1
        conn.execute("INSERT INTO events (id, owner_id, owner_type, tag, date_str, place, json_data) VALUES ('EV1', 'S1', 'INDI', 'CHR', '1849-05-01', 'Dortmund', '{}')", []).unwrap();

        // 2. Merge S1 into T1
        let fields = PersonMergeFieldsDto {
            given_name: Some("Maximilian".to_string()),
            surname: Some("Mustermann".to_string()),
            sex: Some("M".to_string()),
            birth_date: Some("1849".to_string()),
            birth_place: Some("Münster".to_string()),
            death_date: Some("1920".to_string()),
            death_place: Some("Köln".to_string()),
            parent_family_source: "none".to_string(),
            spouse_resolutions: vec![],
            selected_event_ids: vec!["EV1".to_string()],
            audit_note: Some("Zusammengeführt mit S1".to_string()),
        };

        merge_persons_internal(&mut conn, "T1", "S1", &fields).unwrap();

        // S1 must be deleted
        let count_s1: i64 = conn.query_row("SELECT count(*) FROM individuals WHERE id = 'S1'", [], |r| r.get(0)).unwrap();
        assert_eq!(count_s1, 0);

        // T1 must have merged attributes
        let (name, bplace, dplace, json_data): (String, Option<String>, Option<String>, String) = conn
            .query_row("SELECT given_name, birth_place, death_place, json_data FROM individuals WHERE id = 'T1'", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })
            .unwrap();
        assert_eq!(name, "Maximilian");
        assert_eq!(bplace.as_deref(), Some("Münster"));
        assert_eq!(dplace.as_deref(), Some("Köln"));
        assert!(json_data.contains("Altnotiz"));
        assert!(json_data.contains("Zusammengeführt mit S1"));

        // Event EV1 owner should be T1
        let ev_owner: String = conn.query_row("SELECT owner_id FROM events WHERE id = 'EV1'", [], |r| r.get(0)).unwrap();
        assert_eq!(ev_owner, "T1");

        // Family FAM_S1 husband should now be T1
        let fam_husband: Option<String> = conn.query_row("SELECT husband_id FROM families WHERE id = 'FAM_S1'", [], |r| r.get(0)).unwrap();
        assert_eq!(fam_husband, Some("T1".to_string()));
    }

    #[test]
    fn test_design_relational_cascade_on_person_rename_delete_and_merge() {
        let mut conn = db::init_in_memory_database().unwrap();

        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Stamm', 'Ahne', 'M', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', 'I2', 'Kind', 'Ahne', 'M', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I3', 'I3', 'MergeSrc', 'Ahne', 'M', '{}')", []).unwrap();

        let sub_doc = design_repo::DesignDocumentDto {
            id: "sub_doc_1".to_string(),
            name: "Zweig I2".to_string(),
            root_person_id: "I2".to_string(),
            document_kind: "subtree".to_string(),
            growth_direction: "bottom_up".to_string(),
            lineage_policy: "patrilinear".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            enable_line_bridges: true,
            card_density_profile: "standard".to_string(),
            card_config_json: "{}".to_string(),
            card_display_config: None,
            bg_asset_id: None,
            bg_config_json: None,
            placement_settings: Default::default(),
            known_person_ids: vec![],
            show_master_root_tree: true,
            target_zones: vec![],
            created_at: "2026-11-13T12:00:00Z".to_string(),
            updated_at: "2026-11-13T12:00:00Z".to_string(),
            person_rules: vec![],
            group_rules: vec![],
            subtree_mounts: vec![],
            edge_waypoints: vec![],
        };
        design_repo::save_design_document(&mut conn, sub_doc, false).unwrap();

        let master_doc = design_repo::DesignDocumentDto {
            id: "master_doc_1".to_string(),
            name: "Haupttafel".to_string(),
            root_person_id: "I1".to_string(),
            document_kind: "master".to_string(),
            growth_direction: "top_down".to_string(),
            lineage_policy: "matrilinear".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            enable_line_bridges: true,
            card_density_profile: "compact_years".to_string(),
            card_config_json: "{}".to_string(),
            card_display_config: None,
            bg_asset_id: None,
            bg_config_json: None,
            placement_settings: Default::default(),
            known_person_ids: vec![],
            show_master_root_tree: true,
            target_zones: vec![],
            created_at: "2026-11-13T12:00:00Z".to_string(),
            updated_at: "2026-11-13T12:00:00Z".to_string(),
            person_rules: vec![design_repo::PersonDesignRuleDto {
                person_id: "I3".to_string(),
                is_hidden: true,
                custom_group_key: None,
                level_offset: 1,
                implex_active_parent_id: Some("I1".to_string()),
                split_children_by_marriage: true,
                layout_override: Default::default(),
                needs_review: false,
                review_reason: None,
                auto_placed_at: None,
            }],
            group_rules: vec![design_repo::GroupDesignRuleDto {
                group_key: "grp_I1".to_string(),
                anchor_parent_id: Some("I1".to_string()),
                max_columns_per_row: Some(3),
                relative_delta_x: 15.0,
                dock_target_group_key: None,
                custom_member_ids: Some(vec!["I2".to_string()]),
                level_override: None,
                detach_from_level_band: false,
                target_zone_id: None,
                auto_transform: None,
                layout_override: Default::default(),
            }],
            subtree_mounts: vec![design_repo::SubtreeMountRuleDto {
                anchor_person_id: "I2".to_string(),
                sub_document_id: "sub_doc_1".to_string(),
                display_mode: "inline".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: None,
                detach_from_level_bands: false,
                auto_transform: Default::default(),
                layout_override: Default::default(),
            }],
            edge_waypoints: vec![design_repo::EdgeWaypointRuleDto {
                edge_key: "I1->grp_I1".to_string(),
                parent_person_id: "I1".to_string(),
                lane_offset_delta: -12.0,
                vertical_channel_delta_x: 4.0,
                bus_offset_delta: 0.0,
                custom_waypoints: vec![],
                is_pinned: false,
            }],
        };
        design_repo::save_design_document(&mut conn, master_doc, false).unwrap();

        // 1. Rename I1 -> I100 via update_persons_batch_internal
        update_persons_batch_internal(
            &mut conn,
            vec![PersonUpdate {
                original_id: "I1".to_string(),
                person: Person {
                    id: "I100".to_string(),
                    given_name: Some("Stamm".to_string()),
                    surname: Some("Ahne".to_string()),
                    sex: Some("M".to_string()),
                    ..Default::default()
                },
            }],
        )
        .unwrap();

        let reloaded = design_repo::load_design_document(&conn, "master_doc_1").unwrap();
        assert_eq!(reloaded.root_person_id, "I100");
        assert_eq!(reloaded.person_rules[0].implex_active_parent_id.as_deref(), Some("I100"));
        assert_eq!(reloaded.group_rules[0].anchor_parent_id.as_deref(), Some("I100"));
        assert_eq!(reloaded.edge_waypoints[0].parent_person_id, "I100");

        // 2. Merge I3 into I2 -> person_rule moves to I2
        let merge_fields = PersonMergeFieldsDto {
            given_name: Some("Kind".to_string()),
            surname: Some("Ahne".to_string()),
            sex: Some("M".to_string()),
            birth_date: None,
            birth_place: None,
            death_date: None,
            death_place: None,
            parent_family_source: "none".to_string(),
            spouse_resolutions: vec![],
            selected_event_ids: vec![],
            audit_note: None,
        };
        merge_persons_internal(&mut conn, "I2", "I3", &merge_fields).unwrap();
        let reloaded_after_merge = design_repo::load_design_document(&conn, "master_doc_1").unwrap();
        assert_eq!(reloaded_after_merge.person_rules.len(), 1);
        assert_eq!(reloaded_after_merge.person_rules[0].person_id, "I2");
        assert!(reloaded_after_merge.person_rules[0].is_hidden);

        // 3. Delete I2 -> cascades mount + person_rule + sub_doc_1
        delete_person_internal(&mut conn, "I2").unwrap();
        let reloaded_after_del = design_repo::load_design_document(&conn, "master_doc_1").unwrap();
        assert!(reloaded_after_del.person_rules.is_empty());
        assert!(reloaded_after_del.subtree_mounts.is_empty());
    }

    #[test]
    fn test_media_assets_sha256_deduplication() {
        let conn = db::init_in_memory_database().unwrap();
        let png_bytes = vec![137u8, 80, 78, 71, 13, 10, 26, 10, 1, 2, 3, 4];
        let m1 = design_repo::store_media_asset_bytes(&conn, "wappen1.png", "image/png", 100, 120, &png_bytes).unwrap();
        let m2 = design_repo::store_media_asset_bytes(&conn, "wappen_kopie.png", "image/png", 100, 120, &png_bytes).unwrap();
        assert_eq!(m1.id, m2.id);

        let count: i64 = conn.query_row("SELECT count(*) FROM media_assets", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 1);

        let loaded = design_repo::get_media_asset_data_url(&conn, &m1.id).unwrap();
        assert!(loaded.is_some());
        assert!(loaded.unwrap().1.starts_with("data:image/png;base64,"));
    }

    #[test]
    fn test_legacy_design_layouts_migration() {
        let conn = db::init_in_memory_database().unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Ahn', 'Test', 'M', '{}')", []).unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', 'I2', 'Kind', 'Test', 'M', '{}')", []).unwrap();

        let legacy_json = serde_json::json!({
            "name": "Alt-Layout",
            "probandId": "I1",
            "cardConfig": { "showHenryId": true },
            "siblingGroups": [
                { "id": "g1", "parentId": "I1", "level": 2, "memberIds": ["I2"], "isHidden": false, "manualDeltaX": 24.5 }
            ],
            "subLayoutReferences": []
        }).to_string();

        conn.execute(
            "INSERT INTO design_layouts (id, proband_id, name, created_at, layout_data, layout_type, anchor_person_id)
             VALUES ('legacy_1', 'I1', 'Alt-Layout', '2026-10-01T10:00:00Z', ?1, 'master', NULL)",
            [&legacy_json],
        ).unwrap();

        design_repo::migrate_legacy_design_layouts(&conn).unwrap();
        let doc = design_repo::load_design_document(&conn, "legacy_1").unwrap();
        assert_eq!(doc.name, "Alt-Layout");
        assert_eq!(doc.root_person_id, "I1");
        assert_eq!(doc.group_rules.len(), 1);
        assert_eq!(doc.group_rules[0].relative_delta_x, 24.5);
    }

    #[test]
    fn test_encrypted_project_roundtrip() {
        let conn = db::init_in_memory_database().unwrap();
        conn.execute("INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Secret', 'Person', 'M', '{}')", []).unwrap();

        let test_pw = format!("pw-{}", uuid::Uuid::new_v4());
        let wrong_pw = format!("wrong-{}", uuid::Uuid::new_v4());
        let temp_proj = std::env::temp_dir().join(format!("test_enc_{}.lgproj", uuid::Uuid::new_v4().simple()));
        design_repo::export_encrypted_project(&conn, &temp_proj, &test_pw).unwrap();
        assert!(temp_proj.exists());

        // Wrong password must fail
        let bad = design_repo::decrypt_project_to_temp_db(&temp_proj, &wrong_pw);
        assert!(bad.is_err());

        // Correct password decrypts a valid SQLite DB
        let decrypted_bytes = design_repo::decrypt_project_to_temp_db(&temp_proj, &test_pw).unwrap();
        assert!(&decrypted_bytes[0..16] == b"SQLite format 3\0");

        let _ = fs::remove_file(&temp_proj);
    }

    #[test]
    fn test_is_network_path_detection() {
        assert!(db::is_network_path(Path::new(r"\\NAS\Share\LineageGraph")));
        assert!(db::is_network_path(Path::new("//nas/share/data")));
        assert!(db::is_network_path(Path::new(r"\\?\UNC\Server\Share\Data")));
        assert!(!db::is_network_path(Path::new(r"C:\Users\Test\AppData\Local\LineageGraph")));
        assert!(!db::is_network_path(Path::new(r"\\?\C:\Users\Test\Data")));
    }

    #[test]
    fn test_change_storage_directory_move_copy_switch_and_reset() {
        let base_temp = std::env::temp_dir().join(format!(
            "test_lg_storage_{}",
            uuid::Uuid::new_v4().simple()
        ));
        let default_dir = base_temp.join("default_app");
        let custom_dir_1 = base_temp.join("custom_1");
        let custom_dir_2 = base_temp.join("custom_2");
        let empty_dir = base_temp.join("empty_target");

        fs::create_dir_all(&default_dir).unwrap();

        let db_path = default_dir.join("baum_test.db");
        let initial_conn = db::init_database(&db_path).unwrap();
        initial_conn
            .execute(
                "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Max', 'Mustermann', 'M', '{}')",
                [],
            )
            .unwrap();

        let app_dir_mutex = Mutex::new(default_dir.clone());
        let conn_mutex = Mutex::new(initial_conn);
        let active_tree_mutex = Mutex::new("baum_test".to_string());
        let warning_mutex = Mutex::new(None);

        // 1. Move from default_dir to custom_dir_1
        let info1 = change_storage_directory_internal(
            &default_dir,
            &app_dir_mutex,
            &conn_mutex,
            &active_tree_mutex,
            &warning_mutex,
            Some(custom_dir_1.to_string_lossy().to_string()),
            "move",
            false,
        )
        .unwrap();

        assert!(info1.is_custom);
        assert_eq!(info1.active_tree, "baum_test");
        assert_eq!(info1.trees, vec!["baum_test".to_string()]);
        assert!(!default_dir.join("baum_test.db").exists());
        assert!(custom_dir_1.join("baum_test.db").exists());
        assert!(default_dir.join("storage_config.json").exists());

        let cfg1 = load_storage_config(&default_dir);
        assert_eq!(
            cfg1.custom_data_dir.as_deref(),
            Some(custom_dir_1.to_string_lossy().as_ref())
        );
        assert_eq!(cfg1.last_active_tree.as_deref(), Some("baum_test"));

        {
            let conn_guard = conn_mutex.lock().unwrap();
            let count: i64 = conn_guard
                .query_row("SELECT count(*) FROM individuals WHERE id = 'I1'", [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 1);
        }

        // 2. Copy from custom_dir_1 to custom_dir_2
        let info2 = change_storage_directory_internal(
            &default_dir,
            &app_dir_mutex,
            &conn_mutex,
            &active_tree_mutex,
            &warning_mutex,
            Some(custom_dir_2.to_string_lossy().to_string()),
            "copy",
            false,
        )
        .unwrap();

        assert!(info2.is_custom);
        assert!(custom_dir_1.join("baum_test.db").exists());
        assert!(custom_dir_2.join("baum_test.db").exists());
        assert_eq!(info2.trees, vec!["baum_test".to_string()]);

        // Verify source DB was checkpointed to rollback mode (header bytes 18..20 == [1, 1]) before transfer
        let header_bytes = fs::read(custom_dir_1.join("baum_test.db")).unwrap();
        assert!(header_bytes.len() >= 20);
        assert_eq!(header_bytes[18], 1);
        assert_eq!(header_bytes[19], 1);
        assert!(!custom_dir_1.join("baum_test.db-wal").exists());
        assert!(!custom_dir_1.join("baum_test.db-shm").exists());

        // 3. Switch to empty_dir without copying/moving
        let info3 = change_storage_directory_internal(
            &default_dir,
            &app_dir_mutex,
            &conn_mutex,
            &active_tree_mutex,
            &warning_mutex,
            Some(empty_dir.to_string_lossy().to_string()),
            "switch",
            false,
        )
        .unwrap();

        assert!(info3.is_custom);
        assert!(info3.trees.is_empty());
        assert_eq!(info3.active_tree, "");
        assert!(custom_dir_2.join("baum_test.db").exists());

        // 4. Switch back to custom_dir_2 and then reset to default_dir with move
        change_storage_directory_internal(
            &default_dir,
            &app_dir_mutex,
            &conn_mutex,
            &active_tree_mutex,
            &warning_mutex,
            Some(custom_dir_2.to_string_lossy().to_string()),
            "switch",
            false,
        )
        .unwrap();

        let info_reset = change_storage_directory_internal(
            &default_dir,
            &app_dir_mutex,
            &conn_mutex,
            &active_tree_mutex,
            &warning_mutex,
            None,
            "move",
            false,
        )
        .unwrap();

        assert!(!info_reset.is_custom);
        assert_eq!(info_reset.configured_custom_dir, None);
        assert_eq!(info_reset.active_tree, "baum_test");
        assert!(default_dir.join("baum_test.db").exists());
        assert!(!custom_dir_2.join("baum_test.db").exists());

        {
            let conn_guard = conn_mutex.lock().unwrap();
            let count: i64 = conn_guard
                .query_row("SELECT count(*) FROM individuals WHERE id = 'I1'", [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 1);
        }

        // Release DB lock before cleanup
        *conn_mutex.lock().unwrap() = db::init_in_memory_database().unwrap();
        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_parallel_connections_immediate_tx_and_design_conflict_detection() {
        let base_temp = std::env::temp_dir().join(format!(
            "test_lg_parallel_{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&base_temp).unwrap();
        let db_path = base_temp.join("parallel.db");

        let mut conn_a = db::init_database(&db_path).unwrap();
        let mut conn_b = db::init_database(&db_path).unwrap();

        {
            let tx = db::begin_write_tx(&mut conn_a).unwrap();
            tx.execute(
                "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Max', 'Mustermann', 'M', '{}')",
                [],
            )
            .unwrap();
            tx.commit().unwrap();
        }

        let count_b: i64 = conn_b
            .query_row("SELECT count(*) FROM individuals WHERE id = 'I1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count_b, 1);

        let (fp1, _) = compute_db_sync_fingerprints(&conn_a).unwrap();
        {
            let tx = db::begin_write_tx(&mut conn_b).unwrap();
            tx.execute(
                "UPDATE individuals SET surname = 'Weber' WHERE id = 'I1'",
                [],
            )
            .unwrap();
            tx.commit().unwrap();
        }
        let (fp2, _) = compute_db_sync_fingerprints(&conn_a).unwrap();
        assert_ne!(fp1, fp2);

        let initial_doc = design_repo::DesignDocumentDto {
            id: String::new(),
            name: "Parallel Stammtafel".to_string(),
            root_person_id: "I1".to_string(),
            document_kind: "master".to_string(),
            growth_direction: "bottom_up".to_string(),
            lineage_policy: "patrilinear".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            enable_line_bridges: true,
            card_density_profile: "standard".to_string(),
            card_config_json: "{}".to_string(),
            card_display_config: None,
            bg_asset_id: None,
            bg_config_json: None,
            placement_settings: Default::default(),
            known_person_ids: Vec::new(),
            show_master_root_tree: true,
            target_zones: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
            person_rules: Vec::new(),
            group_rules: Vec::new(),
            subtree_mounts: Vec::new(),
            edge_waypoints: Vec::new(),
        };

        let summary_a = design_repo::save_design_document_checked(
            &mut conn_a,
            initial_doc.clone(),
            false,
            None,
            false,
        )
        .unwrap();

        let (_, ts_map_b) = compute_db_sync_fingerprints(&conn_b).unwrap();
        assert_eq!(
            ts_map_b.get(&summary_a.id).map(String::as_str),
            Some(summary_a.updated_at.as_str())
        );

        std::thread::sleep(std::time::Duration::from_millis(5));

        let mut doc_from_b = initial_doc.clone();
        doc_from_b.id = summary_a.id.clone();
        doc_from_b.name = "Parallel Stammtafel B".to_string();
        let summary_b = design_repo::save_design_document_checked(
            &mut conn_b,
            doc_from_b,
            false,
            Some(&summary_a.updated_at),
            false,
        )
        .unwrap();
        assert_ne!(summary_b.updated_at, summary_a.updated_at);

        let mut stale_doc_from_a = initial_doc;
        stale_doc_from_a.id = summary_a.id.clone();
        stale_doc_from_a.name = "Parallel Stammtafel A Konflikt".to_string();
        let conflict_res = design_repo::save_design_document_checked(
            &mut conn_a,
            stale_doc_from_a.clone(),
            false,
            Some(&summary_a.updated_at),
            false,
        );
        assert!(conflict_res.is_err());
        assert!(
            conflict_res
                .unwrap_err()
                .starts_with("DESIGN_CONFLICT:")
        );

        let forced_res = design_repo::save_design_document_checked(
            &mut conn_a,
            stale_doc_from_a,
            false,
            Some(&summary_a.updated_at),
            true,
        )
        .unwrap();
        assert_eq!(forced_res.name, "Parallel Stammtafel A Konflikt");

        drop(conn_a);
        drop(conn_b);
        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_peer_session_heartbeat_and_cleanup() {
        let base_temp = std::env::temp_dir().join(format!(
            "test_lg_peers_{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&base_temp).unwrap();

        let peers_for_a_initial = update_and_read_peer_sessions(
            &base_temp,
            "inst_a",
            "PC-A",
            "baum_x",
            true,
            None,
            None,
            1_000_000,
        );
        assert!(peers_for_a_initial.is_empty());

        let peers_for_b = update_and_read_peer_sessions(
            &base_temp,
            "inst_b",
            "PC-B",
            "baum_x",
            false,
            Some("doc_1".to_string()),
            Some("Design 1".to_string()),
            1_005_000,
        );
        assert_eq!(peers_for_b.len(), 1);
        assert_eq!(peers_for_b[0].instance_id, "inst_a");
        assert_eq!(peers_for_b[0].hostname, "PC-A");
        assert!(peers_for_b[0].is_editing);

        let peers_for_a_after_b = update_and_read_peer_sessions(
            &base_temp,
            "inst_a",
            "PC-A",
            "baum_x",
            true,
            None,
            None,
            1_006_000,
        );
        assert_eq!(peers_for_a_after_b.len(), 1);
        assert_eq!(peers_for_a_after_b[0].instance_id, "inst_b");
        assert_eq!(
            peers_for_a_after_b[0].active_design_doc_name.as_deref(),
            Some("Design 1")
        );

        remove_peer_session_file(&base_temp, "inst_a");
        assert!(!peer_sessions_dir(&base_temp).join("inst_a.json").exists());

        let peers_after_remove = update_and_read_peer_sessions(
            &base_temp,
            "inst_b",
            "PC-B",
            "baum_x",
            false,
            None,
            None,
            1_010_000,
        );
        assert!(peers_after_remove.is_empty());

        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_auto_id_collision_recovery_and_active_peer_move_protection() {
        let base_temp = std::env::temp_dir().join(format!(
            "test_lg_conflicts_{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&base_temp).unwrap();
        let db_path = base_temp.join("conflicts.db");

        let mut conn_a = db::init_database(&db_path).unwrap();
        let mut conn_b = db::init_database(&db_path).unwrap();

        // Beide sehen initial I1 als nächste freie ID; A legt I1 an
        let id_a = add_person_internal(
            &mut conn_a,
            None,
            None,
            "Anna".to_string(),
            "Weber".to_string(),
            "F".to_string(),
            None,
            None,
            None,
            None,
            Some("I1".to_string()),
            true,
            false,
        )
        .unwrap();
        assert_eq!(id_a, "I1");

        // Manuelles Anlegen mit bereits belegter ID (is_auto_id = false) muss fehlschlagen
        let manual_dup = add_person_internal(
            &mut conn_b,
            None,
            None,
            "Bernd".to_string(),
            "Weber".to_string(),
            "M".to_string(),
            None,
            None,
            None,
            None,
            Some("I1".to_string()),
            false,
            false,
        );
        assert!(manual_dup.is_err());

        // Auto-ID-Anlage (is_auto_id = true) weicht transaktional automatisch auf I2 aus
        let id_b = add_person_internal(
            &mut conn_b,
            None,
            None,
            "Bernd".to_string(),
            "Weber".to_string(),
            "M".to_string(),
            None,
            None,
            None,
            None,
            Some("I1".to_string()),
            true,
            false,
        )
        .unwrap();
        assert_eq!(id_b, "I2");

        // update_persons_batch_internal muss mit klarer Meldung abbrechen, wenn original_id gelöscht wurde
        conn_a
            .execute("DELETE FROM individuals WHERE id = 'I2'", [])
            .unwrap();
        let stale_update = vec![PersonUpdate {
            original_id: "I2".to_string(),
            person: Person {
                id: "I2".to_string(),
                given_name: Some("Bernd-Neu".to_string()),
                surname: Some("Weber".to_string()),
                sex: Some("M".to_string()),
                birth_date: None,
                birth_place: None,
                death_date: None,
                death_place: None,
                father_id: None,
                mother_id: None,
                proband_data: HashMap::new(),
                gedcom_extra: serde_json::json!({}),
                spouses: Vec::new(),
                parent_ids: Vec::new(),
                children_ids: Vec::new(),
                ..Default::default()
            },
        }];
        let update_res = update_persons_batch_internal(&mut conn_b, stale_update);
        assert!(update_res.is_err());
        assert!(update_res.unwrap_err().contains("Speicherkonflikt"));

        // find_active_peer_hostnames erkennt Peers auf demselben Baum bzw. im Speicherverzeichnis
        update_and_read_peer_sessions(
            &base_temp,
            "inst_peer",
            "BUERO-PC",
            "conflicts",
            false,
            None,
            None,
            1_000_000,
        );
        assert_eq!(
            find_active_peer_hostnames(&base_temp, "inst_self", Some("conflicts"), 1_005_000),
            vec!["BUERO-PC".to_string()]
        );
        assert!(
            find_active_peer_hostnames(&base_temp, "inst_self", Some("other_tree"), 1_005_000)
                .is_empty()
        );
        assert_eq!(
            find_active_peer_hostnames(&base_temp, "inst_self", None, 1_005_000),
            vec!["BUERO-PC".to_string()]
        );

        // GEDCOM-Merge muss GEDCOM_MERGE_CONFLICT liefern, wenn DB-Wert veraltet ist oder Person gelöscht wurde
        let mut stale_choices = HashMap::new();
        stale_choices.insert("surname".to_string(), "import".to_string());
        let mut stale_expected = HashMap::new();
        stale_expected.insert("surname".to_string(), Some("AltName".to_string()));
        let staged_dummy = gedcom_import_merge::StagedGedcomData {
            individuals: vec![gedcom_import_merge::StagedPerson {
                xref: "I1".to_string(),
                given_name: Some("Anna".to_string()),
                surname: Some("ImportName".to_string()),
                sex: "F".to_string(),
                birth_date: None,
                birth_place: None,
                death_date: None,
                death_place: None,
                uid: None,
                json_data: serde_json::json!({}),
                famc: None,
                fams: Vec::new(),
            }],
            families: Vec::new(),
            detected_version: "GEDCOM 7.0".to_string(),
            detected_encoding: "UTF-8".to_string(),
            is_gedzip: false,
            import_warnings: Vec::new(),
        };
        let merge_conflict_res = gedcom_import_merge::execute_gedcom_merge(
            &mut conn_b,
            &staged_dummy,
            &gedcom_import_merge::GedcomMergeResolution {
                file_path: String::new(),
                mappings: vec![gedcom_import_merge::PersonResolution {
                    staged_xref: "I1".to_string(),
                    target_db_id: "I1".to_string(),
                    field_choices: stale_choices,
                    extra_action: "db".to_string(),
                    expected_db_values: stale_expected,
                }],
                new_person_xrefs: Vec::new(),
                ignored_xrefs: Vec::new(),
            },
        );
        assert!(merge_conflict_res.is_err());
        assert!(merge_conflict_res.unwrap_err().contains("GEDCOM_MERGE_CONFLICT"));

        drop(conn_a);
        drop(conn_b);
        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_validate_latex_relative_subpath() {
        assert_eq!(
            validate_latex_relative_subpath("Chronik_gesamt.tex").unwrap(),
            PathBuf::from("Chronik_gesamt.tex")
        );
        assert_eq!(
            validate_latex_export_subpath("export/lineagegraph-format.tex").unwrap(),
            PathBuf::from("export").join("lineagegraph-format.tex")
        );
        assert_eq!(
            validate_latex_export_subpath("export/stammbaum/stamm_12_Weber.tex").unwrap(),
            PathBuf::from("export").join("stammbaum").join("stamm_12_Weber.tex")
        );
        assert!(validate_latex_export_subpath("main.tex").is_err());
        assert!(validate_latex_export_subpath("texte/intros/intro_I1_Weber.tex").is_err());
        assert!(validate_latex_export_subpath("export/../main.tex").is_err());

        assert_eq!(
            validate_latex_intro_subpath("texte/intros/intro_I12_Weber.tex").unwrap(),
            PathBuf::from("texte").join("intros").join("intro_I12_Weber.tex")
        );
        assert!(validate_latex_intro_subpath("texte/intros/other.tex").is_err());
        assert!(validate_latex_intro_subpath("export/stammbaum/intro_I12.tex").is_err());

        assert!(validate_latex_relative_subpath("../evil.tex").is_err());
        assert!(validate_latex_relative_subpath("Stammbaum/../evil.tex").is_err());
        assert!(validate_latex_relative_subpath("/abs.tex").is_err());
        assert!(validate_latex_relative_subpath("C:/evil.tex").is_err());
        assert!(validate_latex_relative_subpath("Stammbaum\\evil.tex").is_err());
        assert!(validate_latex_relative_subpath("Stammbaum/evil.txt").is_err());
    }

    #[test]
    fn test_latex_book_sync_prune_starter_and_intro() {
        let base_temp = std::env::temp_dir().join(format!(
            "lg_latex_2plus1_test_{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&base_temp).unwrap();

        // 1. Starter project creates main.tex & protects on second call
        let starter1 = init_latex_starter_project_impl(&base_temp, "% main v1\n", false, None).unwrap();
        assert!(starter1.created_main);
        assert!(base_temp.join("main.tex").exists());
        assert!(init_latex_starter_project_impl(&base_temp, "% main v2\n", false, None).is_err());
        assert_eq!(fs::read_to_string(base_temp.join("main.tex")).unwrap(), "% main v1\n");

        // 2. Intro file created once with lg-anchor header and never overwritten
        let intro1 = ensure_latex_intro_file_impl(
            &base_temp,
            "texte/intros/intro_I12_Weber.tex",
            "Stamm [12]",
            Some("I12"),
        )
        .unwrap();
        assert!(intro1.created);
        let initial_intro = fs::read_to_string(&intro1.file_path).unwrap();
        assert!(initial_intro.starts_with("% lg-anchor: I12\n"));

        fs::write(
            &intro1.file_path,
            "% lg-anchor: I12\nMein eigener Text.\n",
        )
        .unwrap();
        let intro2 = ensure_latex_intro_file_impl(
            &base_temp,
            "texte/intros/intro_I12_Weber.tex",
            "Stamm [12]",
            Some("I12"),
        )
        .unwrap();
        assert!(!intro2.created);
        assert_eq!(
            fs::read_to_string(&intro1.file_path).unwrap(),
            "% lg-anchor: I12\nMein eigener Text.\n"
        );

        // 3. Initial sync writes export/ files
        let sync1 = sync_latex_export_directory_impl(
            &base_temp,
            vec![
                LatexExportFilePayload {
                    file_name: "export/lineagegraph-format.tex".into(),
                    content: "% fmt\n".into(),
                },
                LatexExportFilePayload {
                    file_name: "export/stammfolge.tex".into(),
                    content: "% seq\n".into(),
                },
                LatexExportFilePayload {
                    file_name: "export/stammbaum/stamm_hauptstamm.tex".into(),
                    content: "% main\n".into(),
                },
                LatexExportFilePayload {
                    file_name: "export/stammbaum/stamm_12_Weber.tex".into(),
                    content: "% 12\n".into(),
                },
            ],
            true,
        )
        .unwrap();
        assert_eq!(sync1.written_files.len(), 4);
        assert!(sync1.deleted_files.is_empty());

        // 4. Inspect detects obsolete stamm_12_Weber.tex and existing intro + main.tex
        let insp = inspect_latex_book_directory_impl(
            &base_temp,
            vec![
                LatexBookFileCheckRequest {
                    file_name: "export/lineagegraph-format.tex".into(),
                    role: "format".into(),
                },
                LatexBookFileCheckRequest {
                    file_name: "export/stammfolge.tex".into(),
                    role: "structure".into(),
                },
                LatexBookFileCheckRequest {
                    file_name: "export/stammbaum/stamm_hauptstamm.tex".into(),
                    role: "data".into(),
                },
            ],
        )
        .unwrap();
        assert!(insp.main_tex_exists);
        assert_eq!(insp.obsolete_files, vec!["export/stammbaum/stamm_12_Weber.tex"]);
        assert_eq!(insp.existing_intro_files, vec!["texte/intros/intro_I12_Weber.tex"]);
        assert_eq!(
            insp.existing_intro_anchors,
            vec![LatexIntroAnchorDto {
                rel_path: "texte/intros/intro_I12_Weber.tex".into(),
                anchor_person_id: "I12".into(),
            }]
        );

        // 5. Second sync prunes obsolete stamm_12_Weber.tex without touching main.tex or intro
        let sync2 = sync_latex_export_directory_impl(
            &base_temp,
            vec![
                LatexExportFilePayload {
                    file_name: "export/lineagegraph-format.tex".into(),
                    content: "% fmt2\n".into(),
                },
                LatexExportFilePayload {
                    file_name: "export/stammfolge.tex".into(),
                    content: "% seq2\n".into(),
                },
                LatexExportFilePayload {
                    file_name: "export/stammbaum/stamm_hauptstamm.tex".into(),
                    content: "% main2\n".into(),
                },
            ],
            true,
        )
        .unwrap();
        assert_eq!(sync2.deleted_files, vec!["export/stammbaum/stamm_12_Weber.tex"]);
        assert!(!base_temp.join("export/stammbaum/stamm_12_Weber.tex").exists());
        assert_eq!(fs::read_to_string(base_temp.join("main.tex")).unwrap(), "% main v1\n");
        assert_eq!(
            fs::read_to_string(&intro1.file_path).unwrap(),
            "% lg-anchor: I12\nMein eigener Text.\n"
        );

        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_latex_master_detection_and_custom_starter_filename() {
        let base_temp = std::env::temp_dir().join(format!(
            "lineagegraph_latex_master_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(base_temp.join("texte/intros")).unwrap();

        // 1. Hilfs-tex-Dateien im Stammordner mit auskommentiertem \input sind KEINE Master-Dateien
        fs::write(
            base_temp.join("notizen.tex"),
            "% Kommentarzeile\n% \\input{export/stammfolge}\n% \\input{export/stammfolge.tex}\nNur Notizen.\n",
        )
        .unwrap();
        // Unterordner-tex darf nicht als Top-Level-Master gewertet werden
        fs::write(
            base_temp.join("texte/intros/intro_test.tex"),
            "% lg-master\n\\input{export/stammfolge}\n",
        )
        .unwrap();

        let insp_none = inspect_latex_book_directory_impl(&base_temp, vec![]).unwrap();
        assert!(!insp_none.main_tex_exists);
        assert_eq!(insp_none.master_tex_name, None);
        assert!(insp_none.detected_master_files.is_empty());

        // 2. Umbenannte Master-Datei via aktivem \input{export/stammfolge}
        fs::write(
            base_temp.join("familienbuch_beispiel.tex"),
            "\\documentclass{scrbook}\n\\begin{document}\n  \\input{export/stammfolge} % Auto-Sync\n\\end{document}\n",
        )
        .unwrap();
        let insp_input = inspect_latex_book_directory_impl(&base_temp, vec![]).unwrap();
        assert!(insp_input.main_tex_exists);
        assert_eq!(insp_input.master_tex_name.as_deref(), Some("familienbuch_beispiel.tex"));
        assert_eq!(insp_input.detected_master_files, vec!["familienbuch_beispiel.tex"]);

        // 3. Umbenannte Master-Datei via % lg-master Header-Marker (ohne \input)
        fs::remove_file(base_temp.join("familienbuch_beispiel.tex")).unwrap();
        fs::write(
            base_temp.join("chronik_marker.tex"),
            "% lg-master\n\\documentclass{scrbook}\n\\begin{document}\nEntwurf\n\\end{document}\n",
        )
        .unwrap();
        let insp_marker = inspect_latex_book_directory_impl(&base_temp, vec![]).unwrap();
        assert!(insp_marker.main_tex_exists);
        assert_eq!(insp_marker.master_tex_name.as_deref(), Some("chronik_marker.tex"));
        assert_eq!(insp_marker.detected_master_files, vec!["chronik_marker.tex"]);

        // 4. Einmal-Export respektiert erkannte umbenannte Master-Datei und legt kein zweites main.tex an
        let oneshot = export_latex_one_shot_bundle_impl(
            &base_temp,
            vec![LatexExportFilePayload {
                file_name: "export/stammfolge.tex".into(),
                content: "% seq\n".into(),
            }],
            "% starter main\n",
        )
        .unwrap();
        assert!(!base_temp.join("main.tex").exists());
        assert_eq!(oneshot.skipped_protected_files, vec!["chronik_marker.tex"]);

        // 5. Mehrere Master-Dateien + Priorität main.tex
        fs::write(
            base_temp.join("familienbuch_zwei.tex"),
            "\\documentclass{scrbook}\n\\input{export/stammfolge.tex}\n",
        )
        .unwrap();
        let insp_multi_no_main = inspect_latex_book_directory_impl(&base_temp, vec![]).unwrap();
        assert_eq!(
            insp_multi_no_main.detected_master_files,
            vec!["chronik_marker.tex", "familienbuch_zwei.tex"]
        );
        assert_eq!(insp_multi_no_main.master_tex_name.as_deref(), Some("chronik_marker.tex"));

        // main.tex hat stets Priorität 1
        fs::write(base_temp.join("main.tex"), "\\documentclass{scrbook}\n").unwrap();
        let insp_with_main = inspect_latex_book_directory_impl(&base_temp, vec![]).unwrap();
        assert_eq!(insp_with_main.master_tex_name.as_deref(), Some("main.tex"));
        assert_eq!(
            insp_with_main.detected_master_files,
            vec!["main.tex", "chronik_marker.tex", "familienbuch_zwei.tex"]
        );

        // 6. Starter-Projekt mit eigenem Dateinamen + Pfadschutz
        assert!(init_latex_starter_project_impl(&base_temp, "% x", false, Some("../evil.tex")).is_err());
        assert!(init_latex_starter_project_impl(&base_temp, "% x", false, Some("sub/book.tex")).is_err());
        assert!(init_latex_starter_project_impl(&base_temp, "% x", false, Some("book.txt")).is_err());
        let custom_starter = init_latex_starter_project_impl(
            &base_temp,
            "% lg-master\n",
            false,
            Some("band_2_beispiel.tex"),
        )
        .unwrap();
        assert!(custom_starter.created_main);
        assert!(base_temp.join("band_2_beispiel.tex").exists());
        assert!(init_latex_starter_project_impl(
            &base_temp,
            "% overwrite",
            false,
            Some("band_2_beispiel.tex"),
        )
        .is_err());

        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_latex_book_config_sqlite_roundtrip() {
        let conn = db::init_in_memory_database().unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', '@I1@', 'Johann', 'Weber', 'M', '{}')",
            [],
        )
        .unwrap();

        assert!(get_latex_book_config_from_conn(&conn, "I1").unwrap().is_none());

        let cfg = LatexBookConfigDto {
            root_person_id: "I1".into(),
            selected_branch_ids_json: "[\"I12\",\"I121\"]".into(),
            excluded_branch_ids_json: "[\"I121\"]".into(),
            branches_migrated: true,
            lineage_policy: "patrilinear".into(),
            template_id: "builtin_book_classic".into(),
            template_config_json: Some("{\"indentStepEm\":1.4,\"showGenerationBadge\":false}".into()),
            max_generations: 18,
            include_ancestors_block: true,
            export_locale: "de".into(),
            book_title: "Chronik Weber".into(),
            book_subtitle: "Familienbuch".into(),
            updated_at: "2026-12-07T16:00:00Z".into(),
        };
        save_latex_book_config_to_conn(&conn, &cfg).unwrap();

        let loaded = get_latex_book_config_from_conn(&conn, "I1").unwrap().unwrap();
        assert_eq!(loaded.selected_branch_ids_json, "[\"I12\",\"I121\"]");
        assert_eq!(loaded.excluded_branch_ids_json, "[\"I121\"]");
        assert!(loaded.branches_migrated);
        assert_eq!(
            loaded.template_config_json.as_deref(),
            Some("{\"indentStepEm\":1.4,\"showGenerationBadge\":false}")
        );
        assert_eq!(loaded.max_generations, 18);
        assert!(loaded.include_ancestors_block);
        assert_eq!(loaded.book_title, "Chronik Weber");
    }

    #[test]
    fn test_latex_book_config_migration_adds_template_config_json() {
        let tmp_db = std::env::temp_dir().join(format!(
            "lg_latex_migrate_test_{}.db",
            uuid::Uuid::new_v4().simple()
        ));
        {
            let conn = rusqlite::Connection::open(&tmp_db).unwrap();
            conn.execute_batch(
                "CREATE TABLE individuals (id TEXT PRIMARY KEY, xref_id TEXT NOT NULL, given_name TEXT, surname TEXT, sex TEXT, henry_code TEXT, generation INTEGER DEFAULT 0, json_data TEXT NOT NULL);
                 CREATE TABLE latex_book_configs (
                    root_person_id TEXT PRIMARY KEY,
                    selected_branch_ids_json TEXT NOT NULL DEFAULT '[]',
                    lineage_policy TEXT NOT NULL DEFAULT 'patrilinear',
                    template_id TEXT NOT NULL DEFAULT 'builtin_book_classic',
                    max_generations INTEGER NOT NULL DEFAULT 20,
                    include_ancestors_block INTEGER NOT NULL DEFAULT 0,
                    export_locale TEXT NOT NULL DEFAULT 'auto',
                    book_title TEXT NOT NULL DEFAULT '',
                    book_subtitle TEXT NOT NULL DEFAULT '',
                    updated_at TEXT NOT NULL
                 );
                 INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', '@I1@', 'Johann', 'Weber', 'M', '{}');
                 INSERT INTO latex_book_configs (root_person_id, updated_at) VALUES ('I1', '2026-01-01T00:00:00Z');",
            )
            .unwrap();
        }

        // Re-opening via init_database must migrate latex_book_configs cleanly
        let conn = db::init_database(&tmp_db).unwrap();
        let loaded = get_latex_book_config_from_conn(&conn, "I1").unwrap().unwrap();
        assert!(loaded.template_config_json.is_none());
        let mut updated = loaded;
        updated.template_config_json = Some("{\"entrySpacingEm\":0.8}".into());
        save_latex_book_config_to_conn(&conn, &updated).unwrap();
        let reloaded = get_latex_book_config_from_conn(&conn, "I1").unwrap().unwrap();
        assert_eq!(reloaded.template_config_json.as_deref(), Some("{\"entrySpacingEm\":0.8}"));

        drop(conn);
        let _ = fs::remove_file(&tmp_db);
        let _ = fs::remove_file(format!("{}-wal", tmp_db.to_string_lossy()));
        let _ = fs::remove_file(format!("{}-shm", tmp_db.to_string_lossy()));
    }

    #[test]
    fn test_lineage_branches_crud_and_unique_constraint() {
        let conn = db::init_in_memory_database().unwrap();
        conn.execute_batch(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES
                ('I1', '@I1@', 'Johann', 'Weber', 'M', '{}'),
                ('I12', '@I12@', 'Bernard', 'Weber', 'M', '{}'),
                ('I121', '@I121@', 'Heinrich', 'Weber', 'M', '{}');",
        )
        .unwrap();

        let created = upsert_lineage_branch_in_conn(
            &conn,
            &UpsertLineageBranchInput {
                id: None,
                root_person_id: "I1".into(),
                anchor_person_id: "I12".into(),
                name: "Dülmener Linie".into(),
                short_code: "DÜL".into(),
                color: "#2563eb".into(),
                notes: "Erster Stamm".into(),
            },
        )
        .unwrap();
        assert_eq!(created.name, "Dülmener Linie");

        // Second upsert for same (root, anchor) updates existing row rather than inserting duplicate
        let updated = upsert_lineage_branch_in_conn(
            &conn,
            &UpsertLineageBranchInput {
                id: Some("ignored-id-on-conflict".into()),
                root_person_id: "I1".into(),
                anchor_person_id: "I12".into(),
                name: "Dülmener Hauptlinie".into(),
                short_code: "DÜL2".into(),
                color: "#0d9488".into(),
                notes: "Aktualisiert".into(),
            },
        )
        .unwrap();
        assert_eq!(updated.id, created.id);
        assert_eq!(updated.name, "Dülmener Hauptlinie");
        assert_eq!(updated.short_code, "DÜL2");

        // Bulk create ignores duplicate I12, ignores self I1, adds I121
        let list = bulk_create_lineage_branches_in_conn(
            &conn,
            &BulkCreateLineageBranchesInput {
                root_person_id: "I1".into(),
                anchor_person_ids: vec!["I1".into(), "I12".into(), "I121".into(), "MISSING".into()],
            },
        )
        .unwrap();
        assert_eq!(list.len(), 2);

        // Delete I121
        let sub = list.iter().find(|b| b.anchor_person_id == "I121").unwrap();
        delete_lineage_branch_in_conn(&conn, &sub.id).unwrap();
        let after_del = get_lineage_branches_from_conn(&conn, Some("I1")).unwrap();
        assert_eq!(after_del.len(), 1);
        assert_eq!(after_del[0].anchor_person_id, "I12");
    }

    #[test]
    fn test_lineage_branches_migration_from_latex_book_configs() {
        let tmp_db = std::env::temp_dir().join(format!(
            "lg_branch_migrate_{}.db",
            uuid::Uuid::new_v4().simple()
        ));
        {
            let conn = rusqlite::Connection::open(&tmp_db).unwrap();
            conn.execute_batch(
                "CREATE TABLE individuals (id TEXT PRIMARY KEY, xref_id TEXT NOT NULL, given_name TEXT, surname TEXT, sex TEXT, henry_code TEXT, generation INTEGER DEFAULT 0, json_data TEXT NOT NULL);
                 CREATE TABLE latex_book_configs (
                    root_person_id TEXT PRIMARY KEY,
                    selected_branch_ids_json TEXT NOT NULL DEFAULT '[]',
                    lineage_policy TEXT NOT NULL DEFAULT 'patrilinear',
                    template_id TEXT NOT NULL DEFAULT 'builtin_book_classic',
                    max_generations INTEGER NOT NULL DEFAULT 20,
                    include_ancestors_block INTEGER NOT NULL DEFAULT 0,
                    export_locale TEXT NOT NULL DEFAULT 'auto',
                    book_title TEXT NOT NULL DEFAULT '',
                    book_subtitle TEXT NOT NULL DEFAULT '',
                    updated_at TEXT NOT NULL
                 );
                 INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES
                    ('I1', '@I1@', 'Johann', 'Weber', 'M', '{}'),
                    ('I12', '@I12@', 'Bernard', 'Weber', 'M', '{}'),
                    ('I13', '@I13@', 'Hermann', 'Weber', 'M', '{}');
                 INSERT INTO latex_book_configs (root_person_id, selected_branch_ids_json, updated_at)
                 VALUES ('I1', '[\"I12\",\"I13\"]', '2026-10-01T10:00:00Z');",
            )
            .unwrap();
        }

        // First init_database runs migration: moves I12 & I13 into lineage_branches and marks branches_migrated = 1
        let conn1 = db::init_database(&tmp_db).unwrap();
        let migrated = get_lineage_branches_from_conn(&conn1, Some("I1")).unwrap();
        assert_eq!(migrated.len(), 2);
        let cfg = get_latex_book_config_from_conn(&conn1, "I1").unwrap().unwrap();
        assert!(cfg.branches_migrated);

        // User deletes branch I13
        let b13 = migrated.iter().find(|b| b.anchor_person_id == "I13").unwrap();
        delete_lineage_branch_in_conn(&conn1, &b13.id).unwrap();
        drop(conn1);

        // Re-opening DB must NOT resurrect deleted branch I13 because branches_migrated = 1
        let conn2 = db::init_database(&tmp_db).unwrap();
        let after_reopen = get_lineage_branches_from_conn(&conn2, Some("I1")).unwrap();
        assert_eq!(after_reopen.len(), 1);
        assert_eq!(after_reopen[0].anchor_person_id, "I12");

        drop(conn2);
        let _ = fs::remove_file(&tmp_db);
        let _ = fs::remove_file(format!("{}-wal", tmp_db.to_string_lossy()));
        let _ = fs::remove_file(format!("{}-shm", tmp_db.to_string_lossy()));
    }

    #[test]
    fn test_lineage_branches_cascades_on_rename_merge_delete() {
        let mut conn = db::init_in_memory_database().unwrap();
        conn.execute_batch(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES
                ('I1', '@I1@', 'Johann', 'Weber', 'M', '{}'),
                ('I12', '@I12@', 'Bernard', 'Weber', 'M', '{}'),
                ('I12_DUP', '@I12_DUP@', 'Bernard', 'Weber', 'M', '{}'),
                ('I13', '@I13@', 'Hermann', 'Weber', 'M', '{}');",
        )
        .unwrap();

        upsert_lineage_branch_in_conn(
            &conn,
            &UpsertLineageBranchInput {
                id: None,
                root_person_id: "I1".into(),
                anchor_person_id: "I12".into(),
                name: "Zielstamm".into(),
                short_code: "Z".into(),
                color: "".into(),
                notes: "".into(),
            },
        )
        .unwrap();
        upsert_lineage_branch_in_conn(
            &conn,
            &UpsertLineageBranchInput {
                id: None,
                root_person_id: "I1".into(),
                anchor_person_id: "I12_DUP".into(),
                name: "Duplikatstamm".into(),
                short_code: "".into(),
                color: "".into(),
                notes: "".into(),
            },
        )
        .unwrap();
        upsert_lineage_branch_in_conn(
            &conn,
            &UpsertLineageBranchInput {
                id: None,
                root_person_id: "I1".into(),
                anchor_person_id: "I13".into(),
                name: "Dritter Stamm".into(),
                short_code: "".into(),
                color: "".into(),
                notes: "".into(),
            },
        )
        .unwrap();

        // Merge I12_DUP -> I12 must preserve Zielstamm and remove conflicting duplicate cleanly
        let merge_fields = PersonMergeFieldsDto {
            given_name: None,
            surname: None,
            sex: None,
            birth_date: None,
            birth_place: None,
            death_date: None,
            death_place: None,
            parent_family_source: "target".into(),
            spouse_resolutions: vec![],
            selected_event_ids: vec![],
            audit_note: None,
        };
        merge_persons_internal(&mut conn, "I12", "I12_DUP", &merge_fields).unwrap();
        let after_merge = get_lineage_branches_from_conn(&conn, Some("I1")).unwrap();
        assert_eq!(after_merge.len(), 2);
        assert!(after_merge.iter().any(|b| b.anchor_person_id == "I12" && b.name == "Zielstamm"));

        // Rename I13 -> I13_NEW cascades to lineage_branches
        {
            let tx = db::begin_write_tx(&mut conn).unwrap();
            rename_person_references(&tx, "I13", "I13_NEW", true).unwrap();
            tx.commit().unwrap();
        }
        let after_rename = get_lineage_branches_from_conn(&conn, Some("I1")).unwrap();
        assert!(after_rename.iter().any(|b| b.anchor_person_id == "I13_NEW" && b.name == "Dritter Stamm"));

        // Batch delete I13_NEW removes its branch row cleanly
        delete_persons_batch_internal(&mut conn, &["I13_NEW".into()]).unwrap();
        let after_delete = get_lineage_branches_from_conn(&conn, Some("I1")).unwrap();
        assert_eq!(after_delete.len(), 1);
        assert_eq!(after_delete[0].anchor_person_id, "I12");
    }

    #[test]
    fn test_remove_root_ancestor_preserves_or_deletes_branches_and_cleanup() {
        let conn = db::init_in_memory_database().unwrap();
        conn.execute_batch(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES
                ('I1', '@I1@', 'Johann', 'Weber', 'M', '{}'),
                ('I2', '@I2@', 'Anton', 'Meyer', 'M', '{}'),
                ('I12', '@I12@', 'Bernard', 'Weber', 'M', '{}'),
                ('I22', '@I22@', 'Josef', 'Meyer', 'M', '{}');
             INSERT INTO root_ancestors (person_id, starting_code) VALUES ('I1', '1'), ('I2', '1');",
        )
        .unwrap();

        upsert_lineage_branch_in_conn(
            &conn,
            &UpsertLineageBranchInput {
                id: None,
                root_person_id: "I1".into(),
                anchor_person_id: "I12".into(),
                name: "Weber Dülmen".into(),
                short_code: "".into(),
                color: "".into(),
                notes: "".into(),
            },
        )
        .unwrap();
        upsert_lineage_branch_in_conn(
            &conn,
            &UpsertLineageBranchInput {
                id: None,
                root_person_id: "I2".into(),
                anchor_person_id: "I22".into(),
                name: "Meyer Ahaus".into(),
                short_code: "".into(),
                color: "".into(),
                notes: "".into(),
            },
        )
        .unwrap();

        // Removing I1 with delete_branches=false preserves branch as orphaned
        remove_root_ancestor_in_conn(&conn, "I1", false).unwrap();
        assert_eq!(get_lineage_branches_from_conn(&conn, Some("I1")).unwrap().len(), 1);

        // Removing I2 with delete_branches=true deletes I2's branches immediately
        remove_root_ancestor_in_conn(&conn, "I2", true).unwrap();
        assert_eq!(get_lineage_branches_from_conn(&conn, Some("I2")).unwrap().len(), 0);

        // Orphaned cleanup removes remaining orphaned branches under I1
        let cleaned = cleanup_orphaned_lineage_branches_in_conn(&conn, None, None).unwrap();
        assert_eq!(cleaned, 1);
        assert_eq!(get_lineage_branches_from_conn(&conn, None).unwrap().len(), 0);
    }

    #[test]
    fn test_root_ancestor_metadata_and_migration() {
        let tmp_db = std::env::temp_dir().join(format!(
            "lg_root_meta_{}.db",
            uuid::Uuid::new_v4().simple()
        ));
        {
            let conn = rusqlite::Connection::open(&tmp_db).unwrap();
            conn.execute_batch(
                "CREATE TABLE individuals (id TEXT PRIMARY KEY, xref_id TEXT NOT NULL, given_name TEXT, surname TEXT, sex TEXT, henry_code TEXT, generation INTEGER DEFAULT 0, json_data TEXT NOT NULL);
                 CREATE TABLE root_ancestors (
                    person_id TEXT PRIMARY KEY,
                    starting_code TEXT NOT NULL
                 );
                 INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES
                    ('I1', '@I1@', 'Johann', 'Weber', 'M', '{}');
                 INSERT INTO root_ancestors (person_id, starting_code) VALUES ('I1', '1');",
            )
            .unwrap();
        }

        let conn = db::init_database(&tmp_db).unwrap();
        let initial = get_root_ancestors_from_conn(&conn).unwrap();
        assert_eq!(initial.len(), 1);
        assert_eq!(initial[0].name, "");

        let updated = update_root_ancestor_metadata_in_conn(
            &conn,
            "I1",
            "Hofstamm Dülmen",
            "HAUPT",
            "#1d4ed8",
            "Ältester bekannter Hofstamm",
        )
        .unwrap();
        assert_eq!(updated.name, "Hofstamm Dülmen");
        assert_eq!(updated.short_code, "HAUPT");
        assert_eq!(updated.color, "#1d4ed8");
        assert_eq!(updated.notes, "Ältester bekannter Hofstamm");

        let reloaded = get_root_ancestors_from_conn(&conn).unwrap();
        assert_eq!(reloaded[0].name, "Hofstamm Dülmen");
        assert_eq!(reloaded[0].short_code, "HAUPT");

        drop(conn);
        let _ = fs::remove_file(&tmp_db);
        let _ = fs::remove_file(format!("{}-wal", tmp_db.to_string_lossy()));
        let _ = fs::remove_file(format!("{}-shm", tmp_db.to_string_lossy()));
    }

    #[test]
    fn test_resolve_and_persist_last_active_tree() {
        let base_temp = std::env::temp_dir().join(format!(
            "lg_last_tree_test_{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&base_temp).unwrap();

        // Legacy storage_config.json without last_active_tree deserializes cleanly
        fs::write(
            storage_config_path(&base_temp),
            r#"{"custom_data_dir":"D:\\Genealogy"}"#,
        )
        .unwrap();
        let legacy = load_storage_config(&base_temp);
        assert_eq!(legacy.custom_data_dir.as_deref(), Some("D:\\Genealogy"));
        assert_eq!(legacy.last_active_tree, None);

        // Persisting last_active_tree preserves custom_data_dir
        persist_last_active_tree(&base_temp, Some("chronik_a"));
        let updated = load_storage_config(&base_temp);
        assert_eq!(updated.custom_data_dir.as_deref(), Some("D:\\Genealogy"));
        assert_eq!(updated.last_active_tree.as_deref(), Some("chronik_a"));

        // Startup resolution prefers last_active_tree when present
        let trees = vec![
            "alpha".to_string(),
            "chronik_a".to_string(),
            "zeta".to_string(),
        ];
        assert_eq!(
            resolve_initial_tree_name(&trees, updated.last_active_tree.as_deref()),
            Some("chronik_a".to_string())
        );

        // Falls back to lexicographically first tree if last_active_tree was removed or blank
        assert_eq!(
            resolve_initial_tree_name(&trees, Some("deleted_tree")),
            Some("alpha".to_string())
        );
        assert_eq!(
            resolve_initial_tree_name(&trees, Some("  ")),
            Some("alpha".to_string())
        );
        assert_eq!(
            resolve_initial_tree_name(&trees, None),
            Some("alpha".to_string())
        );

        // Empty tree list yields None
        assert_eq!(
            resolve_initial_tree_name(&[], Some("chronik_a")),
            None
        );

        // Clearing last_active_tree stores None while preserving custom_data_dir
        persist_last_active_tree(&base_temp, None);
        let cleared = load_storage_config(&base_temp);
        assert_eq!(cleared.custom_data_dir.as_deref(), Some("D:\\Genealogy"));
        assert_eq!(cleared.last_active_tree, None);

        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_unmarried_partnership_gedcom7_roundtrip() {
        let base_temp = std::env::temp_dir().join(format!(
            "lg_unmarried_rt_{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&base_temp).unwrap();
        let ged_path = base_temp.join("unmarried.ged");
        let db_path = base_temp.join("unmarried.db");

        let ged_content = "0 HEAD\n\
1 GEDC\n\
2 VERS 7.0\n\
0 @I1@ INDI\n\
1 NAME Max /Mustermann/\n\
1 SEX M\n\
1 FAMS @F1@\n\
1 FAMS @F2@\n\
1 FAMS @F3@\n\
0 @I2@ INDI\n\
1 NAME Anna /Beispiel/\n\
1 SEX F\n\
1 FAMS @F1@\n\
0 @I3@ INDI\n\
1 NAME Lisa /Muster/\n\
1 SEX F\n\
1 FAMS @F2@\n\
0 @I4@ INDI\n\
1 NAME Clara /Unbekannt/\n\
1 SEX F\n\
1 FAMS @F3@\n\
0 @F1@ FAM\n\
1 HUSB @I1@\n\
1 WIFE @I2@\n\
1 NO MARR\n\
1 EVEN\n\
2 TYPE Separation\n\
2 DATE 10 MAY 2018\n\
0 @F2@ FAM\n\
1 HUSB @I1@\n\
1 WIFE @I3@\n\
1 NO MARR\n\
1 EVEN\n\
2 TYPE Trennung\n\
0 @F3@ FAM\n\
1 HUSB @I1@\n\
1 WIFE @I4@\n\
0 TRLR\n";
        fs::write(&ged_path, ged_content).unwrap();

        let mut conn = db::init_database(&db_path).unwrap();
        parser::import_gedcom(&mut conn, &ged_path).unwrap();

        let persons = get_all_persons_internal(&conn).unwrap();
        let max = persons.iter().find(|p| p.id == "I1").unwrap();
        let sp_f1 = max.spouses.iter().find(|s| s.id == "I2").unwrap();
        assert!(sp_f1.is_unmarried);
        assert!(sp_f1.is_separated);
        assert_eq!(sp_f1.separation_date.as_deref(), Some("10 MAY 2018"));
        assert!(!sp_f1.is_divorced);

        let sp_f2 = max.spouses.iter().find(|s| s.id == "I3").unwrap();
        assert!(sp_f2.is_unmarried);
        assert!(sp_f2.is_separated);
        assert_eq!(sp_f2.separation_date, None);

        // FAM ohne MARR und ohne NO MARR bleibt standardmäßig is_unmarried = false
        let sp_f3 = max.spouses.iter().find(|s| s.id == "I4").unwrap();
        assert!(!sp_f3.is_unmarried);
        assert!(!sp_f3.is_separated);

        // GEDCOM-7.0-Export prüfen
        let (exported, _, _) =
            gedcom_export::generate_gedcom(&conn, &gedcom_export::GedcomExportScope::All).unwrap();
        let f1_start = exported.find("0 @F1@ FAM").unwrap();
        let f2_start = exported.find("0 @F2@ FAM").unwrap();
        let f3_start = exported.find("0 @F3@ FAM").unwrap();
        let f1_block = &exported[f1_start..f2_start];
        let f2_block = &exported[f2_start..f3_start];
        let f3_block = &exported[f3_start..];

        assert_eq!(f1_block.matches("1 NO MARR").count(), 1);
        assert!(!f1_block.contains("1 MARR"));
        assert!(!f1_block.contains("1 DIV"));
        assert!(f1_block.contains("1 EVEN"));
        assert!(f1_block.contains("2 TYPE Separation"));
        assert!(f1_block.contains("2 DATE 10 MAY 2018"));

        assert_eq!(f2_block.matches("1 NO MARR").count(), 1);
        assert!(f2_block.contains("1 EVEN"));

        assert!(!f3_block.contains("1 NO MARR"));

        drop(conn);
        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_unmarried_partnership_legacy_55_fallbacks() {
        let base_temp = std::env::temp_dir().join(format!(
            "lg_unmarried_legacy_{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&base_temp).unwrap();
        let ged_path = base_temp.join("legacy55.ged");

        let ged_content = "0 HEAD\n\
1 GEDC\n\
2 VERS 5.5.1\n\
1 CHAR UTF-8\n\
0 @I1@ INDI\n\
1 NAME Hans /Alt/\n\
0 @I2@ INDI\n\
1 NAME Grete /Alt/\n\
0 @I3@ INDI\n\
1 NAME Eva /Neu/\n\
0 @F1@ FAM\n\
1 HUSB @I1@\n\
1 WIFE @I2@\n\
1 _STAT NOT MARRIED\n\
0 @F2@ FAM\n\
1 HUSB @I1@\n\
1 WIFE @I3@\n\
1 MARR\n\
2 TYPE nichtehelich\n\
0 TRLR\n";
        fs::write(&ged_path, ged_content).unwrap();

        let parsed = gedcom_core::parse_gedcom_file(&ged_path).unwrap();
        let f1 = parsed.families.iter().find(|f| f.xref == "F1").unwrap();
        let f2 = parsed.families.iter().find(|f| f.xref == "F2").unwrap();
        assert!(f1.is_unmarried);
        assert!(f2.is_unmarried);

        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_unmarried_to_marriage_transition_preserves_children() {
        let base_temp = std::env::temp_dir().join(format!(
            "lg_unmarried_trans_{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&base_temp).unwrap();
        let ged_path = base_temp.join("transition.ged");
        let db_path = base_temp.join("transition.db");

        let ged_content = "0 HEAD\n\
1 GEDC\n\
2 VERS 7.0\n\
0 @I1@ INDI\n\
1 NAME Paul /Test/\n\
1 SEX M\n\
1 FAMS @F1@\n\
0 @I2@ INDI\n\
1 NAME Mia /Test/\n\
1 SEX F\n\
1 FAMS @F1@\n\
0 @I3@ INDI\n\
1 NAME Emil /Test/\n\
1 SEX M\n\
1 FAMC @F1@\n\
0 @F1@ FAM\n\
1 HUSB @I1@\n\
1 WIFE @I2@\n\
1 CHIL @I3@\n\
1 NO MARR\n\
1 EVEN\n\
2 TYPE Separation\n\
2 DATE 2019\n\
0 TRLR\n";
        fs::write(&ged_path, ged_content).unwrap();

        let mut conn = db::init_database(&db_path).unwrap();
        parser::import_gedcom(&mut conn, &ged_path).unwrap();

        // Übergang von nicht-ehelich -> spätere Heirat auf derselben FAM
        update_family_partnership_internal(
            &mut conn,
            "F1",
            Some("15 JUN 2022".to_string()),
            Some("Münster".to_string()),
            Some("Standesamtlich".to_string()),
            None,
            false,
            false,
            false,
            None,
        )
        .unwrap();

        // NO MARR und Separation-Event müssen aus events entfernt sein
        let no_marr_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM events WHERE owner_id = 'F1' AND owner_type = 'FAM' AND event_kind = 'non_event' AND UPPER(tag) = 'MARR'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(no_marr_count, 0);

        let sep_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM events WHERE owner_id = 'F1' AND owner_type = 'FAM' AND UPPER(tag) = 'EVEN' AND LOWER(COALESCE(event_type, '')) IN ('separation', 'trennung')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(sep_count, 0);

        // Export muss 1 MARR enthalten, KEIN 1 NO MARR und unveränderte CHIL-Verknüpfung
        let (exported, _, _) =
            gedcom_export::generate_gedcom(&conn, &gedcom_export::GedcomExportScope::All).unwrap();
        let f1_start = exported.find("0 @F1@ FAM").unwrap();
        let f1_block = &exported[f1_start..];
        assert!(!f1_block.contains("1 NO MARR"));
        assert!(!f1_block.contains("2 TYPE Separation"));
        assert!(f1_block.contains("1 MARR"));
        assert!(f1_block.contains("2 DATE 15 JUN 2022"));
        assert!(f1_block.contains("2 PLAC Münster"));
        assert!(f1_block.contains("1 CHIL @I3@"));

        drop(conn);
        let _ = fs::remove_dir_all(&base_temp);
    }

    #[test]
    fn test_link_spouses_unmarried_creates_no_marr() {
        let mut conn = db::init_in_memory_database().unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Max', 'Muster', 'M', '{}')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', 'I2', 'Lisa', 'Beispiel', 'F', '{}')",
            [],
        )
        .unwrap();

        link_spouses_internal(&mut conn, "I1", "I2", true).unwrap();

        let (fam_id, is_unmarried): (String, i64) = conn
            .query_row(
                "SELECT id, is_unmarried FROM families WHERE husband_id = 'I1' AND wife_id = 'I2'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(is_unmarried, 1);

        let no_marr_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM events WHERE owner_id = ?1 AND owner_type = 'FAM' AND event_kind = 'non_event' AND UPPER(tag) = 'MARR'",
                [&fam_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(no_marr_count, 1);
    }

    #[test]
    fn test_add_person_unmarried_partner_creates_no_marr() {
        let mut conn = db::init_in_memory_database().unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I1', 'I1', 'Paul', 'Schmidt', 'M', '{}')",
            [],
        )
        .unwrap();

        let new_id = add_person_internal(
            &mut conn,
            Some("I1".to_string()),
            Some("unmarried_partner".to_string()),
            "Clara".to_string(),
            "Weber".to_string(),
            "F".to_string(),
            None,
            None,
            None,
            None,
            None,
            true,
            false,
        )
        .unwrap();

        let (fam_id, is_unmarried): (String, i64) = conn
            .query_row(
                "SELECT id, is_unmarried FROM families WHERE husband_id = 'I1' AND wife_id = ?1",
                [&new_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(is_unmarried, 1);

        let no_marr_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM events WHERE owner_id = ?1 AND owner_type = 'FAM' AND event_kind = 'non_event' AND UPPER(tag) = 'MARR'",
                [&fam_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(no_marr_count, 1);
    }

    #[test]
    fn test_alt_name_without_primary_row_summary_and_gedcom7_export() {
        let conn = db::init_in_memory_database().unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
             VALUES ('I1', 'I1', 'Anna', 'Schmidt', 'F', '{}')",
            [],
        )
        .unwrap();

        // Person hat KEINE is_primary=1-Zeile in person_names und erhält einen Alternativnamen (MAIDEN)
        upsert_person_name_internal(
            &conn,
            "I1",
            PersonNameDto {
                id: String::new(),
                is_primary: false,
                full_value: None,
                name_type: Some("MAIDEN".to_string()),
                type_phrase: None,
                given_name: Some("Anna".to_string()),
                surname: Some("Müller".to_string()),
                prefix: None,
                nickname: Some("Ännchen".to_string()),
                surname_prefix: None,
                suffix: None,
                lang: None,
            },
        )
        .unwrap();

        // 1. alt_names_summary muss sowohl den Spitznamen als auch den Geburtsnamen enthalten
        let persons = get_all_persons_internal(&conn).unwrap();
        let anna = persons.iter().find(|p| p.id == "I1").unwrap();
        let summary = anna.alt_names_summary.as_deref().unwrap_or("");
        assert!(
            summary.contains("geb. Anna Müller"),
            "alt_names_summary sollte 'geb. Anna Müller' enthalten, war: {}",
            summary
        );
        assert!(
            summary.contains("\"Ännchen\""),
            "alt_names_summary sollte '\"Ännchen\"' enthalten, war: {}",
            summary
        );

        // 2. GEDCOM-7.0-Export muss ZUERST den Primärnamen aus individuals und DANACH den zweiten 1 NAME + 2 TYPE MAIDEN ausgeben
        let (exported, _, _) =
            gedcom_export::generate_gedcom(&conn, &gedcom_export::GedcomExportScope::All).unwrap();
        let primary_pos = exported
            .find("1 NAME Anna /Schmidt/")
            .expect("Primärname aus individuals muss im GEDCOM-7.0-Export enthalten sein");
        let maiden_pos = exported
            .find("1 NAME Anna /Müller/")
            .expect("Alternativname aus person_names muss im GEDCOM-7.0-Export enthalten sein");
        assert!(
            primary_pos < maiden_pos,
            "Primärname muss vor dem Alternativnamen exportiert werden"
        );
        assert!(exported[maiden_pos..].contains("2 TYPE MAIDEN"));
        assert!(exported[maiden_pos..].contains("2 NICK Ännchen"));

        // 3. Person.alt_names DTO-Liste muss den Alternativnamen vollständig enthalten
        assert_eq!(anna.alt_names.len(), 1);
        assert!(!anna.alt_names[0].is_primary);
        assert_eq!(anna.alt_names[0].name_type.as_deref(), Some("MAIDEN"));
        assert_eq!(anna.alt_names[0].given_name.as_deref(), Some("Anna"));
        assert_eq!(anna.alt_names[0].surname.as_deref(), Some("Müller"));
        assert_eq!(anna.alt_names[0].nickname.as_deref(), Some("Ännchen"));

        // Primärname ohne Spitzname darf NICHT in alt_names landen, aber ein OTHER-Name mit type_phrase schon
        upsert_person_name_internal(
            &conn,
            "I1",
            PersonNameDto {
                id: String::new(),
                is_primary: true,
                full_value: Some("Anna /Schmidt/".to_string()),
                name_type: None,
                type_phrase: None,
                given_name: Some("Anna".to_string()),
                surname: Some("Schmidt".to_string()),
                prefix: None,
                nickname: None,
                surname_prefix: None,
                suffix: None,
                lang: None,
            },
        )
        .unwrap();
        upsert_person_name_internal(
            &conn,
            "I1",
            PersonNameDto {
                id: String::new(),
                is_primary: false,
                full_value: Some("Anna /Schulte/".to_string()),
                name_type: Some("OTHER".to_string()),
                type_phrase: Some("Hofname".to_string()),
                given_name: Some("Anna".to_string()),
                surname: Some("Schulte".to_string()),
                prefix: None,
                nickname: None,
                surname_prefix: None,
                suffix: None,
                lang: None,
            },
        )
        .unwrap();

        let persons2 = get_all_persons_internal(&conn).unwrap();
        let anna2 = persons2.iter().find(|p| p.id == "I1").unwrap();
        assert_eq!(anna2.alt_names.len(), 2);
        assert!(anna2.alt_names.iter().any(|n| n.name_type.as_deref() == Some("OTHER")
            && n.type_phrase.as_deref() == Some("Hofname")));

        // Primärname mit SPFX oder TYPE muss in Person.alt_names mitgeliefert werden, ohne alt_names_summary zu verändern
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES ('I2', '@I2@', 'Karl', 'Scharffenstein', 'M', '{}')",
            [],
        )
        .unwrap();
        upsert_person_name_internal(
            &conn,
            "I2",
            PersonNameDto {
                id: String::new(),
                is_primary: true,
                full_value: Some("Karl /von Scharffenstein/".to_string()),
                name_type: Some("BIRTH".to_string()),
                type_phrase: None,
                given_name: Some("Karl".to_string()),
                surname: Some("Scharffenstein".to_string()),
                prefix: None,
                nickname: None,
                surname_prefix: Some("von".to_string()),
                suffix: None,
                lang: None,
            },
        )
        .unwrap();
        let persons3 = get_all_persons_internal(&conn).unwrap();
        let karl = persons3.iter().find(|p| p.id == "I2").unwrap();
        assert_eq!(karl.alt_names.len(), 1);
        assert!(karl.alt_names[0].is_primary);
        assert_eq!(karl.alt_names[0].surname_prefix.as_deref(), Some("von"));
        assert_eq!(karl.alt_names[0].name_type.as_deref(), Some("BIRTH"));
        assert!(karl.alt_names_summary.is_none());
    }
}
