//! App-weite MCP-Konfiguration (`default_app_dir/mcp_config.json`).
//!
//! Client-Profile und SHA-256-gehashte Bearer-Tokens liegen strikt außerhalb von
//! `<tree>.db`, damit Zugangs-Tokens niemals in `.lgproj`-Exporte, Backups oder
//! geteilte Netzwerk-Ordner gelangen.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::Utc;
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

use crate::mcp_data_layer::McpAccessTier;

pub const DEFAULT_MCP_PORT: u16 = 17840;
pub const MCP_CONFIG_FILENAME: &str = "mcp_config.json";
pub const MCP_TOKEN_PREFIX: &str = "lgmcp_";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpProfileKind {
    CloudSafe,
    LocalOnlyOllama,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpClientProfile {
    pub id: String,
    pub name: String,
    pub profile_kind: McpProfileKind,
    pub token_sha256: String,
    pub token_prefix: String,
    pub max_tier: McpAccessTier,
    #[serde(default)]
    pub allow_design_write: bool,
    #[serde(default)]
    pub allow_research_task_notes: bool,
    #[serde(default)]
    pub allow_staging_proposals: bool,
    #[serde(default)]
    pub allow_local_media: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
    pub created_at: String,
    #[serde(default)]
    pub last_used_at: Option<String>,
}

fn default_true() -> bool {
    true
}

/// Sicheres Frontend-DTO ohne `token_sha256`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpClientProfilePublicDto {
    pub id: String,
    pub name: String,
    pub profile_kind: McpProfileKind,
    pub token_prefix: String,
    pub max_tier: McpAccessTier,
    pub allow_design_write: bool,
    pub allow_research_task_notes: bool,
    pub allow_staging_proposals: bool,
    pub allow_local_media: bool,
    pub is_active: bool,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

impl From<&McpClientProfile> for McpClientProfilePublicDto {
    fn from(p: &McpClientProfile) -> Self {
        Self {
            id: p.id.clone(),
            name: p.name.clone(),
            profile_kind: p.profile_kind,
            token_prefix: p.token_prefix.clone(),
            max_tier: p.max_tier,
            allow_design_write: p.allow_design_write,
            allow_research_task_notes: p.allow_research_task_notes,
            allow_staging_proposals: p.allow_staging_proposals,
            allow_local_media: p.allow_local_media,
            is_active: p.is_active,
            created_at: p.created_at.clone(),
            last_used_at: p.last_used_at.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpConfigFile {
    /// Standardmäßig `false`: manuelle Aktivierung pro Sitzung erforderlich.
    #[serde(default)]
    pub auto_start_on_launch: bool,
    #[serde(default = "default_mcp_port")]
    pub port: u16,
    #[serde(default)]
    pub profiles: Vec<McpClientProfile>,
}

fn default_mcp_port() -> u16 {
    DEFAULT_MCP_PORT
}

impl Default for McpConfigFile {
    fn default() -> Self {
        Self {
            auto_start_on_launch: false,
            port: DEFAULT_MCP_PORT,
            profiles: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMcpProfileInput {
    pub name: String,
    pub profile_kind: McpProfileKind,
    pub max_tier: McpAccessTier,
    #[serde(default)]
    pub allow_design_write: bool,
    #[serde(default)]
    pub allow_research_task_notes: bool,
    #[serde(default)]
    pub allow_staging_proposals: bool,
    #[serde(default)]
    pub allow_local_media: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateMcpProfileInput {
    pub id: String,
    pub name: String,
    pub max_tier: McpAccessTier,
    pub allow_design_write: bool,
    pub allow_research_task_notes: bool,
    pub allow_staging_proposals: bool,
    pub allow_local_media: bool,
    pub is_active: bool,
}

/// Einmal-Antwort beim Erstellen oder Rotieren eines Client-Tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpProfileTokenCreatedDto {
    pub profile: McpClientProfilePublicDto,
    pub plaintext_token: String,
    pub mcp_servers_snippet: String,
}

pub fn mcp_config_path(default_app_dir: &Path) -> PathBuf {
    default_app_dir.join(MCP_CONFIG_FILENAME)
}

pub fn load_mcp_config(default_app_dir: &Path) -> McpConfigFile {
    let path = mcp_config_path(default_app_dir);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut parsed) = serde_json::from_str::<McpConfigFile>(&raw) {
            if parsed.port == 0 {
                parsed.port = DEFAULT_MCP_PORT;
            }
            return parsed;
        }
    }
    McpConfigFile::default()
}

pub fn save_mcp_config(default_app_dir: &Path, cfg: &McpConfigFile) -> Result<(), String> {
    fs::create_dir_all(default_app_dir)
        .map_err(|e| format!("MCP-Konfigurationsordner konnte nicht erstellt werden: {}", e))?;
    let path = mcp_config_path(default_app_dir);
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("MCP-Konfiguration konnte nicht serialisiert werden: {}", e))?;
    let tmp_path = default_app_dir.join(format!(
        ".{}.{}.tmp",
        MCP_CONFIG_FILENAME,
        uuid::Uuid::new_v4().simple()
    ));
    fs::write(&tmp_path, json.as_bytes())
        .map_err(|e| format!("Temporäre MCP-Konfiguration konnte nicht geschrieben werden: {}", e))?;
    if let Err(e) = fs::rename(&tmp_path, &path) {
        // Fallback für Windows, falls Zieldatei existiert und rename fehlschlägt
        let write_res = fs::write(&path, json.as_bytes());
        let _ = fs::remove_file(&tmp_path);
        write_res.map_err(|we| {
            format!(
                "MCP-Konfiguration konnte nicht gespeichert werden ({} / {})",
                e, we
            )
        })?;
    }
    Ok(())
}

/// Validiert die zulässige Kombination aus Profiltyp, Daten-Schicht und Medien-Flag.
/// `CloudSafe` darf maximal `Tier2bHistoricalPublic` (explizites Opt-in für
/// historisch freie Personen ohne `NOTE`s) nutzen; `Tier3FullLocal` sowie
/// lokaler Medien-/Scan-Zugriff bleiben dauerhaft `LocalOnlyOllama` vorbehalten.
pub fn validate_profile_policy(
    kind: McpProfileKind,
    max_tier: McpAccessTier,
    allow_local_media: bool,
) -> Result<(), String> {
    match kind {
        McpProfileKind::CloudSafe => {
            if max_tier > McpAccessTier::Tier2bHistoricalPublic {
                return Err(format!(
                    "Cloud-sichere Profile dürfen maximal Tier 2b (tier2b_historical_public) nutzen (angefordert: {}).",
                    max_tier.as_str()
                ));
            }
            if allow_local_media {
                return Err(
                    "Lokaler Medien-/Scan-Zugriff ist für Cloud-sichere Profile dauerhaft gesperrt."
                        .to_string(),
                );
            }
        }
        McpProfileKind::LocalOnlyOllama => {
            if allow_local_media && max_tier < McpAccessTier::Tier3FullLocal {
                return Err(
                    "Lokaler Medien-/Scan-Zugriff erfordert ein LocalOnlyOllama-Profil mit Tier 3."
                        .to_string(),
                );
            }
        }
    }
    Ok(())
}

/// Validiert einen TCP-Port für `127.0.0.1` (keine privilegierten Systemports < 1024).
pub fn validate_mcp_port(port: u16) -> Result<u16, String> {
    if port < 1024 {
        return Err("Der MCP-Port muss zwischen 1024 und 65535 liegen.".to_string());
    }
    Ok(port)
}

pub fn hash_bearer_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Erzeugt ein kryptografisch zufälliges Bearer-Token (`lgmcp_<32-byte-base64url>`).
/// Gibt `(plaintext_token, token_prefix, token_sha256)` zurück.
pub fn generate_bearer_token() -> (String, String, String) {
    let mut random_bytes = [0u8; 32];
    OsRng.fill_bytes(&mut random_bytes);
    let plaintext = format!("{}{}", MCP_TOKEN_PREFIX, URL_SAFE_NO_PAD.encode(random_bytes));
    let prefix: String = plaintext.chars().take(12).collect();
    let sha256_hex = hash_bearer_token(&plaintext);
    (plaintext, prefix, sha256_hex)
}

/// Constant-Time Byte-Vergleich gegen Timing-Angriffe auf Bearer-Token-Hashes.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let max_len = a.len().max(b.len());
    let mut diff: u8 = (a.len() ^ b.len()) as u8;
    for i in 0..max_len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        diff |= x ^ y;
    }
    diff == 0
}

/// Prüft ein eingehendes Bearer-Token in konstanter Zeit gegen alle aktiven Profile.
/// Iteriert absichtlich über alle Einträge ohne Früh-Ausstieg.
pub fn authenticate_bearer_token(cfg: &McpConfigFile, token: &str) -> Option<McpClientProfile> {
    let candidate = token.trim();
    if candidate.is_empty() {
        return None;
    }
    let candidate_hash = hash_bearer_token(candidate);
    let candidate_bytes = candidate_hash.as_bytes();
    let mut matched: Option<McpClientProfile> = None;
    for profile in &cfg.profiles {
        let is_match = constant_time_eq(candidate_bytes, profile.token_sha256.as_bytes());
        if is_match && profile.is_active {
            matched = Some(profile.clone());
        }
    }
    matched
}

pub fn build_client_config_snippet(port: u16, token: &str) -> String {
    let snippet = serde_json::json!({
        "mcpServers": {
            "lineagegraph": {
                "url": format!("http://127.0.0.1:{}/mcp", port),
                "headers": {
                    "Authorization": format!("Bearer {}", token)
                }
            }
        }
    });
    serde_json::to_string_pretty(&snippet).unwrap_or_default()
}

pub fn create_profile(
    cfg: &mut McpConfigFile,
    input: CreateMcpProfileInput,
) -> Result<McpProfileTokenCreatedDto, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("Bitte einen Profilnamen angeben.".to_string());
    }
    validate_profile_policy(input.profile_kind, input.max_tier, input.allow_local_media)?;

    let (plaintext, token_prefix, token_sha256) = generate_bearer_token();
    let profile = McpClientProfile {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        profile_kind: input.profile_kind,
        token_sha256,
        token_prefix,
        max_tier: input.max_tier,
        allow_design_write: input.allow_design_write,
        allow_research_task_notes: input.allow_research_task_notes,
        allow_staging_proposals: input.allow_staging_proposals,
        allow_local_media: input.allow_local_media,
        is_active: true,
        created_at: Utc::now().to_rfc3339(),
        last_used_at: None,
    };
    let public_dto = McpClientProfilePublicDto::from(&profile);
    let snippet = build_client_config_snippet(cfg.port, &plaintext);
    cfg.profiles.push(profile);

    Ok(McpProfileTokenCreatedDto {
        profile: public_dto,
        plaintext_token: plaintext,
        mcp_servers_snippet: snippet,
    })
}

pub fn update_profile(
    cfg: &mut McpConfigFile,
    input: UpdateMcpProfileInput,
) -> Result<McpClientProfilePublicDto, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("Bitte einen Profilnamen angeben.".to_string());
    }
    let profile = cfg
        .profiles
        .iter_mut()
        .find(|p| p.id == input.id)
        .ok_or_else(|| format!("MCP-Profil '{}' nicht gefunden.", input.id))?;
    validate_profile_policy(profile.profile_kind, input.max_tier, input.allow_local_media)?;

    profile.name = name;
    profile.max_tier = input.max_tier;
    profile.allow_design_write = input.allow_design_write;
    profile.allow_research_task_notes = input.allow_research_task_notes;
    profile.allow_staging_proposals = input.allow_staging_proposals;
    profile.allow_local_media = input.allow_local_media;
    profile.is_active = input.is_active;

    Ok(McpClientProfilePublicDto::from(&*profile))
}

pub fn rotate_profile_token(
    cfg: &mut McpConfigFile,
    profile_id: &str,
) -> Result<McpProfileTokenCreatedDto, String> {
    let port = cfg.port;
    let profile = cfg
        .profiles
        .iter_mut()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| format!("MCP-Profil '{}' nicht gefunden.", profile_id))?;

    let (plaintext, token_prefix, token_sha256) = generate_bearer_token();
    profile.token_prefix = token_prefix;
    profile.token_sha256 = token_sha256;
    let public_dto = McpClientProfilePublicDto::from(&*profile);
    let snippet = build_client_config_snippet(port, &plaintext);

    Ok(McpProfileTokenCreatedDto {
        profile: public_dto,
        plaintext_token: plaintext,
        mcp_servers_snippet: snippet,
    })
}

pub fn delete_profile(cfg: &mut McpConfigFile, profile_id: &str) -> Result<(), String> {
    let before = cfg.profiles.len();
    cfg.profiles.retain(|p| p.id != profile_id);
    if cfg.profiles.len() == before {
        return Err(format!("MCP-Profil '{}' nicht gefunden.", profile_id));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_is_disabled_and_loopback_port() {
        let cfg = McpConfigFile::default();
        assert!(!cfg.auto_start_on_launch);
        assert_eq!(cfg.port, DEFAULT_MCP_PORT);
        assert!(cfg.profiles.is_empty());
    }

    #[test]
    fn test_profile_policy_and_token_auth() {
        let mut cfg = McpConfigFile::default();
        // CloudSafe darf kein Tier 3 oder lokale Medien nutzen, aber Tier 2b per explizitem Opt-in
        assert!(validate_profile_policy(
            McpProfileKind::CloudSafe,
            McpAccessTier::Tier3FullLocal,
            false
        )
        .is_err());
        assert!(validate_profile_policy(
            McpProfileKind::CloudSafe,
            McpAccessTier::Tier2bHistoricalPublic,
            false
        )
        .is_ok());
        assert!(validate_profile_policy(
            McpProfileKind::CloudSafe,
            McpAccessTier::Tier0ZeroPii,
            true
        )
        .is_err());

        let created = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "Antigravity".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier0ZeroPii,
                allow_design_write: true,
                allow_research_task_notes: false,
                allow_staging_proposals: false,
                allow_local_media: false,
            },
        )
        .unwrap();

        assert!(created.plaintext_token.starts_with(MCP_TOKEN_PREFIX));
        assert!(created.mcp_servers_snippet.contains(&created.plaintext_token));
        assert!(authenticate_bearer_token(&cfg, &created.plaintext_token).is_some());
        assert!(authenticate_bearer_token(&cfg, "lgmcp_wrong_token").is_none());

        // Rotation macht altes Token sofort ungültig
        let rotated = rotate_profile_token(&mut cfg, &created.profile.id).unwrap();
        assert!(authenticate_bearer_token(&cfg, &created.plaintext_token).is_none());
        assert!(authenticate_bearer_token(&cfg, &rotated.plaintext_token).is_some());

        // Deaktivierung sperrt sofort
        let mut upd = UpdateMcpProfileInput {
            id: created.profile.id.clone(),
            name: "Antigravity".to_string(),
            max_tier: McpAccessTier::Tier0ZeroPii,
            allow_design_write: false,
            allow_research_task_notes: false,
            allow_staging_proposals: false,
            allow_local_media: false,
            is_active: false,
        };
        update_profile(&mut cfg, upd.clone()).unwrap();
        assert!(authenticate_bearer_token(&cfg, &rotated.plaintext_token).is_none());

        upd.is_active = true;
        update_profile(&mut cfg, upd).unwrap();
        assert!(authenticate_bearer_token(&cfg, &rotated.plaintext_token).is_some());
    }

    #[test]
    fn test_constant_time_eq_and_config_roundtrip() {
        assert!(constant_time_eq(b"abc123", b"abc123"));
        assert!(!constant_time_eq(b"abc123", b"abc124"));
        assert!(!constant_time_eq(b"abc", b"abcd"));

        let dir = std::env::temp_dir().join(format!("lg_mcp_cfg_{}", uuid::Uuid::new_v4().simple()));
        let mut cfg = McpConfigFile::default();
        create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "Test".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier0ZeroPii,
                allow_design_write: false,
                allow_research_task_notes: false,
                allow_staging_proposals: false,
                allow_local_media: false,
            },
        )
        .unwrap();
        save_mcp_config(&dir, &cfg).unwrap();
        let reloaded = load_mcp_config(&dir);
        assert_eq!(reloaded.port, DEFAULT_MCP_PORT);
        assert!(!reloaded.auto_start_on_launch);
        assert_eq!(reloaded.profiles.len(), 1);
        assert_eq!(reloaded.profiles[0].token_sha256, cfg.profiles[0].token_sha256);
        let _ = fs::remove_dir_all(&dir);
    }
}
