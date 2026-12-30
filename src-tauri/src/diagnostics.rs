//! Optionale, dateibasierte Performance-Diagnose (`%APPDATA%\...\diagnostics_config.json`).
//!
//! Im Normalbetrieb existiert die Konfigurationsdatei nicht (`enabled = false`):
//! - Keine UI-Elemente für Endanwender sichtbar.
//! - Zero-Overhead durch einen einzelnen `AtomicBool`-Check (`Relaxed`).
//! - Unterstützt sowohl interaktives Live-HUD (`show_hud: true`) als auch stilles
//!   Support-Logging (`show_hud: false, auto_log_to_file: true`) ohne UI-Änderung.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

pub const DIAGNOSTICS_CONFIG_FILENAME: &str = "diagnostics_config.json";
pub const DIAGNOSTICS_LOG_FILENAME: &str = "perf_diagnostics.jsonl";
const MAX_LOG_FILE_BYTES: u64 = 2 * 1024 * 1024; // 2 MB Rotation

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DiagnosticsConfig {
    pub enabled: bool,
    pub show_hud: bool,
    pub auto_log_to_file: bool,
    pub slow_threshold_ms: f64,
    pub max_entries: usize,
}

impl Default for DiagnosticsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            show_hud: true,
            auto_log_to_file: false,
            slow_threshold_ms: 25.0,
            max_entries: 500,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerfEventEntry {
    pub id: u64,
    pub ts_utc: String,
    pub source: String, // "rust" | "frontend" | "ipc" | "longtask"
    pub operation: String,
    pub duration_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phases_ms: Option<HashMap<String, f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsStatusDto {
    pub enabled: bool,
    pub show_hud: bool,
    pub auto_log_to_file: bool,
    pub paused: bool,
    pub slow_threshold_ms: f64,
    pub max_entries: usize,
    pub config_path: String,
    pub log_path: String,
    pub db_journal_mode: String,
    pub is_network_path: bool,
    pub event_count: usize,
}

pub struct DiagnosticsState {
    default_app_dir: PathBuf,
    enabled: AtomicBool,
    paused: AtomicBool,
    next_id: AtomicU64,
    config: Mutex<DiagnosticsConfig>,
    entries: Mutex<VecDeque<PerfEventEntry>>,
}

impl DiagnosticsState {
    pub fn new(default_app_dir: PathBuf) -> Self {
        let cfg = load_diagnostics_config(&default_app_dir);
        let is_enabled = cfg.enabled;
        Self {
            default_app_dir,
            enabled: AtomicBool::new(is_enabled),
            paused: AtomicBool::new(false),
            next_id: AtomicU64::new(1),
            config: Mutex::new(cfg),
            entries: Mutex::new(VecDeque::new()),
        }
    }

    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn is_recording(&self) -> bool {
        self.enabled.load(Ordering::Relaxed) && !self.paused.load(Ordering::Relaxed)
    }

    pub fn config_path(&self) -> PathBuf {
        self.default_app_dir.join(DIAGNOSTICS_CONFIG_FILENAME)
    }

    pub fn log_path(&self) -> PathBuf {
        self.default_app_dir.join(DIAGNOSTICS_LOG_FILENAME)
    }

    pub fn reload_config(&self) -> DiagnosticsConfig {
        let cfg = load_diagnostics_config(&self.default_app_dir);
        self.enabled.store(cfg.enabled, Ordering::Relaxed);
        if let Ok(mut guard) = self.config.lock() {
            *guard = cfg.clone();
        }
        cfg
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    pub fn clear_events(&self) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.clear();
        }
    }

    pub fn status_dto(&self, db_journal_mode: String, is_network_path: bool) -> DiagnosticsStatusDto {
        let cfg = self
            .config
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        let event_count = self.entries.lock().map(|g| g.len()).unwrap_or(0);
        DiagnosticsStatusDto {
            enabled: self.is_enabled(),
            show_hud: cfg.show_hud,
            auto_log_to_file: cfg.auto_log_to_file,
            paused: self.paused.load(Ordering::Relaxed),
            slow_threshold_ms: cfg.slow_threshold_ms,
            max_entries: cfg.max_entries,
            config_path: self.config_path().to_string_lossy().to_string(),
            log_path: self.log_path().to_string_lossy().to_string(),
            db_journal_mode,
            is_network_path,
            event_count,
        }
    }

    pub fn get_events(&self) -> Vec<PerfEventEntry> {
        if !self.is_enabled() {
            return Vec::new();
        }
        self.entries
            .lock()
            .map(|g| g.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn record_event(
        &self,
        source: &str,
        operation: &str,
        duration_ms: f64,
        item_count: Option<usize>,
        phases_ms: Option<HashMap<String, f64>>,
        meta: Option<HashMap<String, String>>,
    ) {
        if !self.is_recording() {
            return;
        }

        let cfg = self
            .config
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();

        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let entry = PerfEventEntry {
            id,
            ts_utc: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            source: source.to_string(),
            operation: operation.to_string(),
            duration_ms: (duration_ms * 100.0).round() / 100.0,
            item_count,
            phases_ms: phases_ms.map(|m| {
                m.into_iter()
                    .map(|(k, v)| (k, (v * 100.0).round() / 100.0))
                    .collect()
            }),
            meta,
        };

        let max_entries = cfg.max_entries.clamp(50, 5000);
        if let Ok(mut guard) = self.entries.lock() {
            if guard.len() >= max_entries {
                guard.pop_front();
            }
            guard.push_back(entry.clone());
        }

        if cfg.auto_log_to_file && entry.duration_ms >= cfg.slow_threshold_ms {
            self.append_log_line(&entry);
        }
    }

    fn append_log_line(&self, entry: &PerfEventEntry) {
        let log_path = self.log_path();
        if let Ok(meta) = fs::metadata(&log_path) {
            if meta.len() >= MAX_LOG_FILE_BYTES {
                let backup_path = self
                    .default_app_dir
                    .join(format!("{}.old", DIAGNOSTICS_LOG_FILENAME));
                let _ = fs::remove_file(&backup_path);
                let _ = fs::rename(&log_path, &backup_path);
            }
        }
        if let Ok(line) = serde_json::to_string(entry) {
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log_path)
            {
                let _ = writeln!(file, "{}", line);
            }
        }
    }
}

pub fn load_diagnostics_config(default_app_dir: &Path) -> DiagnosticsConfig {
    let cfg_path = default_app_dir.join(DIAGNOSTICS_CONFIG_FILENAME);
    if !cfg_path.exists() {
        return DiagnosticsConfig::default();
    }
    match fs::read_to_string(&cfg_path) {
        Ok(raw) => serde_json::from_str::<DiagnosticsConfig>(&raw).unwrap_or_default(),
        Err(_) => DiagnosticsConfig::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_config_file_defaults_to_disabled() {
        let dir = std::env::temp_dir().join(format!("lg_diag_test_none_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let state = DiagnosticsState::new(dir.clone());
        assert!(!state.is_enabled());
        assert!(!state.is_recording());
        state.record_event("rust", "op", 123.4, Some(7000), None, None);
        assert!(state.get_events().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn enabled_config_records_and_logs_silently() {
        let dir = std::env::temp_dir().join(format!("lg_diag_test_on_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(DIAGNOSTICS_CONFIG_FILENAME),
            r#"{"enabled":true,"show_hud":false,"auto_log_to_file":true,"slow_threshold_ms":10,"max_entries":50}"#,
        )
        .unwrap();

        let state = DiagnosticsState::new(dir.clone());
        assert!(state.is_enabled());
        assert!(state.is_recording());

        state.record_event("rust", "fast_op", 2.5, Some(100), None, None);
        state.record_event("rust", "slow_op", 42.125, Some(7000), None, None);

        let events = state.get_events();
        assert_eq!(events.len(), 2);
        assert_eq!(events[1].operation, "slow_op");
        assert_eq!(events[1].duration_ms, 42.13);

        let log_raw = fs::read_to_string(state.log_path()).unwrap();
        assert!(!log_raw.contains("fast_op"));
        assert!(log_raw.contains("slow_op"));

        let _ = fs::remove_dir_all(&dir);
    }
}
