use base64::Engine;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use sysinfo::{Disks, System};
use url::{Host, Url};

use crate::design_ai_bridge::{
    self, AiCanvasSpec, AiEdgeWaypointSolution, AiGroupPlacement, AiImportApplyResult,
    AiImportRequest, AiLayoutSolution, AiNodePlacement, AiOuterShape, AiSubtreePlacement,
    BuildAiEnvelopeRequest, LgAiEnvelopeV1,
};
use crate::design_repo::TargetZoneShapeDto;

pub const DEFAULT_OLLAMA_ENDPOINT: &str = "http://127.0.0.1:11434";
pub const MAX_WIREFRAME_PNG_DATA_URL_BYTES: usize = 6 * 1024 * 1024;
const MIN_DISK_BUFFER_GB: f64 = 2.0;

// ============================================================================
// Kuratierter Europa- & US-Modellkatalog (strikt ohne chinesische Modelle)
// ============================================================================

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CuratedLocalModelDto {
    pub id: String,
    pub family_id: String,
    pub family_name: String,
    pub variant_label: String,
    pub display_name: String,
    pub provider: String,
    pub region: String, // "EU (FR)" | "US"
    pub origin_code: String, // "EU" | "US"
    pub parameters: String,
    pub size_gb: f64,
    pub min_vram_gb: f64,
    pub supports_vision: bool,
    pub tier: String, // "high" | "medium" | "compact"
    pub fits_vram: bool,
    pub fits_disk: bool,
    pub recommended: bool,
    pub description: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LocalAiHardwareReport {
    pub gpu_name: String,
    pub gpu_vram_gb: f64,
    pub gpu_detection_method: String,
    pub total_ram_gb: f64,
    pub available_ram_gb: f64,
    pub cpu_cores: usize,
    pub free_disk_gb: f64,
    pub model_storage_hint: String,
    pub hardware_tier: String, // "high" | "medium" | "compact" | "cpu_only"
    pub can_run_local_smoothly: bool,
    pub recommended_model_id: Option<String>,
    pub disk_warning: Option<String>,
    pub curated_models: Vec<CuratedLocalModelDto>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LocalInstalledModel {
    pub id: String,
    pub size_gb: Option<f64>,
    pub family: Option<String>,
    #[serde(default)]
    pub supports_vision: bool,
    #[serde(default)]
    pub origin_code: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LocalAiEngineStatus {
    pub reachable: bool,
    pub endpoint_url: String,
    pub engine_kind: String, // "ollama" | "none"
    pub ollama_cli_installed: bool,
    pub ollama_version: Option<String>,
    pub installed_models: Vec<LocalInstalledModel>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LocalAiPullProgressPayload {
    pub model_id: String,
    pub status: String,
    pub completed: u64,
    pub total: u64,
    pub percent: u8,
    pub done: bool,
    pub cancelled: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LocalAiLayoutRunRequest {
    pub endpoint_url: String,
    pub model_id: String,
    pub user_prompt: String,
    #[serde(default)]
    pub force_generate_trees: bool,
    #[serde(default)]
    pub wireframe_png_data_url: Option<String>,
    pub export_request: BuildAiEnvelopeRequest,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LocalAiLayoutRunResult {
    pub apply_result: AiImportApplyResult,
    pub ai_rationale: String,
    pub optimizer_engine: String,
    pub iterations: usize,
    pub model_used: String,
    #[serde(default)]
    pub used_vision: bool,
}

struct StaticModelSpec {
    id: &'static str,
    family_id: &'static str,
    family_name: &'static str,
    variant_label: &'static str,
    display_name: &'static str,
    provider: &'static str,
    region: &'static str,
    origin_code: &'static str,
    parameters: &'static str,
    size_gb: f64,
    min_vram_gb: f64,
    supports_vision: bool,
    tier: &'static str,
    description: &'static str,
}

const CURATED_EU_US_MODELS: &[StaticModelSpec] = &[
    StaticModelSpec {
        id: "mistral-small3.1:24b",
        family_id: "mistral-small3.1",
        family_name: "Mistral Small 3.1",
        variant_label: "24B",
        display_name: "Mistral Small 3.1 (24B)",
        provider: "Mistral AI",
        region: "EU (FR)",
        origin_code: "EU",
        parameters: "24B",
        size_gb: 15.0,
        min_vram_gb: 16.0,
        supports_vision: true,
        tier: "high",
        description: "Europäisches Spitzenmodell inkl. Vision für komplexe Baum-Kompositionen (ab 16 GB VRAM).",
    },
    StaticModelSpec {
        id: "devstral:24b",
        family_id: "devstral",
        family_name: "Devstral",
        variant_label: "24B",
        display_name: "Devstral (24B)",
        provider: "Mistral AI",
        region: "EU (FR)",
        origin_code: "EU",
        parameters: "24B",
        size_gb: 14.3,
        min_vram_gb: 16.0,
        supports_vision: false,
        tier: "high",
        description: "Europäisches Coding- & Struktur-Modell für präzise JSON-Layout-Direktiven (ab 16 GB VRAM).",
    },
    StaticModelSpec {
        id: "gemma4:26b",
        family_id: "gemma4",
        family_name: "Gemma 4",
        variant_label: "26B",
        display_name: "Gemma 4 (26B)",
        provider: "Google",
        region: "US",
        origin_code: "US",
        parameters: "26B",
        size_gb: 16.5,
        min_vram_gb: 20.0,
        supports_vision: true,
        tier: "high",
        description: "Leistungsstarkes multimodales MoE-Modell inkl. Vision für Workstations (ab 20 GB VRAM).",
    },
    StaticModelSpec {
        id: "gemma4:12b",
        family_id: "gemma4",
        family_name: "Gemma 4",
        variant_label: "12B",
        display_name: "Gemma 4 (12B)",
        provider: "Google",
        region: "US",
        origin_code: "US",
        parameters: "12B",
        size_gb: 8.0,
        min_vram_gb: 10.0,
        supports_vision: true,
        tier: "medium",
        description: "Ausgewogenes multimodales Modell inkl. Vision für Mittelklasse-GPUs (10–15 GB VRAM).",
    },
    StaticModelSpec {
        id: "phi4:14b",
        family_id: "phi4",
        family_name: "Phi-4",
        variant_label: "14B",
        display_name: "Phi-4 (14B)",
        provider: "Microsoft",
        region: "US",
        origin_code: "US",
        parameters: "14B",
        size_gb: 9.1,
        min_vram_gb: 10.0,
        supports_vision: false,
        tier: "medium",
        description: "Starkes logisches Reasoning-Modell für strukturierte Layout-Parameter (10–15 GB VRAM).",
    },
    StaticModelSpec {
        id: "mistral:7b",
        family_id: "mistral",
        family_name: "Mistral",
        variant_label: "7B",
        display_name: "Mistral 7B",
        provider: "Mistral AI",
        region: "EU (FR)",
        origin_code: "EU",
        parameters: "7B",
        size_gb: 4.4,
        min_vram_gb: 6.0,
        supports_vision: false,
        tier: "compact",
        description: "Kompaktes europäisches Modell für GPUs mit 6–9 GB VRAM.",
    },
    StaticModelSpec {
        id: "gemma4:e4b",
        family_id: "gemma4",
        family_name: "Gemma 4",
        variant_label: "E4B",
        display_name: "Gemma 4 (E4B)",
        provider: "Google",
        region: "US",
        origin_code: "US",
        parameters: "E4B",
        size_gb: 6.6,
        min_vram_gb: 6.0,
        supports_vision: true,
        tier: "compact",
        description: "Effizientes multimodales Laptop-Modell inkl. Vision (ab 6 GB VRAM).",
    },
    StaticModelSpec {
        id: "gemma4:e2b",
        family_id: "gemma4",
        family_name: "Gemma 4",
        variant_label: "E2B",
        display_name: "Gemma 4 (E2B)",
        provider: "Google",
        region: "US",
        origin_code: "US",
        parameters: "E2B",
        size_gb: 4.0,
        min_vram_gb: 4.5,
        supports_vision: true,
        tier: "compact",
        description: "Sehr leichtgewichtiges Modell inkl. Vision (ab 6 GB VRAM oder CPU-Fallback ab 16 GB RAM).",
    },
];

// ============================================================================
// Striktes Loopback-Sicherheitsgate (ausschließlich 127.0.0.1 / ::1 / localhost)
// ============================================================================

pub fn validate_loopback_endpoint(raw_url: &str) -> Result<String, String> {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return Err("Leere Endpunkt-URL.".to_string());
    }
    let parsed = Url::parse(trimmed)
        .map_err(|e| format!("Ungültige Endpunkt-URL '{}': {}", trimmed, e))?;

    if parsed.scheme() != "http" {
        return Err(format!(
            "Blockiert: Nur lokales HTTP über Loopback ist erlaubt (erhalten: '{}').",
            parsed.scheme()
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("Blockiert: Zugangsdaten in der URL sind nicht zulässig.".to_string());
    }

    let is_loopback = match parsed.host() {
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        Some(Host::Domain(dom)) => dom.eq_ignore_ascii_case("localhost"),
        None => false,
    };
    if !is_loopback {
        return Err(format!(
            "Sicherheitsblockade: Externe oder LAN-Ziele ('{}') sind für die direkte KI-Ausführung gesperrt. Ausschließlich 127.0.0.1, ::1 oder localhost sind erlaubt.",
            parsed.host_str().unwrap_or("unbekannt")
        ));
    }

    let port = parsed.port_or_known_default().unwrap_or(11434);
    let host_canon = match parsed.host() {
        Some(Host::Ipv6(_)) => "[::1]".to_string(),
        _ => "127.0.0.1".to_string(),
    };
    Ok(format!("http://{}:{}", host_canon, port))
}

fn build_loopback_http_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .no_proxy()
        .connect_timeout(Duration::from_secs(3))
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("HTTP-Client-Initialisierung fehlgeschlagen: {}", e))
}

// ============================================================================
// Hardware-Erkennung (DXGI VRAM unter Windows, sysinfo RAM/CPU/Disk)
// ============================================================================

#[cfg(target_os = "windows")]
fn detect_gpu_vram() -> (String, f64, String) {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    };

    unsafe {
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
            let mut best_name = String::new();
            let mut best_vram: u64 = 0;
            let mut idx: u32 = 0;
            while let Ok(adapter) = factory.EnumAdapters1(idx) {
                idx += 1;
                if let Ok(desc) = adapter.GetDesc1() {
                    if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0 {
                        continue;
                    }
                    let vram = desc.DedicatedVideoMemory as u64;
                    if vram > best_vram {
                        best_vram = vram;
                        let nul_pos = desc
                            .Description
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(desc.Description.len());
                        best_name = String::from_utf16_lossy(&desc.Description[..nul_pos])
                            .trim()
                            .to_string();
                    }
                }
            }
            if best_vram > 0 {
                let gb = (best_vram as f64) / (1024.0 * 1024.0 * 1024.0);
                return (best_name, (gb * 10.0).round() / 10.0, "DXGI".to_string());
            }
        }
    }

    detect_gpu_via_nvidia_smi()
}

#[cfg(target_os = "macos")]
fn detect_gpu_vram() -> (String, f64, String) {
    let mut sys = System::new();
    sys.refresh_memory();
    let total_gb = (sys.total_memory() as f64) / (1024.0 * 1024.0 * 1024.0);
    let unified_gpu_gb = ((total_gb * 0.70) * 10.0).round() / 10.0;
    (
        "Apple Silicon / Unified Memory".to_string(),
        unified_gpu_gb,
        "UnifiedMemory".to_string(),
    )
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
fn detect_gpu_vram() -> (String, f64, String) {
    detect_gpu_via_nvidia_smi()
}

fn detect_gpu_via_nvidia_smi() -> (String, f64, String) {
    let mut cmd = Command::new("nvidia-smi");
    cmd.args(["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    if let Ok(out) = cmd.output() {
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Some(first_line) = stdout.lines().next() {
                let parts: Vec<&str> = first_line.split(',').collect();
                if parts.len() >= 2 {
                    let name = parts[0].trim().to_string();
                    if let Ok(mib) = parts[1].trim().parse::<f64>() {
                        let gb = ((mib / 1024.0) * 10.0).round() / 10.0;
                        return (name, gb, "nvidia-smi".to_string());
                    }
                }
            }
        }
    }
    ("Keine dedizierte GPU erkannt".to_string(), 0.0, "none".to_string())
}

fn resolve_model_storage_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("OLLAMA_MODELS") {
        let p = PathBuf::from(custom.trim());
        if !p.as_os_str().is_empty() {
            return p;
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        return PathBuf::from(profile).join(".ollama").join("models");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".ollama").join("models");
    }
    std::env::temp_dir()
}

fn detect_free_disk_gb_for_path(target: &PathBuf) -> f64 {
    let disks = Disks::new_with_refreshed_list();
    let target_str = target.to_string_lossy().to_lowercase();
    let mut best_mount_len = 0usize;
    let mut best_avail: u64 = 0;

    for disk in &disks {
        let mount = disk.mount_point().to_string_lossy().to_lowercase();
        if target_str.starts_with(&mount) && mount.len() >= best_mount_len {
            best_mount_len = mount.len();
            best_avail = disk.available_space();
        }
    }
    if best_avail == 0 {
        if let Some(first) = disks.first() {
            best_avail = first.available_space();
        }
    }
    ((best_avail as f64 / (1024.0 * 1024.0 * 1024.0)) * 10.0).round() / 10.0
}

pub fn recommend_models_for_hardware(
    gpu_name: String,
    gpu_vram_gb: f64,
    gpu_detection_method: String,
    total_ram_gb: f64,
    available_ram_gb: f64,
    cpu_cores: usize,
    free_disk_gb: f64,
    model_storage_hint: String,
) -> LocalAiHardwareReport {
    let (hardware_tier, primary_id, can_run_smoothly) = if gpu_vram_gb >= 16.0 {
        ("high".to_string(), Some("mistral-small3.1:24b"), true)
    } else if gpu_vram_gb >= 10.0 {
        ("medium".to_string(), Some("gemma4:12b"), true)
    } else if gpu_vram_gb >= 6.0 {
        ("compact".to_string(), Some("mistral:7b"), true)
    } else if total_ram_gb >= 16.0 {
        ("cpu_only".to_string(), Some("gemma4:e2b"), false)
    } else {
        ("cpu_only".to_string(), None, false)
    };

    let curated_models: Vec<CuratedLocalModelDto> = CURATED_EU_US_MODELS
        .iter()
        .map(|spec| {
            let fits_vram = if gpu_vram_gb >= spec.min_vram_gb {
                true
            } else {
                // CPU-Fallback nur für sehr kleine Modelle bei >= 16 GB RAM
                spec.size_gb <= 4.5 && total_ram_gb >= 16.0
            };
            let fits_disk = free_disk_gb >= spec.size_gb + MIN_DISK_BUFFER_GB;
            CuratedLocalModelDto {
                id: spec.id.to_string(),
                family_id: spec.family_id.to_string(),
                family_name: spec.family_name.to_string(),
                variant_label: spec.variant_label.to_string(),
                display_name: spec.display_name.to_string(),
                provider: spec.provider.to_string(),
                region: spec.region.to_string(),
                origin_code: spec.origin_code.to_string(),
                parameters: spec.parameters.to_string(),
                size_gb: spec.size_gb,
                min_vram_gb: spec.min_vram_gb,
                supports_vision: spec.supports_vision,
                tier: spec.tier.to_string(),
                fits_vram,
                fits_disk,
                recommended: primary_id == Some(spec.id) && fits_disk,
                description: spec.description.to_string(),
            }
        })
        .collect();

    // Wenn das primär empfohlene Modell nicht auf die Platte passt, Warnung erzeugen
    let mut disk_warning: Option<String> = None;
    let mut final_recommended = primary_id.map(|s| s.to_string());
    if let Some(pid) = primary_id {
        if let Some(spec) = CURATED_EU_US_MODELS.iter().find(|m| m.id == pid) {
            let required = spec.size_gb + MIN_DISK_BUFFER_GB;
            if free_disk_gb < required {
                disk_warning = Some(format!(
                    "Wenig Speicherplatz ({:.1} GB frei): Für '{}' werden mind. {:.1} GB (inkl. 2 GB Puffer) empfohlen.",
                    free_disk_gb, spec.display_name, required
                ));
                final_recommended = curated_models
                    .iter()
                    .find(|m| m.fits_vram && m.fits_disk)
                    .map(|m| m.id.clone());
            }
        }
    }

    LocalAiHardwareReport {
        gpu_name,
        gpu_vram_gb,
        gpu_detection_method,
        total_ram_gb: (total_ram_gb * 10.0).round() / 10.0,
        available_ram_gb: (available_ram_gb * 10.0).round() / 10.0,
        cpu_cores,
        free_disk_gb,
        model_storage_hint,
        hardware_tier,
        can_run_local_smoothly: can_run_smoothly,
        recommended_model_id: final_recommended,
        disk_warning,
        curated_models,
    }
}

pub fn detect_local_ai_hardware() -> LocalAiHardwareReport {
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());

    let total_ram_gb = (sys.total_memory() as f64) / (1024.0 * 1024.0 * 1024.0);
    let available_ram_gb = (sys.available_memory() as f64) / (1024.0 * 1024.0 * 1024.0);
    let cpu_cores = sys.cpus().len().max(1);

    let (gpu_name, gpu_vram_gb, method) = detect_gpu_vram();
    let storage_dir = resolve_model_storage_dir();
    let free_disk_gb = detect_free_disk_gb_for_path(&storage_dir);

    recommend_models_for_hardware(
        gpu_name,
        gpu_vram_gb,
        method,
        total_ram_gb,
        available_ram_gb,
        cpu_cores,
        free_disk_gb,
        storage_dir.to_string_lossy().to_string(),
    )
}

// ============================================================================
// Engine-Prüfung, Ollama-Start/Install, Pull (Streaming) & Delete
// ============================================================================

fn resolve_ollama_binary() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let mut probe = Command::new("ollama");
        probe.arg("--version").creation_flags(0x0800_0000);
        if probe.output().map(|o| o.status.success()).unwrap_or(false) {
            return PathBuf::from("ollama");
        }
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            let candidate = PathBuf::from(local_app_data)
                .join("Programs")
                .join("Ollama")
                .join("ollama.exe");
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    PathBuf::from("ollama")
}

fn detect_ollama_cli() -> (bool, Option<String>) {
    let mut cmd = Command::new(resolve_ollama_binary());
    cmd.arg("--version");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    match cmd.output() {
        Ok(out) if out.status.success() => {
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let ver = if txt.is_empty() {
                String::from_utf8_lossy(&out.stderr).trim().to_string()
            } else {
                txt
            };
            (true, if ver.is_empty() { None } else { Some(ver) })
        }
        _ => (false, None),
    }
}

pub fn infer_model_origin_code(model_id: &str) -> Option<String> {
    let low = model_id.trim().to_lowercase();
    if low.is_empty() {
        return None;
    }
    if let Some(spec) = CURATED_EU_US_MODELS.iter().find(|s| s.id.to_lowercase() == low) {
        return Some(spec.origin_code.to_string());
    }
    let name_part = low.rsplit('/').next().unwrap_or(&low);
    let eu_prefixes = ["mistral", "devstral", "mixtral", "codestral", "pixtral", "ministral", "eurollm"];
    if eu_prefixes.iter().any(|p| name_part.starts_with(p)) {
        return Some("EU".to_string());
    }
    let us_prefixes = ["gemma", "phi", "llama", "nemotron", "gpt-oss", "granite"];
    if us_prefixes.iter().any(|p| name_part.starts_with(p)) {
        return Some("US".to_string());
    }
    let cn_prefixes = ["qwen", "deepseek", "yi", "baichuan", "glm", "chatglm", "ernie", "internlm"];
    if cn_prefixes.iter().any(|p| name_part.starts_with(p)) {
        return Some("CN".to_string());
    }
    None
}

pub fn validate_ollama_model_tag(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Kein Modellname angegeben.".to_string());
    }
    if trimmed.len() > 128 {
        return Err("Modellname ist zu lang (max. 128 Zeichen).".to_string());
    }
    let valid = trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '/' | '-'));
    if !valid || trimmed.starts_with('-') || trimmed.starts_with('/') || trimmed.ends_with(':') {
        return Err(format!(
            "Ungültiger Ollama-Modell-Tag '{}'. Erlaubt sind z. B. 'gemma4:12b' oder 'mistral-nemo:latest'.",
            trimmed
        ));
    }
    Ok(trimmed.to_string())
}

pub async fn check_local_ai_engine(raw_endpoint: &str) -> Result<LocalAiEngineStatus, String> {
    let endpoint = validate_loopback_endpoint(raw_endpoint)?;
    let (ollama_cli_installed, ollama_version) = detect_ollama_cli();
    let client = build_loopback_http_client(4)?;

    // Ausschließlich natives Ollama-Protokoll (/api/tags) prüfen
    let tags_url = format!("{}/api/tags", endpoint);
    match client.get(&tags_url).send().await {
        Ok(resp) if resp.status().is_success() => {
            if let Ok(val) = resp.json::<serde_json::Value>().await {
                if let Some(arr) = val.get("models").and_then(|m| m.as_array()) {
                    let mut models: Vec<LocalInstalledModel> = Vec::with_capacity(arr.len());
                    for m in arr {
                        let Some(id) = m.get("name").and_then(|s| s.as_str()).map(|s| s.to_string()) else {
                            continue;
                        };
                        let size_gb = m.get("size").and_then(|n| n.as_u64()).map(|b| {
                            ((b as f64 / (1024.0 * 1024.0 * 1024.0)) * 10.0).round() / 10.0
                        });
                        let family = m
                            .get("details")
                            .and_then(|d| d.get("family"))
                            .and_then(|s| s.as_str())
                            .map(|s| s.to_string());
                        let supports_vision =
                            detect_model_vision_capability(&client, &endpoint, &id).await;
                        let origin_code = infer_model_origin_code(&id);
                        models.push(LocalInstalledModel {
                            id,
                            size_gb,
                            family,
                            supports_vision,
                            origin_code,
                        });
                    }
                    return Ok(LocalAiEngineStatus {
                        reachable: true,
                        endpoint_url: endpoint,
                        engine_kind: "ollama".to_string(),
                        ollama_cli_installed,
                        ollama_version,
                        installed_models: models,
                        error: None,
                    });
                }
            }
            Ok(LocalAiEngineStatus {
                reachable: false,
                endpoint_url: endpoint,
                engine_kind: "none".to_string(),
                ollama_cli_installed,
                ollama_version,
                installed_models: vec![],
                error: Some("Endpunkt antwortet nicht mit dem erwarteten Ollama-/api/tags-Format.".to_string()),
            })
        }
        Ok(resp) => Ok(LocalAiEngineStatus {
            reachable: false,
            endpoint_url: endpoint,
            engine_kind: "none".to_string(),
            ollama_cli_installed,
            ollama_version,
            installed_models: vec![],
            error: Some(format!("Ollama antwortete mit HTTP {}.", resp.status())),
        }),
        Err(_) => Ok(LocalAiEngineStatus {
            reachable: false,
            endpoint_url: endpoint,
            engine_kind: "none".to_string(),
            ollama_cli_installed,
            ollama_version,
            installed_models: vec![],
            error: Some("Ollama ist auf diesem lokalen Port nicht erreichbar.".to_string()),
        }),
    }
}

pub async fn install_or_start_local_ai_engine(action: &str) -> Result<String, String> {
    match action {
        "start_ollama" => {
            let mut cmd = Command::new(resolve_ollama_binary());
            cmd.arg("serve");
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            cmd.spawn()
                .map_err(|e| format!("Ollama konnte nicht gestartet werden (ist Ollama installiert?): {}", e))?;

            for _ in 0..10 {
                let _ = tauri::async_runtime::spawn_blocking(|| {
                    std::thread::sleep(Duration::from_millis(400));
                })
                .await;
                if let Ok(st) = check_local_ai_engine(DEFAULT_OLLAMA_ENDPOINT).await {
                    if st.reachable {
                        return Ok("Ollama wurde lokal auf 127.0.0.1:11434 gestartet.".to_string());
                    }
                }
            }
            Ok("Startbefehl für Ollama wurde gesendet. Bitte kurz erneut prüfen.".to_string())
        }
        "install_ollama_winget" => {
            #[cfg(target_os = "windows")]
            {
                let output = tauri::async_runtime::spawn_blocking(|| {
                    let mut cmd = Command::new("winget");
                    cmd.args([
                        "install",
                        "-e",
                        "--id",
                        "Ollama.Ollama",
                        "--accept-source-agreements",
                        "--accept-package-agreements",
                    ]);
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x0800_0000);
                    cmd.output()
                })
                .await
                .map_err(|e| e.to_string())?
                .map_err(|e| format!("winget konnte nicht ausgeführt werden: {}", e))?;

                if output.status.success() {
                    Ok("Ollama wurde über winget installiert. Starte nun Ollama oder prüfe die Verbindung.".to_string())
                } else {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    Err(format!(
                        "winget-Installation fehlgeschlagen: {} {}",
                        stderr.trim(),
                        stdout.trim()
                    ))
                }
            }
            #[cfg(not(target_os = "windows"))]
            {
                Err("Automatische winget-Installation ist nur unter Windows verfügbar. Bitte installiere Ollama über ollama.com/download.".to_string())
            }
        }
        other => Err(format!("Unbekannte Setup-Aktion '{}'.", other)),
    }
}

pub async fn pull_local_ai_model<F>(
    raw_endpoint: &str,
    model_id: &str,
    cancel_flag: Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<String, String>
where
    F: FnMut(LocalAiPullProgressPayload),
{
    let endpoint = validate_loopback_endpoint(raw_endpoint)?;
    let trimmed_model = validate_ollama_model_tag(model_id)?;

    // Speicherplatzprüfung (kuratierte Modelle inkl. exakter Größe, freie Tags mit Mindestpuffer)
    let free_gb = detect_free_disk_gb_for_path(&resolve_model_storage_dir());
    if let Some(spec) = CURATED_EU_US_MODELS.iter().find(|m| m.id == trimmed_model) {
        let needed = spec.size_gb + MIN_DISK_BUFFER_GB;
        if free_gb < needed {
            return Err(format!(
                "Nicht genügend freier Speicherplatz ({:.1} GB frei, benötigt werden mind. {:.1} GB inkl. 2 GB Puffer).",
                free_gb, needed
            ));
        }
    } else if free_gb < MIN_DISK_BUFFER_GB {
        return Err(format!(
            "Nicht genügend freier Speicherplatz ({:.1} GB frei, mindestens {:.1} GB Puffer erforderlich).",
            free_gb, MIN_DISK_BUFFER_GB
        ));
    }

    cancel_flag.store(false, Ordering::SeqCst);
    let client = build_loopback_http_client(3600)?;
    let url = format!("{}/api/pull", endpoint);

    let resp = client
        .post(&url)
        .json(&serde_json::json!({
            "name": trimmed_model,
            "stream": true
        }))
        .send()
        .await
        .map_err(|e| format!("Verbindung zu lokalem Ollama fehlgeschlagen: {}", e))?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Modell-Download fehlgeschlagen: {}", body));
    }

    let mut stream = resp.bytes_stream();
    let mut buffer = String::new();

    while let Some(chunk_res) = stream.next().await {
        if cancel_flag.load(Ordering::SeqCst) {
            on_progress(LocalAiPullProgressPayload {
                model_id: trimmed_model.to_string(),
                status: "Abgebrochen".to_string(),
                completed: 0,
                total: 0,
                percent: 0,
                done: true,
                cancelled: true,
            });
            return Err("Modell-Download durch Benutzer abgebrochen.".to_string());
        }

        let chunk = chunk_res.map_err(|e| format!("Stream-Fehler: {}", e))?;
        buffer.push_str(&String::from_utf8_lossy(&chunk));

        while let Some(nl_idx) = buffer.find('\n') {
            let line = buffer[..nl_idx].trim().to_string();
            buffer.drain(..=nl_idx);
            if line.is_empty() {
                continue;
            }
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
                if let Some(err_str) = val.get("error").and_then(|e| e.as_str()) {
                    return Err(format!("Ollama meldet Fehler: {}", err_str));
                }
                let status = val
                    .get("status")
                    .and_then(|s| s.as_str())
                    .unwrap_or("Lädt…")
                    .to_string();
                let completed = val.get("completed").and_then(|n| n.as_u64()).unwrap_or(0);
                let total = val.get("total").and_then(|n| n.as_u64()).unwrap_or(0);
                let percent = if total > 0 {
                    ((completed as f64 / total as f64) * 100.0).min(100.0) as u8
                } else if status == "success" {
                    100
                } else {
                    0
                };
                let done = status == "success";
                on_progress(LocalAiPullProgressPayload {
                    model_id: trimmed_model.to_string(),
                    status,
                    completed,
                    total,
                    percent,
                    done,
                    cancelled: false,
                });
            }
        }
    }

    Ok(format!("Modell '{}' erfolgreich lokal geladen.", trimmed_model))
}

pub async fn delete_local_ai_model(raw_endpoint: &str, model_id: &str) -> Result<String, String> {
    let endpoint = validate_loopback_endpoint(raw_endpoint)?;
    let trimmed = model_id.trim();
    if trimmed.is_empty() {
        return Err("Kein Modellname angegeben.".to_string());
    }
    let client = build_loopback_http_client(30)?;
    let url = format!("{}/api/delete", endpoint);
    let resp = client
        .delete(&url)
        .json(&serde_json::json!({ "name": trimmed }))
        .send()
        .await
        .map_err(|e| format!("Löschen fehlgeschlagen: {}", e))?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Modell konnte nicht gelöscht werden: {}", body));
    }
    Ok(format!("Modell '{}' wurde lokal entfernt.", trimmed))
}

// ============================================================================
// Lokaler KI-Direktiven-Parser & nativer Rust-Baumkontur-Optimierer
// ============================================================================

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct LocalAiDirectives {
    #[serde(default)]
    pub rationale: Option<String>,
    #[serde(default)]
    pub generate_trees: Option<bool>,
    #[serde(default)]
    pub min_card_gap_px: Option<f64>,
    #[serde(default)]
    pub crown_width_factor: Option<f64>,
    #[serde(default)]
    pub crown_roundness: Option<f64>,
    #[serde(default)]
    pub subtree_scale_min: Option<f64>,
    #[serde(default)]
    pub subtree_scale_max: Option<f64>,
    #[serde(default)]
    pub tree_order: Option<Vec<String>>,
    #[serde(default)]
    pub tree_size_weights: Option<HashMap<String, f64>>,
}

fn extract_json_object_from_llm(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Some(start) = trimmed.find('{') {
        if let Some(end) = trimmed.rfind('}') {
            if end > start {
                return Some(trimmed[start..=end].to_string());
            }
        }
    }
    None
}

pub fn validate_wireframe_png_data_url(raw: &str) -> Result<&str, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Wireframe-PNG Data-URL ist leer.".to_string());
    }
    if trimmed.len() > MAX_WIREFRAME_PNG_DATA_URL_BYTES {
        return Err(format!(
            "Wireframe-PNG überschreitet das Größenlimit von {} MB.",
            MAX_WIREFRAME_PNG_DATA_URL_BYTES / (1024 * 1024)
        ));
    }
    const PNG_PREFIX: &str = "data:image/png;base64,";
    let b64 = trimmed.strip_prefix(PNG_PREFIX).ok_or_else(|| {
        "Wireframe-PNG muss zwingend mit 'data:image/png;base64,' beginnen.".to_string()
    })?;
    if b64.is_empty() {
        return Err("Wireframe-PNG enthält keine Base64-Daten.".to_string());
    }
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|_| "Wireframe-PNG enthält ungültige Base64-Daten.".to_string())?;
    if decoded.len() < 8 || &decoded[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("Wireframe-PNG besitzt keinen gültigen PNG-Header.".to_string());
    }
    Ok(trimmed)
}

pub fn curated_model_vision_support(model_id: &str) -> Option<bool> {
    let low = model_id.trim().to_lowercase();
    if low.is_empty() {
        return None;
    }
    CURATED_EU_US_MODELS
        .iter()
        .find(|spec| spec.id.to_lowercase() == low)
        .map(|spec| spec.supports_vision)
}

async fn detect_model_vision_capability(
    client: &reqwest::Client,
    endpoint: &str,
    model_id: &str,
) -> bool {
    if let Some(known) = curated_model_vision_support(model_id) {
        return known;
    }
    let show_url = format!("{}/api/show", endpoint);
    let resp = match client
        .post(&show_url)
        .timeout(Duration::from_secs(6))
        .json(&serde_json::json!({ "name": model_id }))
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r,
        _ => return false,
    };
    let val: serde_json::Value = match resp.json().await {
        Ok(v) => v,
        Err(_) => return false,
    };
    if let Some(caps) = val.get("capabilities").and_then(|c| c.as_array()) {
        if caps
            .iter()
            .filter_map(|v| v.as_str())
            .any(|c| c.eq_ignore_ascii_case("vision"))
        {
            return true;
        }
    }
    if let Some(info) = val.get("model_info").and_then(|m| m.as_object()) {
        if info.keys().any(|k| k.to_lowercase().contains("vision")) {
            return true;
        }
    }
    false
}

pub fn build_chat_completions_payload(
    model_id: &str,
    system_msg: &str,
    user_msg: &str,
    wireframe_png_data_url: Option<&str>,
) -> serde_json::Value {
    if let Some(png_url) = wireframe_png_data_url {
        let vision_system = format!(
            "{} Nutze zusätzlich das angehängte, strikt anonyme Wireframe-PNG (nur Pseudonym-Boxen, Kanten und Zielkonturen), \
um visuelle Balance, Konturpassung und Baumverteilung direkt mit zu beurteilen.",
            system_msg
        );
        serde_json::json!({
            "model": model_id,
            "temperature": 0.2,
            "messages": [
                { "role": "system", "content": vision_system },
                {
                    "role": "user",
                    "content": [
                        { "type": "text", "text": user_msg },
                        { "type": "image_url", "image_url": { "url": png_url } }
                    ]
                }
            ]
        })
    } else {
        serde_json::json!({
            "model": model_id,
            "temperature": 0.2,
            "messages": [
                { "role": "system", "content": system_msg },
                { "role": "user", "content": user_msg }
            ]
        })
    }
}

async fn query_local_llm_for_directives(
    endpoint: &str,
    model_id: &str,
    envelope: &LgAiEnvelopeV1,
    user_prompt: &str,
    wireframe_png_data_url: Option<&str>,
) -> Result<(LocalAiDirectives, bool), String> {
    let validated_png = match wireframe_png_data_url {
        Some(raw) if !raw.trim().is_empty() => Some(validate_wireframe_png_data_url(raw)?),
        _ => None,
    };

    let client = build_loopback_http_client(120)?;
    let url = format!("{}/v1/chat/completions", endpoint);

    let subtrees_summary: Vec<serde_json::Value> = envelope
        .subtrees
        .iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id,
                "nodeCount": s.node_count,
                "generationSpan": s.generation_span,
                "displayMode": s.display_mode,
                "currentZoneId": s.current_zone_id
            })
        })
        .collect();

    let system_msg = "Du bist ein Layout-Regisseur für genealogische Stammbäume im Design Studio. \
Antworte AUSSCHLIESSLICH mit einem validen JSON-Objekt (kein Fließtext außerhalb des JSON) im Schema: \
{\"rationale\": string, \"generateTrees\": boolean, \"minCardGapPx\": number (8..24), \
\"crownWidthFactor\": number (0.75..1.35), \"crownRoundness\": number (0.75..1.30), \
\"subtreeScaleMin\": number (0.65..1.0), \"subtreeScaleMax\": number (1.0..1.25), \
\"treeOrder\": [\"st1\", ...], \"treeSizeWeights\": {\"st1\": 1.0}}. \
Alle Kacheln bleiben 0° aufrecht, Außenkanten dürfen nie überschritten werden.";

    let user_msg = format!(
        "Anonymer Stammbaum ({} Kacheln, {} Gruppen, {} vorhandene Außenformen, Wuchsrichtung: {}, feste Subtree-Blöcke: {}).\n\
Teilbäume: {}\n\
Benutzer-Anweisung: {}",
        envelope.nodes.len(),
        envelope.groups.len(),
        envelope.outer_shapes.len(),
        envelope.canvas.growth_direction,
        envelope.rules.treat_subtrees_as_rigid_blocks,
        serde_json::to_string(&subtrees_summary).unwrap_or_else(|_| "[]".to_string()),
        user_prompt.trim()
    );

    let supports_vision = if validated_png.is_some() {
        detect_model_vision_capability(&client, endpoint, model_id).await
    } else {
        false
    };

    let mut used_vision = supports_vision && validated_png.is_some();
    let payload = build_chat_completions_payload(
        model_id,
        system_msg,
        &user_msg,
        if used_vision { validated_png } else { None },
    );

    let mut resp = client.post(&url).json(&payload).send().await;

    // Robuster Text-Only-Fallback, falls Ollama den multimodalen Vision-Aufruf ablehnt
    if used_vision {
        let should_fallback = match &resp {
            Err(_) => true,
            Ok(r) => !r.status().is_success(),
        };
        if should_fallback {
            used_vision = false;
            let text_payload = build_chat_completions_payload(model_id, system_msg, &user_msg, None);
            resp = client.post(&url).json(&text_payload).send().await;
        }
    }

    let resp = resp.map_err(|e| format!("Lokaler KI-Aufruf fehlgeschlagen: {}", e))?;

    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Lokale KI antwortete mit Fehler: {}", body));
    }

    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Ungültige JSON-Antwort der lokalen KI: {}", e))?;
    let content = val
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|s| s.as_str())
        .unwrap_or("");

    if let Some(json_str) = extract_json_object_from_llm(content) {
        if let Ok(parsed) = serde_json::from_str::<LocalAiDirectives>(&json_str) {
            return Ok((parsed, used_vision));
        }
    }

    Ok((
        LocalAiDirectives {
            rationale: Some(
                "Standard-Baumkontur-Direktiven angewendet (lokales Modell lieferte Freitext statt JSON)."
                    .to_string(),
            ),
            ..Default::default()
        },
        used_vision,
    ))
}

fn make_tree_silhouette_norm(
    u_min: f64,
    u_max: f64,
    v_min: f64,
    v_max: f64,
    crown_width_factor: f64,
    crown_roundness: f64,
) -> Vec<[f64; 2]> {
    let u_mid = (u_min + u_max) * 0.5;
    let w = (u_max - u_min).max(0.08);
    let h = (v_max - v_min).max(0.12);

    let trunk_half_w = w * 0.15;
    let trunk_top_v = v_min + h * 0.78;
    let crown_cy = v_min + h * 0.43;
    let crown_rx = (w * 0.48 * crown_width_factor.clamp(0.75, 1.35)).min(w * 0.495);
    let crown_ry = (h * 0.41 * crown_roundness.clamp(0.75, 1.30)).min(h * 0.43);

    let mut pts: Vec<[f64; 2]> = vec![
        [u_mid - trunk_half_w, v_max],
        [u_mid - trunk_half_w * 0.85, trunk_top_v],
    ];

    let samples = 36usize;
    let start_deg = 148.0f64;
    let end_deg = 392.0f64;
    for i in 0..=samples {
        let t = i as f64 / samples as f64;
        let deg = start_deg + (end_deg - start_deg) * t;
        let rad = deg.to_radians();
        let lobe = 1.0 + 0.04 * (t * std::f64::consts::PI * 5.0).sin();
        let u = (u_mid + crown_rx * lobe * rad.cos()).clamp(u_min, u_max);
        let v = (crown_cy + crown_ry * lobe * rad.sin()).clamp(v_min, v_max);
        pts.push([(u * 10000.0).round() / 10000.0, (v * 10000.0).round() / 10000.0]);
    }
    pts.push([u_mid + trunk_half_w * 0.85, trunk_top_v]);
    pts.push([u_mid + trunk_half_w, v_max]);
    pts
}

fn polygon_world_points(shape: &TargetZoneShapeDto, canvas: &AiCanvasSpec) -> Vec<[f64; 2]> {
    match shape {
        TargetZoneShapeDto::Polygon { points } => points
            .iter()
            .map(|[u, v]| [canvas.x + u * canvas.width, canvas.y + v * canvas.height])
            .collect(),
        TargetZoneShapeDto::CircleSector {
            cx,
            cy,
            outer_radius,
            ..
        } => {
            let wcx = canvas.x + cx * canvas.width;
            let wcy = canvas.y + cy * canvas.height;
            let r = (outer_radius * canvas.width.min(canvas.height)).max(10.0);
            (0..48)
                .map(|i| {
                    let a = (i as f64 / 48.0) * std::f64::consts::TAU;
                    [wcx + r * a.cos(), wcy + r * a.sin()]
                })
                .collect()
        }
        TargetZoneShapeDto::SvgPath { d, view_box } => {
            let (vx, vy, vw, vh) = match view_box {
                Some([x, y, w, h]) if *w > 0.0 && *h > 0.0 => (*x, *y, *w, *h),
                _ => (0.0, 0.0, 1.0, 1.0),
            };
            let mut nums = Vec::new();
            let mut buf = String::new();
            for ch in d.chars() {
                if ch.is_ascii_digit() || matches!(ch, '.' | '+' | '-' | 'e' | 'E') {
                    buf.push(ch);
                } else if !buf.is_empty() {
                    if let Ok(v) = buf.parse::<f64>() {
                        nums.push(v);
                    }
                    buf.clear();
                }
            }
            if !buf.is_empty() {
                if let Ok(v) = buf.parse::<f64>() {
                    nums.push(v);
                }
            }
            nums.chunks_exact(2)
                .map(|c| {
                    let u = (c[0] - vx) / vw;
                    let v = (c[1] - vy) / vh;
                    [canvas.x + u * canvas.width, canvas.y + v * canvas.height]
                })
                .collect()
        }
    }
}

fn horizontal_span_at_y(poly: &[[f64; 2]], y: f64) -> Option<(f64, f64)> {
    let mut xs = Vec::new();
    let n = poly.len();
    for i in 0..n {
        let [x1, y1] = poly[i];
        let [x2, y2] = poly[(i + 1) % n];
        if (y1 <= y && y < y2) || (y2 <= y && y < y1) {
            let t = (y - y1) / ((y2 - y1) + 1e-12);
            xs.push(x1 + t * (x2 - x1));
        }
    }
    if xs.len() < 2 {
        return None;
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut best: Option<(f64, f64)> = None;
    let mut best_w = -1.0;
    for pair in xs.chunks_exact(2) {
        let w = pair[1] - pair[0];
        if w > best_w {
            best_w = w;
            best = Some((pair[0], pair[1]));
        }
    }
    best
}

fn safe_chord_for_band(poly: &[[f64; 2]], y_top: f64, y_bot: f64, margin: f64) -> Option<(f64, f64)> {
    let s1 = horizontal_span_at_y(poly, y_top + 1.0)?;
    let s2 = horizontal_span_at_y(poly, (y_top + y_bot) * 0.5)?;
    let s3 = horizontal_span_at_y(poly, y_bot - 1.0)?;
    let left = s1.0.max(s2.0).max(s3.0) + margin;
    let right = s1.1.min(s2.1).min(s3.1) - margin;
    if right > left {
        Some((left, right))
    } else {
        None
    }
}

/// Nativer Rust-Geometrie-Optimierer für 300–1.000+ Kacheln innerhalb einer oder mehrerer Baum-Silhouetten.
/// Funktioniert 100 % ohne Python-Installation.
pub fn optimize_envelope_native_rust(
    envelope: &mut LgAiEnvelopeV1,
    directives: &LocalAiDirectives,
    force_generate_trees: bool,
    area_expansion_factor: f64,
) {
    let gap = directives
        .min_card_gap_px
        .unwrap_or(envelope.rules.min_card_gap_px)
        .clamp(6.0, 28.0);
    let respect_pins = envelope.rules.respect_pinned_elements;
    let rigid_subtrees = envelope.rules.treat_subtrees_as_rigid_blocks;
    let min_scale = directives
        .subtree_scale_min
        .unwrap_or(envelope.rules.allowed_subtree_scale_range[0])
        .clamp(0.45, 1.0);
    let max_scale = directives
        .subtree_scale_max
        .unwrap_or(envelope.rules.allowed_subtree_scale_range[1])
        .clamp(1.0, 1.4);
    let crown_w_factor = directives.crown_width_factor.unwrap_or(1.0);
    let crown_round = directives.crown_roundness.unwrap_or(1.0);
    let growth_bottom_up = envelope.canvas.growth_direction != "top_down";

    let node_by_id: HashMap<String, &design_ai_bridge::AiNodeSpec> =
        envelope.nodes.iter().map(|n| (n.id.clone(), n)).collect();
    let group_by_id: HashMap<String, &design_ai_bridge::AiGroupSpec> =
        envelope.groups.iter().map(|g| (g.id.clone(), g)).collect();
    let subtree_by_id: HashMap<String, &design_ai_bridge::AiSubtreeSpec> =
        envelope.subtrees.iter().map(|s| (s.id.clone(), s)).collect();
    let master_st_id = envelope
        .subtrees
        .iter()
        .find(|s| s.display_mode == "master")
        .map(|s| s.id.clone())
        .unwrap_or_else(|| "st1".to_string());

    let mut groups_by_st: HashMap<String, Vec<String>> = HashMap::new();
    for g in &envelope.groups {
        groups_by_st
            .entry(g.owner_subtree_id.clone())
            .or_default()
            .push(g.id.clone());
    }

    let mut active_st_ids: Vec<String> = envelope
        .subtrees
        .iter()
        .filter(|s| {
            groups_by_st.contains_key(&s.id)
                || (rigid_subtrees && s.display_mode != "master" && s.local_box.is_some())
        })
        .map(|s| s.id.clone())
        .collect();
    if active_st_ids.is_empty() {
        let mut keys: Vec<String> = groups_by_st.keys().cloned().collect();
        keys.sort();
        active_st_ids = keys;
    }

    // Optionale KI-Sortierung der Bäume (links -> rechts)
    if let Some(ref order) = directives.tree_order {
        let pos: HashMap<&String, usize> =
            order.iter().enumerate().map(|(i, id)| (id, i)).collect();
        active_st_ids.sort_by_key(|id| pos.get(id).copied().unwrap_or(usize::MAX));
    }

    // Hilfsfunktion: effektive lokale Box eines Subtrees (aus local_box oder Knoten-AABB)
    let resolve_subtree_local_box = |st_id: &str| -> (f64, f64, f64, f64, f64, f64) {
        if let Some(st) = subtree_by_id.get(st_id) {
            if let Some(ref lb) = st.local_box {
                if lb.w > 1.0 && lb.h > 1.0 {
                    let [px, py] = st
                        .pivot
                        .unwrap_or([lb.x + lb.w * 0.5, lb.y + lb.h * 0.5]);
                    return (lb.x, lb.y, lb.w, lb.h, px, py);
                }
            }
        }
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for n in envelope.nodes.iter().filter(|n| n.owner_subtree_id == st_id) {
            let sc = n.current_pos.scale.max(0.1);
            min_x = min_x.min(n.current_pos.x);
            min_y = min_y.min(n.current_pos.y);
            max_x = max_x.max(n.current_pos.x + n.w * sc);
            max_y = max_y.max(n.current_pos.y + n.h * sc);
        }
        if min_x.is_finite() && max_x > min_x && max_y > min_y {
            let w = max_x - min_x;
            let h = max_y - min_y;
            (min_x, min_y, w, h, min_x + w * 0.5, min_y + h * 0.5)
        } else {
            (0.0, 0.0, 260.0, 180.0, 130.0, 90.0)
        }
    };

    let should_gen_trees = force_generate_trees
        || directives.generate_trees.unwrap_or(false)
        || envelope.outer_shapes.is_empty();

    let outer_shapes_out: Vec<AiOuterShape> = if !should_gen_trees && !envelope.outer_shapes.is_empty() {
        envelope.outer_shapes.clone()
    } else {
        let mut weights = Vec::new();
        let mut total_area_needed = 0.0f64;
        for st_id in &active_st_ids {
            let is_rigid_block = rigid_subtrees && st_id != &master_st_id;
            let st_area: f64 = if is_rigid_block {
                let (_, _, bw, bh, _, _) = resolve_subtree_local_box(st_id);
                // Starre Blöcke benötigen genügend rechteckige Kronenbreite innerhalb der Silhouette
                ((bw + gap * 4.0) * (bh + gap * 4.0) * 1.85).max(80_000.0)
            } else {
                envelope
                    .nodes
                    .iter()
                    .filter(|n| &n.owner_subtree_id == st_id)
                    .map(|n| (n.w + gap) * (n.h + gap))
                    .sum::<f64>()
                    .max(40_000.0)
            };
            let boost = directives
                .tree_size_weights
                .as_ref()
                .and_then(|m| m.get(st_id).copied())
                .unwrap_or(1.0)
                .clamp(0.5, 2.0);
            let adj = st_area * boost;
            total_area_needed += adj;
            weights.push(adj.sqrt());
        }

        let min_canvas_area = (total_area_needed / 0.36) * area_expansion_factor.max(1.0);
        let cur_area = envelope.canvas.width * envelope.canvas.height;
        if cur_area < min_canvas_area {
            let factor = (min_canvas_area / cur_area.max(1.0)).sqrt();
            envelope.canvas.width = (envelope.canvas.width * factor).ceil();
            envelope.canvas.height = (envelope.canvas.height * factor).ceil();
        }

        let total_w: f64 = weights.iter().sum::<f64>().max(1.0);
        let max_w: f64 = weights.iter().copied().fold(1.0, f64::max);
        let n_trees = active_st_ids.len().max(1);
        let pad_u = 0.025;
        let usable_u = (1.0 - pad_u * (n_trees as f64 + 1.0)).max(0.2);
        let mut cursor_u = pad_u;

        let mut generated = Vec::with_capacity(active_st_ids.len());
        for (idx, st_id) in active_st_ids.iter().enumerate() {
            let frac = weights[idx] / total_w;
            let span_u = (usable_u * frac).max(0.14).min(0.96 - cursor_u);
            let u_min = cursor_u;
            let u_max = (u_min + span_u).min(0.98);
            cursor_u = u_max + pad_u;

            let height_ratio = 0.68 + 0.27 * (weights[idx] / max_w);
            let v_max = 0.96;
            let v_min = (v_max - height_ratio).max(0.04);

            let poly_pts = make_tree_silhouette_norm(
                u_min,
                u_max,
                v_min,
                v_max,
                crown_w_factor,
                crown_round,
            );
            generated.push(AiOuterShape {
                id: format!("z_tree_{}", idx + 1),
                assigned_subtree_ids: vec![st_id.clone()],
                target_fill_ratio: 0.68,
                shape: TargetZoneShapeDto::Polygon { points: poly_pts },
                local_name: None,
            });
        }
        generated
    };

    let mut zone_for_st: HashMap<String, usize> = HashMap::new();
    for (zi, z) in outer_shapes_out.iter().enumerate() {
        for st_id in &z.assigned_subtree_ids {
            zone_for_st.insert(st_id.clone(), zi);
        }
    }
    for (idx, st_id) in active_st_ids.iter().enumerate() {
        if !outer_shapes_out.is_empty() {
            zone_for_st
                .entry(st_id.clone())
                .or_insert(idx % outer_shapes_out.len());
        }
    }

    let mut subtree_placements: Vec<AiSubtreePlacement> = Vec::new();
    let mut group_placements: Vec<AiGroupPlacement> = Vec::new();
    let mut node_placements: Vec<AiNodePlacement> = Vec::new();
    let mut node_final_box: HashMap<String, (f64, f64, f64, f64)> = HashMap::new();

    for n in &envelope.nodes {
        if n.is_pinned && respect_pins {
            let sc = n.current_pos.scale.max(0.1);
            node_final_box.insert(
                n.id.clone(),
                (n.current_pos.x, n.current_pos.y, n.w * sc, n.h * sc),
            );
        }
    }

    for st_id in &active_st_ids {
        let Some(&zi) = zone_for_st.get(st_id) else {
            continue;
        };
        let z = &outer_shapes_out[zi];
        let poly = polygon_world_points(&z.shape, &envelope.canvas);
        if poly.len() < 3 {
            continue;
        }
        let poly_min_y = poly.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        let poly_max_y = poly.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);

        // FALL A: Eingebetteter Subtree als starrer Block -> ausschließlich über subtreePlacements platzieren!
        if rigid_subtrees && st_id != &master_st_id {
            let st_spec = subtree_by_id.get(st_id);
            if st_spec.map(|s| s.is_pinned).unwrap_or(false) && respect_pins {
                let (_, _, _, _, piv_x, piv_y) = resolve_subtree_local_box(st_id);
                let cur_x = st_spec.map(|s| s.current_x).unwrap_or(0.0);
                let cur_y = st_spec.map(|s| s.current_y).unwrap_or(0.0);
                let cur_sc = st_spec.map(|s| s.current_scale.max(0.1)).unwrap_or(1.0);
                for n in envelope.nodes.iter().filter(|n| &n.owner_subtree_id == st_id) {
                    let wx = piv_x + cur_x + (n.current_pos.x - piv_x) * cur_sc;
                    let wy = piv_y + cur_y + (n.current_pos.y - piv_y) * cur_sc;
                    let nsc = n.current_pos.scale.max(0.1) * cur_sc;
                    node_final_box.insert(n.id.clone(), (wx, wy, n.w * nsc, n.h * nsc));
                }
                continue;
            }

            let (lb_x, lb_y, lb_w, lb_h, piv_x, piv_y) = resolve_subtree_local_box(st_id);
            let lcx = lb_x + lb_w * 0.5;
            let lcy = lb_y + lb_h * 0.5;

            let poly_min_x = poly.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
            let poly_max_x = poly.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
            let mut chosen: Option<(f64, f64, f64)> = None;

            // Größtmögliche Skalierung innerhalb [min_scale, max_scale] suchen, sodass die Block-Box komplett im Polygon liegt
            for step in 0..=12 {
                let t = step as f64 / 12.0;
                let s = (1.0f64.clamp(min_scale, max_scale) * (1.0 - t) + min_scale * t)
                    .clamp(0.3, max_scale);
                let sw = lb_w * s;
                let sh = lb_h * s;
                let samples = 36usize;
                for si in 0..=samples {
                    let frac_y = si as f64 / samples as f64;
                    let y_top = poly_min_y + gap + frac_y * (poly_max_y - poly_min_y - sh - gap * 2.0).max(0.0);
                    let y_bot = y_top + sh;
                    if y_bot > poly_max_y - gap {
                        continue;
                    }
                    if let Some((xl, xr)) = safe_chord_for_band(&poly, y_top, y_bot, gap) {
                        if xr - xl >= sw {
                            let target_cx = (xl + xr) * 0.5;
                            let target_cy = y_top + sh * 0.5;
                            chosen = Some((target_cx, target_cy, s));
                            break;
                        }
                    }
                }
                if chosen.is_some() {
                    break;
                }
            }

            let (target_cx, target_cy, final_scale) = chosen.unwrap_or_else(|| {
                let poly_w = (poly_max_x - poly_min_x - gap * 2.0).max(60.0);
                let poly_h = (poly_max_y - poly_min_y - gap * 2.0).max(60.0);
                let fit_s = (poly_w / lb_w.max(1.0))
                    .min(poly_h / lb_h.max(1.0))
                    .clamp(0.3, max_scale);
                ((poly_min_x + poly_max_x) * 0.5, (poly_min_y + poly_max_y) * 0.5, fit_s)
            });

            let tx = target_cx - piv_x - (lcx - piv_x) * final_scale;
            let ty = target_cy - piv_y - (lcy - piv_y) * final_scale;
            let r2 = |v: f64| (v * 100.0).round() / 100.0;
            subtree_placements.push(AiSubtreePlacement {
                id: st_id.clone(),
                target_zone_id: Some(z.id.clone()),
                x: r2(tx),
                y: r2(ty),
                scale: (final_scale * 1000.0).round() / 1000.0,
                rotation_deg: 0.0,
            });

            for n in envelope.nodes.iter().filter(|n| &n.owner_subtree_id == st_id) {
                let wx = piv_x + tx + (n.current_pos.x - piv_x) * final_scale;
                let wy = piv_y + ty + (n.current_pos.y - piv_y) * final_scale;
                let nsc = n.current_pos.scale.max(0.1) * final_scale;
                node_final_box.insert(n.id.clone(), (wx, wy, n.w * nsc, n.h * nsc));
            }
            continue;
        }

        let mut by_level: BTreeMap<i32, Vec<String>> = BTreeMap::new();
        for gid in groups_by_st.get(st_id).cloned().unwrap_or_default() {
            if let Some(g) = group_by_id.get(&gid) {
                by_level.entry(g.level).or_default().push(gid);
            }
        }

        let scale_candidates = [
            1.0f64.clamp(min_scale, max_scale),
            0.93f64.clamp(min_scale, max_scale),
            0.85f64.clamp(min_scale, max_scale),
            0.76f64.clamp(min_scale, max_scale),
            min_scale,
        ];

        for candidate_scale in scale_candidates {
            let mut tmp_groups: Vec<AiGroupPlacement> = Vec::new();
            let mut tmp_nodes: Vec<AiNodePlacement> = Vec::new();
            let mut tmp_boxes: HashMap<String, (f64, f64, f64, f64)> = HashMap::new();
            let mut node_order_x: HashMap<String, f64> = HashMap::new();

            let pad_y = gap * 1.4;
            let mut cursor_y = if growth_bottom_up {
                poly_max_y - pad_y
            } else {
                poly_min_y + pad_y
            };
            let mut all_fit = true;

            for (_lvl, gids) in &by_level {
                let mut lvl_groups: Vec<(String, Vec<String>, bool)> = gids
                    .iter()
                    .filter_map(|gid| {
                        let g = group_by_id.get(gid)?;
                        Some((gid.clone(), g.member_node_ids.clone(), false))
                    })
                    .collect();

                lvl_groups.sort_by(|a, b| {
                    let bx = |gid: &str| {
                        group_by_id
                            .get(gid)
                            .and_then(|g| g.anchor_parent_node_id.as_ref())
                            .and_then(|pid| node_order_x.get(pid).copied())
                            .unwrap_or_else(|| {
                                group_by_id.get(gid).map(|g| g.current_box.x).unwrap_or(0.0)
                            })
                    };
                    bx(&a.0)
                        .partial_cmp(&bx(&b.0))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });

                let mut pending = lvl_groups;
                while !pending.is_empty() {
                    let first_members: Vec<&design_ai_bridge::AiNodeSpec> = pending[0]
                        .1
                        .iter()
                        .filter_map(|mid| node_by_id.get(mid).copied())
                        .collect();
                    let row_h = first_members
                        .iter()
                        .map(|m| m.h * candidate_scale)
                        .fold(64.0, f64::max);
                    let min_card_w = first_members
                        .iter()
                        .map(|m| m.w * candidate_scale)
                        .fold(f64::INFINITY, f64::min)
                        .min(200.0);

                    let mut found_band: Option<(f64, f64, f64, f64)> = None;
                    let step_y = gap.max(8.0);
                    let mut search_y = cursor_y;
                    for _ in 0..280 {
                        let (y_top, y_bot) = if growth_bottom_up {
                            (search_y - row_h, search_y)
                        } else {
                            (search_y, search_y + row_h)
                        };
                        if y_top < poly_min_y + 4.0 || y_bot > poly_max_y - 4.0 {
                            break;
                        }
                        if let Some((xl, xr)) = safe_chord_for_band(&poly, y_top, y_bot, gap) {
                            if xr - xl >= min_card_w {
                                found_band = Some((y_top, y_bot, xl, xr));
                                break;
                            }
                        }
                        search_y = if growth_bottom_up {
                            search_y - step_y
                        } else {
                            search_y + step_y
                        };
                    }

                    let Some((y_top, _y_bot, x_left, x_right)) = found_band else {
                        all_fit = false;
                        break;
                    };
                    let avail_w = x_right - x_left;

                    let mut row_items: Vec<(String, Vec<String>, bool)> = Vec::new();
                    let mut used_w = 0.0f64;
                    let mut next_pending: Vec<(String, Vec<String>, bool)> = Vec::new();

                    for (idx_g, (gid, member_ids, is_cont)) in pending.iter().enumerate() {
                        let members: Vec<&design_ai_bridge::AiNodeSpec> = member_ids
                            .iter()
                            .filter_map(|mid| node_by_id.get(mid).copied())
                            .collect();
                        if members.is_empty() {
                            continue;
                        }
                        let grp_w: f64 = members.iter().map(|m| m.w * candidate_scale).sum::<f64>()
                            + gap * (members.len().saturating_sub(1) as f64);
                        let extra = if row_items.is_empty() { 0.0 } else { gap * 1.4 };

                        if used_w + extra + grp_w <= avail_w {
                            row_items.push((gid.clone(), member_ids.clone(), *is_cont));
                            used_w += extra + grp_w;
                        } else if row_items.is_empty() {
                            let mut chunk = Vec::new();
                            let mut cw_acc = 0.0;
                            for m in &members {
                                let mw = m.w * candidate_scale;
                                let add = if chunk.is_empty() { mw } else { gap + mw };
                                if !chunk.is_empty() && cw_acc + add > avail_w {
                                    break;
                                }
                                chunk.push(m.id.clone());
                                cw_acc += add;
                            }
                            if chunk.is_empty() {
                                all_fit = false;
                                break;
                            }
                            let taken = chunk.len();
                            row_items.push((gid.clone(), chunk, *is_cont));
                            used_w = cw_acc;
                            if taken < members.len() {
                                let rem: Vec<String> =
                                    members[taken..].iter().map(|m| m.id.clone()).collect();
                                next_pending.push((gid.clone(), rem, true));
                            }
                            next_pending.extend_from_slice(&pending[idx_g + 1..]);
                            break;
                        } else {
                            next_pending.extend_from_slice(&pending[idx_g..]);
                            break;
                        }
                    }

                    if !all_fit || row_items.is_empty() {
                        all_fit = false;
                        break;
                    }

                    let parent_xs: Vec<f64> = row_items
                        .iter()
                        .filter_map(|(gid, _, _)| {
                            group_by_id
                                .get(gid)
                                .and_then(|g| g.anchor_parent_node_id.as_ref())
                                .and_then(|pid| node_order_x.get(pid).copied())
                        })
                        .collect();
                    let desired_center = if !parent_xs.is_empty() {
                        parent_xs.iter().sum::<f64>() / (parent_xs.len() as f64)
                    } else {
                        (x_left + x_right) * 0.5
                    };
                    let start_x = (desired_center - used_w * 0.5)
                        .max(x_left)
                        .min((x_right - used_w).max(x_left));

                    let mut cur_x = start_x;
                    let mut actual_row_h = row_h;

                    for (gid, member_ids, is_cont) in &row_items {
                        let g_start_x = cur_x;
                        for mid in member_ids {
                            let Some(m) = node_by_id.get(mid) else {
                                continue;
                            };
                            let mw = m.w * candidate_scale;
                            let mh = m.h * candidate_scale;
                            actual_row_h = actual_row_h.max(mh);
                            if !(m.is_pinned && respect_pins) {
                                tmp_nodes.push(AiNodePlacement {
                                    id: m.id.clone(),
                                    x: (cur_x * 100.0).round() / 100.0,
                                    y: (y_top * 100.0).round() / 100.0,
                                    scale: (candidate_scale * 1000.0).round() / 1000.0,
                                    rotation_deg: 0.0,
                                });
                                tmp_boxes.insert(m.id.clone(), (cur_x, y_top, mw, mh));
                                node_order_x.insert(m.id.clone(), cur_x + mw * 0.5);
                            } else if let Some(bx) = node_final_box.get(&m.id) {
                                node_order_x.insert(m.id.clone(), bx.0 + bx.2 * 0.5);
                            }
                            cur_x += mw + gap;
                        }
                        if !is_cont {
                            if let Some(orig_g) = group_by_id.get(gid) {
                                if !(orig_g.is_pinned && respect_pins) {
                                    let wrap_cols = if member_ids.len() < orig_g.member_node_ids.len() {
                                        Some(member_ids.len() as i32)
                                    } else {
                                        None
                                    };
                                    tmp_groups.push(AiGroupPlacement {
                                        id: gid.clone(),
                                        target_zone_id: Some(z.id.clone()),
                                        x: (g_start_x * 100.0).round() / 100.0,
                                        y: (y_top * 100.0).round() / 100.0,
                                        max_columns_per_row: wrap_cols,
                                        detach_from_level_band: true,
                                        scale: (candidate_scale * 1000.0).round() / 1000.0,
                                        rotation_deg: 0.0,
                                    });
                                }
                            }
                        }
                        cur_x += gap * 0.4;
                    }

                    cursor_y = if growth_bottom_up {
                        y_top - gap * 2.2
                    } else {
                        y_top + actual_row_h + gap * 2.2
                    };
                    pending = next_pending;
                }

                if !all_fit {
                    break;
                }
            }

            if all_fit {
                group_placements.extend(tmp_groups);
                node_placements.extend(tmp_nodes);
                node_final_box.extend(tmp_boxes);
                break;
            }
        }
    }

    // Orthogonale Edge-Waypoints mit gestaffelten Kanälen (interne Kanten starrer Subtrees unberührt lassen)
    let mut edge_waypoints: Vec<AiEdgeWaypointSolution> = Vec::new();
    let mut lane_counts: HashMap<i64, usize> = HashMap::new();
    for e in &envelope.edges {
        if e.is_pinned && respect_pins {
            continue;
        }
        let Some(grp) = group_by_id.get(&e.to_group_id) else {
            continue;
        };
        if rigid_subtrees {
            let from_in_sub = node_by_id
                .get(&e.from_node_id)
                .map(|n| n.owner_subtree_id != master_st_id)
                .unwrap_or(false);
            let to_in_sub = grp.owner_subtree_id != master_st_id;
            if from_in_sub && to_in_sub {
                continue;
            }
        }
        let Some(p_box) = node_final_box.get(&e.from_node_id) else {
            continue;
        };
        let child_boxes: Vec<&(f64, f64, f64, f64)> = grp
            .member_node_ids
            .iter()
            .filter_map(|mid| node_final_box.get(mid))
            .collect();
        if child_boxes.is_empty() {
            continue;
        }
        let px = p_box.0 + p_box.2 * 0.5;
        let py = if growth_bottom_up {
            p_box.1
        } else {
            p_box.1 + p_box.3
        };
        let cx = child_boxes.iter().map(|b| b.0 + b.2 * 0.5).sum::<f64>()
            / (child_boxes.len() as f64);
        let cy = if growth_bottom_up {
            child_boxes
                .iter()
                .map(|b| b.1 + b.3)
                .fold(f64::NEG_INFINITY, f64::max)
        } else {
            child_boxes
                .iter()
                .map(|b| b.1)
                .fold(f64::INFINITY, f64::min)
        };
        let band_key = (((py + cy) * 0.5) / 24.0).round() as i64;
        let lane_idx = *lane_counts.entry(band_key).and_modify(|c| *c += 1).or_insert(0);
        let mid_y = (py + cy) * 0.5 + (((lane_idx % 5) as f64) - 2.0) * 5.0;
        let r2 = |v: f64| (v * 100.0).round() / 100.0;
        edge_waypoints.push(AiEdgeWaypointSolution {
            id: e.id.clone(),
            waypoints: vec![
                [r2(px), r2(py)],
                [r2(px), r2(mid_y)],
                [r2(cx), r2(mid_y)],
                [r2(cx), r2(cy)],
            ],
        });
    }

    envelope.solution = AiLayoutSolution {
        outer_shapes: Some(outer_shapes_out),
        subtree_placements,
        group_placements,
        node_placements,
        edge_waypoints,
        background: envelope.solution.background.clone(),
    };
}

pub async fn run_local_ai_layout_pass(
    conn_factory: impl FnOnce(LgAiEnvelopeV1, AiImportRequest) -> Result<AiImportApplyResult, String>,
    preview_fn: impl Fn(&AiImportRequest) -> Result<design_ai_bridge::AiImportValidationReport, String>,
    envelope: LgAiEnvelopeV1,
    req: &LocalAiLayoutRunRequest,
) -> Result<LocalAiLayoutRunResult, String> {
    let endpoint = validate_loopback_endpoint(&req.endpoint_url)?;
    let (directives, used_vision) = query_local_llm_for_directives(
        &endpoint,
        &req.model_id,
        &envelope,
        &req.user_prompt,
        req.wireframe_png_data_url.as_deref(),
    )
    .await?;

    let mut iterations = 0usize;
    let mut best_envelope = envelope.clone();

    for attempt in 0..3 {
        iterations = attempt + 1;
        let expansion = 1.0 + (attempt as f64) * 0.35;
        let mut candidate = envelope.clone();
        optimize_envelope_native_rust(
            &mut candidate,
            &directives,
            req.force_generate_trees || attempt > 0,
            expansion,
        );
        let candidate_json = serde_json::to_string(&candidate)
            .map_err(|e| format!("Serialisierung fehlgeschlagen: {}", e))?;
        let check_req = AiImportRequest {
            document_id: req.export_request.document_id.clone(),
            envelope_json: candidate_json,
            current_nodes: req.export_request.nodes.clone(),
            current_groups: req.export_request.groups.clone(),
            current_edges: req.export_request.edges.clone(),
            canvas: Some(candidate.canvas.clone()),
        };
        let rep = preview_fn(&check_req)?;
        best_envelope = candidate;
        if rep.valid && rep.overlap_count == 0 && rep.out_of_bounds_count == 0 {
            break;
        }
    }

    let final_json = serde_json::to_string(&best_envelope)
        .map_err(|e| format!("Serialisierung fehlgeschlagen: {}", e))?;
    let final_import_req = AiImportRequest {
        document_id: req.export_request.document_id.clone(),
        envelope_json: final_json,
        current_nodes: req.export_request.nodes.clone(),
        current_groups: req.export_request.groups.clone(),
        current_edges: req.export_request.edges.clone(),
        canvas: Some(best_envelope.canvas.clone()),
    };

    let apply_result = conn_factory(best_envelope, final_import_req)?;
    let rationale = directives.rationale.unwrap_or_else(|| {
        format!(
            "Lokales Layout mit '{}' optimiert ({} Iteration(en)).",
            req.model_id, iterations
        )
    });

    Ok(LocalAiLayoutRunResult {
        apply_result,
        ai_rationale: rationale,
        optimizer_engine: "native_rust".to_string(),
        iterations,
        model_used: req.model_id.clone(),
        used_vision,
    })
}

// ============================================================================
// Automatisierte Tests (Stufe 2: Loopback-Guard, Hardware-Matrix, Optimierer)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design_ai_bridge::{
        AiBox2D, AiEdgeSpec, AiGroupSpec, AiNodePos, AiNodeSpec, AiPlacementRules, AiPrivacyMode,
        AiSubtreeSpec, LGAI_FORMAT_V1,
    };

    #[test]
    fn test_loopback_guard_rejects_non_localhost() {
        // Erlaubte Loopback-Adressen
        assert_eq!(
            validate_loopback_endpoint("http://127.0.0.1:11434").unwrap(),
            "http://127.0.0.1:11434"
        );
        assert_eq!(
            validate_loopback_endpoint("http://localhost:11435/v1").unwrap(),
            "http://127.0.0.1:11435"
        );
        assert_eq!(
            validate_loopback_endpoint("http://[::1]:11434").unwrap(),
            "http://[::1]:11434"
        );

        // Strikt abgewiesene Ziele (Cloud, LAN, HTTPS, Userinfo-Spoofing)
        let blocked = [
            "https://api.openai.com/v1",
            "https://api.anthropic.com",
            "http://api.openai.com:80",
            "http://192.168.1.10:11434",
            "http://10.0.0.5:11434",
            "http://0.0.0.0:11434",
            "http://8.8.8.8:11434",
            "https://127.0.0.1:11434",
            "http://127.0.0.1@evil.example.com:11434",
            "file:///etc/passwd",
        ];
        for bad in blocked {
            assert!(
                validate_loopback_endpoint(bad).is_err(),
                "Loopback-Guard muss '{}' hart abweisen!",
                bad
            );
        }
    }

    #[test]
    fn test_ollama_default_endpoint_config() {
        assert_eq!(DEFAULT_OLLAMA_ENDPOINT, "http://127.0.0.1:11434");
        assert_eq!(
            validate_loopback_endpoint(DEFAULT_OLLAMA_ENDPOINT).unwrap(),
            "http://127.0.0.1:11434"
        );
        // Abweichender lokaler OLLAMA_HOST-Port bleibt erlaubt
        assert_eq!(
            validate_loopback_endpoint("http://127.0.0.1:11435").unwrap(),
            "http://127.0.0.1:11435"
        );
        // Binärpfad-Auflösung liefert immer einen nicht-leeren Pfad
        assert!(!resolve_ollama_binary().as_os_str().is_empty());
    }

    #[test]
    fn test_hardware_model_recommendation_no_china() {
        // Kein Modell im kuratierten Katalog darf chinesischer Herkunft sein
        let forbidden = ["qwen", "deepseek", "yi", "baichuan", "glm", "chatglm", "ernie", "internlm"];
        for spec in CURATED_EU_US_MODELS {
            let low_id = spec.id.to_lowercase();
            let low_prov = spec.provider.to_lowercase();
            for bad in forbidden {
                assert!(
                    !low_id.contains(bad) && !low_prov.contains(bad),
                    "Verbotenes Modell '{}' im kuratierten Katalog!",
                    spec.id
                );
            }
            assert!(
                spec.region.starts_with("EU") || spec.region == "US",
                "Modell '{}' hat unerwartete Region '{}'",
                spec.id,
                spec.region
            );
            assert!(
                spec.origin_code == "EU" || spec.origin_code == "US",
                "Modell '{}' hat unerwarteten origin_code '{}'",
                spec.id,
                spec.origin_code
            );
            assert!(!spec.family_id.is_empty() && !spec.variant_label.is_empty());
        }

        // High VRAM (24 GB) -> Mistral Small 3.1 (24B, EU)
        let high = recommend_models_for_hardware(
            "RTX 4090".into(),
            24.0,
            "DXGI".into(),
            64.0,
            40.0,
            16,
            200.0,
            "C:\\models".into(),
        );
        assert_eq!(high.hardware_tier, "high");
        assert_eq!(high.recommended_model_id.as_deref(), Some("mistral-small3.1:24b"));
        assert!(high.disk_warning.is_none());

        // Medium VRAM (12 GB) -> Gemma 4 (12B, US)
        let med = recommend_models_for_hardware(
            "RTX 4070".into(),
            12.0,
            "DXGI".into(),
            32.0,
            20.0,
            12,
            100.0,
            "C:\\models".into(),
        );
        assert_eq!(med.hardware_tier, "medium");
        assert_eq!(med.recommended_model_id.as_deref(), Some("gemma4:12b"));

        // Compact VRAM (8 GB) -> Mistral 7B (EU)
        let compact = recommend_models_for_hardware(
            "RTX 4060".into(),
            8.0,
            "DXGI".into(),
            16.0,
            10.0,
            8,
            50.0,
            "C:\\models".into(),
        );
        assert_eq!(compact.hardware_tier, "compact");
        assert_eq!(compact.recommended_model_id.as_deref(), Some("mistral:7b"));

        // Knapper Festplattenspeicher (6 GB frei bei 24 GB VRAM) -> Warnung & kleineres Fallback-Modell (Gemma 4 E2B)
        let low_disk = recommend_models_for_hardware(
            "RTX 4090".into(),
            24.0,
            "DXGI".into(),
            64.0,
            40.0,
            16,
            6.0,
            "C:\\models".into(),
        );
        assert!(low_disk.disk_warning.is_some());
        assert_eq!(low_disk.recommended_model_id.as_deref(), Some("gemma4:e2b"));
    }

    #[test]
    fn test_validate_ollama_model_tag_and_origin_inference() {
        assert_eq!(validate_ollama_model_tag("gemma4:12b").unwrap(), "gemma4:12b");
        assert_eq!(validate_ollama_model_tag("  gemma4:e4b  ").unwrap(), "gemma4:e4b");
        assert_eq!(
            validate_ollama_model_tag("hf.co/user/model:Q4_K_M").unwrap(),
            "hf.co/user/model:Q4_K_M"
        );
        for bad in ["", "   ", "gemma4 12b", "gemma4:", "-bad", "/abs", "a;rm -rf /"] {
            assert!(
                validate_ollama_model_tag(bad).is_err(),
                "Ungültiges Modell-Tag '{}' hätte abgelehnt werden müssen!",
                bad
            );
        }
        assert_eq!(infer_model_origin_code("mistral-small3.1:24b").as_deref(), Some("EU"));
        assert_eq!(infer_model_origin_code("mistral-nemo:12b").as_deref(), Some("EU"));
        assert_eq!(infer_model_origin_code("gemma4:12b").as_deref(), Some("US"));
        assert_eq!(infer_model_origin_code("llama3.3:70b").as_deref(), Some("US"));
        assert_eq!(infer_model_origin_code("qwen2.5:14b").as_deref(), Some("CN"));
        assert_eq!(infer_model_origin_code("deepseek-r1:8b").as_deref(), Some("CN"));
        assert_eq!(infer_model_origin_code("custom-model:latest"), None);
    }

    #[test]
    fn test_native_tree_silhouette_optimizer_zero_overlaps() {
        let mut nodes = Vec::new();
        let mut groups = Vec::new();
        let mut edges = Vec::new();
        for g in 1..=10 {
            let st = if g <= 6 { "st1" } else { "st2" };
            let lvl = ((g - 1) % 4) + 1;
            let parent = if g == 1 || g == 7 {
                None
            } else {
                Some(format!("n{}", ((g - 2) * 3) + 1))
            };
            let members: Vec<String> = (1..=3).map(|k| format!("n{}", (g - 1) * 3 + k)).collect();
            for (si, mid) in members.iter().enumerate() {
                nodes.push(AiNodeSpec {
                    id: mid.clone(),
                    group_id: format!("g{}", g),
                    owner_subtree_id: st.to_string(),
                    level: lvl,
                    sibling_order: si,
                    w: 168.0,
                    h: 72.0,
                    is_capsule: false,
                    is_pinned: false,
                    current_pos: AiNodePos {
                        x: 100.0,
                        y: 100.0,
                        scale: 1.0,
                    },
                    local_label: None,
                });
            }
            if let Some(ref pid) = parent {
                edges.push(AiEdgeSpec {
                    id: format!("e{}", g),
                    from_node_id: pid.clone(),
                    to_group_id: format!("g{}", g),
                    is_pinned: false,
                    current_waypoints: vec![],
                });
            }
            groups.push(AiGroupSpec {
                id: format!("g{}", g),
                owner_subtree_id: st.to_string(),
                anchor_parent_node_id: parent,
                level: lvl,
                member_node_ids: members,
                max_columns_per_row: None,
                is_pinned: false,
                current_zone_id: None,
                current_box: AiBox2D {
                    x: 100.0,
                    y: 100.0,
                    w: 524.0,
                    h: 72.0,
                },
            });
        }

        let mut env = LgAiEnvelopeV1 {
            format: LGAI_FORMAT_V1.to_string(),
            exported_at: "2026-12-19T18:00:00Z".to_string(),
            document_token: "doc_test".to_string(),
            privacy_mode: AiPrivacyMode::ZeroPii,
            dimension_rounding_px: 4,
            canvas: AiCanvasSpec {
                x: 0.0,
                y: 0.0,
                width: 2400.0,
                height: 1800.0,
                growth_direction: "bottom_up".to_string(),
            },
            rules: AiPlacementRules::default(),
            outer_shapes: vec![],
            subtrees: vec![
                AiSubtreeSpec {
                    id: "st1".to_string(),
                    anchor_node_id: "n1".to_string(),
                    parent_subtree_id: None,
                    display_mode: "master".to_string(),
                    node_count: 18,
                    generation_span: 4,
                    is_pinned: false,
                    current_zone_id: None,
                    current_scale: 1.0,
                    current_x: 0.0,
                    current_y: 0.0,
                    local_box: None,
                    pivot: None,
                    local_name: None,
                },
                AiSubtreeSpec {
                    id: "st2".to_string(),
                    anchor_node_id: "n19".to_string(),
                    parent_subtree_id: Some("st1".to_string()),
                    display_mode: "inline".to_string(),
                    node_count: 12,
                    generation_span: 4,
                    is_pinned: false,
                    current_zone_id: None,
                    current_scale: 1.0,
                    current_x: 0.0,
                    current_y: 0.0,
                    local_box: None,
                    pivot: None,
                    local_name: None,
                },
            ],
            groups,
            nodes,
            edges,
            solution: AiLayoutSolution::default(),
        };

        optimize_envelope_native_rust(&mut env, &LocalAiDirectives::default(), true, 1.0);
        let shapes = env.solution.outer_shapes.as_ref().unwrap();
        assert_eq!(shapes.len(), 2);
        assert_eq!(env.solution.node_placements.len(), 30);
        assert!(!env.solution.edge_waypoints.is_empty());

        // Prüfen: 0 paarweise Kachel-Überlappungen
        let np = &env.solution.node_placements;
        for i in 0..np.len() {
            for j in (i + 1)..np.len() {
                let w1 = 168.0 * np[i].scale;
                let h1 = 72.0 * np[i].scale;
                let w2 = 168.0 * np[j].scale;
                let h2 = 72.0 * np[j].scale;
                let ox = (np[i].x + w1).min(np[j].x + w2) - np[i].x.max(np[j].x);
                let oy = (np[i].y + h1).min(np[j].y + h2) - np[i].y.max(np[j].y);
                assert!(
                    !(ox > 0.5 && oy > 0.5),
                    "Überlappung zwischen {} und {} entdeckt!",
                    np[i].id,
                    np[j].id
                );
            }
        }
    }

    #[test]
    fn test_native_optimizer_rigid_subtree_blocks_collision_free() {
        // Master (st1) mit 2 Kacheln + 2 separat optimierte eingebettete Stämme (st2, st3)
        let nodes = vec![
            AiNodeSpec {
                id: "n1".into(),
                group_id: "g1".into(),
                owner_subtree_id: "st1".into(),
                level: 1,
                sibling_order: 0,
                w: 168.0,
                h: 72.0,
                is_capsule: false,
                is_pinned: false,
                current_pos: AiNodePos { x: 400.0, y: 900.0, scale: 1.0 },
                local_label: None,
            },
            AiNodeSpec {
                id: "n2".into(),
                group_id: "g2".into(),
                owner_subtree_id: "st1".into(),
                level: 2,
                sibling_order: 0,
                w: 168.0,
                h: 72.0,
                is_capsule: false,
                is_pinned: false,
                current_pos: AiNodePos { x: 400.0, y: 760.0, scale: 1.0 },
                local_label: None,
            },
            // st2 interne Kacheln (kollisionsfrei in st2-lokaler Box [100..460, 200..420])
            AiNodeSpec {
                id: "n3".into(),
                group_id: "g3".into(),
                owner_subtree_id: "st2".into(),
                level: 2,
                sibling_order: 0,
                w: 168.0,
                h: 72.0,
                is_capsule: false,
                is_pinned: false,
                current_pos: AiNodePos { x: 100.0, y: 340.0, scale: 1.0 },
                local_label: None,
            },
            AiNodeSpec {
                id: "n4".into(),
                group_id: "g4".into(),
                owner_subtree_id: "st2".into(),
                level: 3,
                sibling_order: 0,
                w: 168.0,
                h: 72.0,
                is_capsule: false,
                is_pinned: false,
                current_pos: AiNodePos { x: 288.0, y: 200.0, scale: 1.0 },
                local_label: None,
            },
            // st3 interne Kacheln (kollisionsfrei in st3-lokaler Box [600..960, 200..420])
            AiNodeSpec {
                id: "n5".into(),
                group_id: "g5".into(),
                owner_subtree_id: "st3".into(),
                level: 2,
                sibling_order: 0,
                w: 168.0,
                h: 72.0,
                is_capsule: false,
                is_pinned: false,
                current_pos: AiNodePos { x: 600.0, y: 340.0, scale: 1.0 },
                local_label: None,
            },
            AiNodeSpec {
                id: "n6".into(),
                group_id: "g6".into(),
                owner_subtree_id: "st3".into(),
                level: 3,
                sibling_order: 0,
                w: 168.0,
                h: 72.0,
                is_capsule: false,
                is_pinned: false,
                current_pos: AiNodePos { x: 788.0, y: 200.0, scale: 1.0 },
                local_label: None,
            },
        ];

        let groups = vec![
            AiGroupSpec {
                id: "g1".into(),
                owner_subtree_id: "st1".into(),
                anchor_parent_node_id: None,
                level: 1,
                member_node_ids: vec!["n1".into()],
                max_columns_per_row: None,
                is_pinned: false,
                current_zone_id: None,
                current_box: AiBox2D { x: 400.0, y: 900.0, w: 168.0, h: 72.0 },
            },
            AiGroupSpec {
                id: "g2".into(),
                owner_subtree_id: "st1".into(),
                anchor_parent_node_id: Some("n1".into()),
                level: 2,
                member_node_ids: vec!["n2".into()],
                max_columns_per_row: None,
                is_pinned: false,
                current_zone_id: None,
                current_box: AiBox2D { x: 400.0, y: 760.0, w: 168.0, h: 72.0 },
            },
            AiGroupSpec {
                id: "g3".into(),
                owner_subtree_id: "st2".into(),
                anchor_parent_node_id: Some("n1".into()),
                level: 2,
                member_node_ids: vec!["n3".into()],
                max_columns_per_row: None,
                is_pinned: false,
                current_zone_id: None,
                current_box: AiBox2D { x: 100.0, y: 340.0, w: 168.0, h: 72.0 },
            },
            AiGroupSpec {
                id: "g4".into(),
                owner_subtree_id: "st2".into(),
                anchor_parent_node_id: Some("n3".into()),
                level: 3,
                member_node_ids: vec!["n4".into()],
                max_columns_per_row: None,
                is_pinned: false,
                current_zone_id: None,
                current_box: AiBox2D { x: 288.0, y: 200.0, w: 168.0, h: 72.0 },
            },
            AiGroupSpec {
                id: "g5".into(),
                owner_subtree_id: "st3".into(),
                anchor_parent_node_id: Some("n1".into()),
                level: 2,
                member_node_ids: vec!["n5".into()],
                max_columns_per_row: None,
                is_pinned: false,
                current_zone_id: None,
                current_box: AiBox2D { x: 600.0, y: 340.0, w: 168.0, h: 72.0 },
            },
            AiGroupSpec {
                id: "g6".into(),
                owner_subtree_id: "st3".into(),
                anchor_parent_node_id: Some("n5".into()),
                level: 3,
                member_node_ids: vec!["n6".into()],
                max_columns_per_row: None,
                is_pinned: false,
                current_zone_id: None,
                current_box: AiBox2D { x: 788.0, y: 200.0, w: 168.0, h: 72.0 },
            },
        ];

        let edges = vec![
            AiEdgeSpec { id: "e_master".into(), from_node_id: "n1".into(), to_group_id: "g2".into(), is_pinned: false, current_waypoints: vec![] },
            AiEdgeSpec { id: "e_to_st2".into(), from_node_id: "n1".into(), to_group_id: "g3".into(), is_pinned: false, current_waypoints: vec![] },
            AiEdgeSpec { id: "e_in_st2".into(), from_node_id: "n3".into(), to_group_id: "g4".into(), is_pinned: false, current_waypoints: vec![] },
            AiEdgeSpec { id: "e_in_st3".into(), from_node_id: "n5".into(), to_group_id: "g6".into(), is_pinned: false, current_waypoints: vec![] },
        ];

        let mut env = LgAiEnvelopeV1 {
            format: LGAI_FORMAT_V1.to_string(),
            exported_at: "2026-12-19T18:45:00Z".to_string(),
            document_token: "doc_rigid".to_string(),
            privacy_mode: AiPrivacyMode::ZeroPii,
            dimension_rounding_px: 4,
            canvas: AiCanvasSpec {
                x: 0.0,
                y: 0.0,
                width: 2400.0,
                height: 1600.0,
                growth_direction: "bottom_up".to_string(),
            },
            rules: AiPlacementRules {
                treat_subtrees_as_rigid_blocks: true,
                ..Default::default()
            },
            outer_shapes: vec![],
            subtrees: vec![
                AiSubtreeSpec {
                    id: "st1".into(),
                    anchor_node_id: "n1".into(),
                    parent_subtree_id: None,
                    display_mode: "master".into(),
                    node_count: 2,
                    generation_span: 2,
                    is_pinned: false,
                    current_zone_id: None,
                    current_scale: 1.0,
                    current_x: 0.0,
                    current_y: 0.0,
                    local_box: None,
                    pivot: None,
                    local_name: None,
                },
                AiSubtreeSpec {
                    id: "st2".into(),
                    anchor_node_id: "n3".into(),
                    parent_subtree_id: Some("st1".into()),
                    display_mode: "inline".into(),
                    node_count: 2,
                    generation_span: 2,
                    is_pinned: false,
                    current_zone_id: None,
                    current_scale: 1.0,
                    current_x: 0.0,
                    current_y: 0.0,
                    local_box: Some(AiBox2D { x: 100.0, y: 200.0, w: 356.0, h: 212.0 }),
                    pivot: Some([184.0, 376.0]),
                    local_name: None,
                },
                AiSubtreeSpec {
                    id: "st3".into(),
                    anchor_node_id: "n5".into(),
                    parent_subtree_id: Some("st1".into()),
                    display_mode: "inline".into(),
                    node_count: 2,
                    generation_span: 2,
                    is_pinned: false,
                    current_zone_id: None,
                    current_scale: 1.0,
                    current_x: 0.0,
                    current_y: 0.0,
                    local_box: Some(AiBox2D { x: 600.0, y: 200.0, w: 356.0, h: 212.0 }),
                    pivot: Some([684.0, 376.0]),
                    local_name: None,
                },
            ],
            groups,
            nodes,
            edges,
            solution: AiLayoutSolution::default(),
        };

        optimize_envelope_native_rust(&mut env, &LocalAiDirectives::default(), true, 1.0);

        // Beide eingebetteten Stämme wurden als starre Blöcke über subtree_placements platziert
        assert_eq!(env.solution.subtree_placements.len(), 2);
        assert!(env.solution.subtree_placements.iter().all(|sp| sp.target_zone_id.is_some()));

        // Keine internen Gruppen, Kacheln oder Kanten von st2 / st3 wurden angefasst!
        assert!(env.solution.group_placements.iter().all(|g| g.id == "g1" || g.id == "g2"));
        assert!(env.solution.node_placements.iter().all(|n| n.id == "n1" || n.id == "n2"));
        assert!(!env.solution.edge_waypoints.iter().any(|e| e.id == "e_in_st2" || e.id == "e_in_st3"));

        // Transformierte Weltboxen aller 6 Kacheln sind paarweise kollisionsfrei!
        let st_place_map: HashMap<String, &AiSubtreePlacement> = env
            .solution
            .subtree_placements
            .iter()
            .map(|sp| (sp.id.clone(), sp))
            .collect();
        let st_spec_map: HashMap<String, &design_ai_bridge::AiSubtreeSpec> = env
            .subtrees
            .iter()
            .map(|s| (s.id.clone(), s))
            .collect();
        let node_place_map: HashMap<String, &AiNodePlacement> = env
            .solution
            .node_placements
            .iter()
            .map(|np| (np.id.clone(), np))
            .collect();

        let mut world_boxes: Vec<(String, f64, f64, f64, f64)> = Vec::new();
        for n in &env.nodes {
            let (mut x, mut y, mut sc) = if let Some(np) = node_place_map.get(&n.id) {
                (np.x, np.y, np.scale)
            } else {
                (n.current_pos.x, n.current_pos.y, n.current_pos.scale)
            };
            if let Some(sp) = st_place_map.get(&n.owner_subtree_id) {
                let [px, py] = st_spec_map[&n.owner_subtree_id].pivot.unwrap();
                x = px + sp.x + (x - px) * sp.scale;
                y = py + sp.y + (y - py) * sp.scale;
                sc *= sp.scale;
            }
            world_boxes.push((n.id.clone(), x, y, n.w * sc, n.h * sc));
        }

        for i in 0..world_boxes.len() {
            for j in (i + 1)..world_boxes.len() {
                let (_, x1, y1, w1, h1) = world_boxes[i];
                let (_, x2, y2, w2, h2) = world_boxes[j];
                let ox = (x1 + w1).min(x2 + w2) - x1.max(x2);
                let oy = (y1 + h1).min(y2 + h2) - y1.max(y2);
                assert!(
                    !(ox > 0.5 && oy > 0.5),
                    "Kollision im Rigid-Block-Modus zwischen {} und {}!",
                    world_boxes[i].0,
                    world_boxes[j].0
                );
            }
        }
    }

    #[test]
    fn test_wireframe_png_data_url_validation() {
        // Minimal gültiges 1x1-PNG (Base64)
        let valid_png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
        assert_eq!(validate_wireframe_png_data_url(valid_png).unwrap(), valid_png);

        // SVG, JPEG, HTTP-URLs, defektes Base64 und falsche Magic-Bytes müssen abgewiesen werden
        let invalid_cases = [
            "",
            "   ",
            "data:image/svg+xml;base64,PHN2Zz48L3N2Zz4=",
            "data:image/jpeg;base64,/9j/4AAQSkZJRg==",
            "http://127.0.0.1:11434/wireframe.png",
            "data:image/png;base64,",
            "data:image/png;base64,!!!not_base64!!!",
            "data:image/png;base64,SGVsbG8gd29ybGQh", // gültiges Base64, aber kein PNG-Header
        ];
        for bad in invalid_cases {
            assert!(
                validate_wireframe_png_data_url(bad).is_err(),
                "Ungültige Wireframe-URL '{}' hätte abgelehnt werden müssen!",
                bad
            );
        }

        // Übergröße (> 6 MB) muss abgewiesen werden
        let oversized = format!(
            "data:image/png;base64,{}",
            "A".repeat(MAX_WIREFRAME_PNG_DATA_URL_BYTES + 16)
        );
        assert!(validate_wireframe_png_data_url(&oversized).is_err());
    }

    #[test]
    fn test_chat_payload_vision_vs_text_only() {
        let valid_png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";

        // Kuratierte Modelle melden korrekte Vision-Fähigkeit
        assert_eq!(curated_model_vision_support("gemma4:12b"), Some(true));
        assert_eq!(curated_model_vision_support("gemma4:e4b"), Some(true));
        assert_eq!(curated_model_vision_support("gemma4:e2b"), Some(true));
        assert_eq!(curated_model_vision_support("mistral-small3.1:24b"), Some(true));
        assert_eq!(curated_model_vision_support("phi4:14b"), Some(false));
        assert_eq!(curated_model_vision_support("devstral:24b"), Some(false));
        assert_eq!(curated_model_vision_support("custom-vision:latest"), None);

        // 1. Vision-Payload enthält multimodales Array mit Text + image_url sowie Vision-Systemhinweis
        let vision_payload = build_chat_completions_payload(
            "gemma4:12b",
            "BASE_SYSTEM",
            "USER_PROMPT",
            Some(valid_png),
        );
        let sys_v = vision_payload["messages"][0]["content"].as_str().unwrap();
        assert!(sys_v.contains("BASE_SYSTEM"));
        assert!(sys_v.contains("Wireframe-PNG"));
        let content_arr = vision_payload["messages"][1]["content"].as_array().unwrap();
        assert_eq!(content_arr.len(), 2);
        assert_eq!(content_arr[0]["type"], "text");
        assert_eq!(content_arr[0]["text"], "USER_PROMPT");
        assert_eq!(content_arr[1]["type"], "image_url");
        assert_eq!(content_arr[1]["image_url"]["url"], valid_png);

        // 2. Text-Only-Payload nutzt reinen String-Content ohne image_url
        let text_payload = build_chat_completions_payload(
            "phi4:14b",
            "BASE_SYSTEM",
            "USER_PROMPT",
            None,
        );
        assert_eq!(text_payload["messages"][0]["content"].as_str().unwrap(), "BASE_SYSTEM");
        assert_eq!(text_payload["messages"][1]["content"].as_str().unwrap(), "USER_PROMPT");
        assert!(text_payload["messages"][1]["content"].as_array().is_none());
    }
}
