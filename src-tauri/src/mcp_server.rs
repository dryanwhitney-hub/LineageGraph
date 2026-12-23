//! Eingebetteter lokaler MCP-Streamable-HTTP-Server (`127.0.0.1`).
//!
//! Sicherheitsgarantien:
//! - Standardmäßig vollständig deaktiviert (kein gebundener TCP-Socket).
//! - Exklusives Loopback-Binding (`Ipv4Addr::LOCALHOST`).
//! - Start nur mit mindestens einem aktiven `McpClientProfile`.
//! - DNS-Rebinding- & CSRF-Schutz (strikte `Host`- & `Origin`-Validierung).
//! - Constant-Time Bearer-Token-Prüfung gegen `token_sha256`.
//! - Lückenloses `mcp_audit_log` für jeden Zugriff und jede Ablehnung.
//! - Stufe 2: UC-1 Design-Studio-Tools ausschließlich in `Tier 0` (Zero-PII).

use axum::extract::{DefaultBodyLimit, State as AxumState};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use crate::design_ai_bridge::{
    self, AiCanvasSpec, AiImportRequest, AiPlacementRules, AiPrivacyMode, BuildAiEnvelopeRequest,
    LgAiEnvelopeV1, MeasuredEdgeInput, MeasuredGroupInput, MeasuredNodeInput, MeasuredSubtreeInput,
};
use crate::design_repo::{self, DesignTreeBundleDto, TargetZoneShapeDto};
use crate::mcp_analytics;
use crate::mcp_chronicle;
use crate::mcp_docs;
use crate::mcp_config::{self, McpClientProfilePublicDto, McpConfigFile, McpProfileKind};
use crate::mcp_data_layer::{self, McpAccessTier, NewMcpAuditEntry};
use crate::mcp_staging;
use chrono::Datelike;

pub const MCP_PROTOCOL_VERSION: &str = "2025-03-26";
const MAX_MCP_REQUEST_BODY_BYTES: usize = 2 * 1024 * 1024; // 2 MiB harte Obergrenze

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    #[serde(default)]
    jsonrpc: Option<String>,
    #[serde(default)]
    id: Option<Value>,
    #[serde(default)]
    method: String,
    #[serde(default)]
    params: Option<Value>,
}

pub type DesignUpdatedCallback = Arc<dyn Fn(&str) + Send + Sync>;
pub type StagingUpdatedCallback = Arc<dyn Fn(usize) + Send + Sync>;

/// Live-Canvas-Schnappschuss vom Frontend (mit deterministischem Rust-Fallback bei geschlossenem Design Studio).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignLiveMetricsSnapshot {
    pub document_id: String,
    pub canvas: AiCanvasSpec,
    #[serde(default)]
    pub rules: Option<AiPlacementRules>,
    #[serde(default)]
    pub subtrees: Vec<MeasuredSubtreeInput>,
    #[serde(default)]
    pub groups: Vec<MeasuredGroupInput>,
    #[serde(default)]
    pub nodes: Vec<MeasuredNodeInput>,
    #[serde(default)]
    pub edges: Vec<MeasuredEdgeInput>,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerStatusDto {
    pub running: bool,
    pub port: u16,
    pub bound_port: Option<u16>,
    pub endpoint_url: Option<String>,
    pub auto_start_on_launch: bool,
    pub started_at: Option<String>,
    pub active_profile_count: usize,
    pub profiles: Vec<McpClientProfilePublicDto>,
}

/// Laufzeitzustand des eingebetteten MCP-Servers im `AppState`.
pub struct McpServerRuntime {
    pub config: Arc<Mutex<McpConfigFile>>,
    pub live_metrics: Arc<Mutex<HashMap<String, DesignLiveMetricsSnapshot>>>,
    on_staging_updated: Arc<Mutex<Option<StagingUpdatedCallback>>>,
    running: bool,
    bound_port: Option<u16>,
    started_at: Option<String>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    server_thread: Option<std::thread::JoinHandle<()>>,
}

impl McpServerRuntime {
    pub fn new(initial_config: McpConfigFile) -> Self {
        Self {
            config: Arc::new(Mutex::new(initial_config)),
            live_metrics: Arc::new(Mutex::new(HashMap::new())),
            on_staging_updated: Arc::new(Mutex::new(None)),
            running: false,
            bound_port: None,
            started_at: None,
            shutdown_tx: None,
            server_thread: None,
        }
    }

    pub fn set_staging_updated_callback(&self, cb: Option<StagingUpdatedCallback>) {
        if let Ok(mut slot) = self.on_staging_updated.lock() {
            *slot = cb;
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn status_dto(&self) -> McpServerStatusDto {
        let cfg = self.config.lock().map(|c| c.clone()).unwrap_or_default();
        let active_profile_count = cfg.profiles.iter().filter(|p| p.is_active).count();
        let profiles = cfg
            .profiles
            .iter()
            .map(McpClientProfilePublicDto::from)
            .collect();
        let endpoint_url = self
            .bound_port
            .map(|p| format!("http://127.0.0.1:{}/mcp", p));
        McpServerStatusDto {
            running: self.running,
            port: cfg.port,
            bound_port: self.bound_port,
            endpoint_url,
            auto_start_on_launch: cfg.auto_start_on_launch,
            started_at: self.started_at.clone(),
            active_profile_count,
            profiles,
        }
    }

    pub fn start(
        &mut self,
        db: Arc<Mutex<Connection>>,
        default_app_dir: PathBuf,
        on_design_updated: Option<DesignUpdatedCallback>,
    ) -> Result<McpServerStatusDto, String> {
        if self.running {
            return Ok(self.status_dto());
        }

        let (port, active_count) = {
            let cfg = self.config.lock().map_err(|e| e.to_string())?;
            let active = cfg.profiles.iter().filter(|p| p.is_active).count();
            (mcp_config::validate_mcp_port(cfg.port)?, active)
        };
        if active_count == 0 {
            return Err(
                "Mindestens ein aktives Client-Profil ist erforderlich, um den MCP-Server zu starten."
                    .to_string(),
            );
        }

        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<u16, String>>();
        let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();

        let config_arc = Arc::clone(&self.config);
        let metrics_arc = Arc::clone(&self.live_metrics);
        let staging_cb_arc = Arc::clone(&self.on_staging_updated);

        let thread_handle = std::thread::Builder::new()
            .name("lineagegraph-mcp-http".to_string())
            .spawn(move || {
                let rt = match tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => {
                        let _ = ready_tx.send(Err(format!("Tokio-Runtime Fehler: {}", e)));
                        return;
                    }
                };

                rt.block_on(async move {
                    let listener = match TcpListener::bind(addr).await {
                        Ok(l) => l,
                        Err(e) => {
                            let _ = ready_tx.send(Err(format!(
                                "Port 127.0.0.1:{} konnte nicht gebunden werden: {}",
                                port, e
                            )));
                            return;
                        }
                    };
                    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(port);
                    let app_state = Arc::new(McpHttpState {
                        db,
                        config: config_arc,
                        live_metrics: metrics_arc,
                        default_app_dir,
                        expected_port: actual_port,
                        on_design_updated,
                        on_staging_updated: staging_cb_arc,
                    });
                    let router = build_router(app_state);
                    let _ = ready_tx.send(Ok(actual_port));

                    let _ = axum::serve(listener, router)
                        .with_graceful_shutdown(async move {
                            let _ = shutdown_rx.await;
                        })
                        .await;
                });
            })
            .map_err(|e| format!("MCP-Server-Thread konnte nicht gestartet werden: {}", e))?;

        match ready_rx.recv_timeout(std::time::Duration::from_secs(5)) {
            Ok(Ok(actual_port)) => {
                self.running = true;
                self.bound_port = Some(actual_port);
                self.started_at = Some(Utc::now().to_rfc3339());
                self.shutdown_tx = Some(shutdown_tx);
                self.server_thread = Some(thread_handle);
                Ok(self.status_dto())
            }
            Ok(Err(err)) => {
                let _ = thread_handle.join();
                Err(err)
            }
            Err(_) => {
                let _ = shutdown_tx.send(());
                Err("Zeitüberschreitung beim Starten des MCP-Servers.".to_string())
            }
        }
    }

    /// Stoppt den MCP-Server sofort und wartet, bis der TCP-Socket vollständig geschlossen ist.
    pub fn stop(&mut self) -> McpServerStatusDto {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.server_thread.take() {
            let _ = handle.join();
        }
        self.running = false;
        self.bound_port = None;
        self.started_at = None;
        self.status_dto()
    }
}

impl Drop for McpServerRuntime {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

struct McpHttpState {
    db: Arc<Mutex<Connection>>,
    config: Arc<Mutex<McpConfigFile>>,
    live_metrics: Arc<Mutex<HashMap<String, DesignLiveMetricsSnapshot>>>,
    default_app_dir: PathBuf,
    expected_port: u16,
    on_design_updated: Option<DesignUpdatedCallback>,
    on_staging_updated: Arc<Mutex<Option<StagingUpdatedCallback>>>,
}

fn build_router(state: Arc<McpHttpState>) -> Router {
    Router::new()
        .route("/mcp", post(handle_mcp_post).delete(handle_mcp_delete).get(handle_mcp_get))
        .layer(DefaultBodyLimit::max(MAX_MCP_REQUEST_BODY_BYTES))
        .with_state(state)
}

// ============================================================================
// HTTP Security Guards (DNS-Rebinding, CSRF, Constant-Time Bearer Auth)
// ============================================================================

fn validate_host_header(headers: &HeaderMap, expected_port: u16) -> Result<(), String> {
    let Some(raw_host) = headers.get("host").and_then(|v| v.to_str().ok()) else {
        return Err("Host-Header fehlt.".to_string());
    };
    let host = raw_host.trim().to_ascii_lowercase();
    let allowed_ip = format!("127.0.0.1:{}", expected_port);
    let allowed_name = format!("localhost:{}", expected_port);
    if host == allowed_ip || host == allowed_name {
        Ok(())
    } else {
        Err(format!("Unzulässiger Host-Header '{}'.", raw_host))
    }
}

fn validate_origin_header(headers: &HeaderMap) -> Result<(), String> {
    let Some(raw_origin) = headers.get("origin").and_then(|v| v.to_str().ok()) else {
        // Desktop-/CLI-MCP-Clients senden keinen Origin-Header.
        return Ok(());
    };
    let trimmed = raw_origin.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let parsed = url::Url::parse(trimmed)
        .map_err(|_| format!("Ungültiger Origin-Header '{}'.", raw_origin))?;
    let host = parsed.host_str().unwrap_or("").to_ascii_lowercase();
    if host == "127.0.0.1" || host == "localhost" {
        Ok(())
    } else {
        Err(format!("Fremder Origin-Header '{}' blockiert.", raw_origin))
    }
}

fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    let raw = headers.get("authorization")?.to_str().ok()?.trim();
    let (scheme, token) = raw.split_once(' ')?;
    if scheme.eq_ignore_ascii_case("bearer") && !token.trim().is_empty() {
        Some(token.trim())
    } else {
        None
    }
}

fn json_rpc_error(status: StatusCode, id: Value, code: i64, message: &str) -> Response {
    let body = json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    });
    (status, Json(body)).into_response()
}

fn audit_log_safe(state: &McpHttpState, entry: &NewMcpAuditEntry<'_>) {
    if let Ok(conn) = state.db.lock() {
        let _ = mcp_data_layer::record_mcp_audit_entry(&conn, entry);
    }
}

async fn handle_mcp_get() -> Response {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        Json(json!({ "error": "SSE GET stream is not enabled; use POST /mcp." })),
    )
        .into_response()
}

async fn handle_mcp_delete(
    AxumState(state): AxumState<Arc<McpHttpState>>,
    headers: HeaderMap,
) -> Response {
    if let Err(msg) = validate_host_header(&headers, state.expected_port) {
        return json_rpc_error(StatusCode::FORBIDDEN, Value::Null, -32003, &msg);
    }
    if let Err(msg) = validate_origin_header(&headers) {
        return json_rpc_error(StatusCode::FORBIDDEN, Value::Null, -32003, &msg);
    }
    StatusCode::NO_CONTENT.into_response()
}

async fn handle_mcp_post(
    AxumState(state): AxumState<Arc<McpHttpState>>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    // 1. DNS-Rebinding- & CSRF-Schutz
    if let Err(msg) = validate_host_header(&headers, state.expected_port) {
        audit_log_safe(
            &state,
            &NewMcpAuditEntry {
                client_profile_id: "unknown",
                client_profile_name: "unknown",
                tool_name: "http_guard_host",
                tier_used: McpAccessTier::Tier0ZeroPii,
                records_returned: 0,
                redacted_living_count: 0,
                redacted_resn_count: 0,
                status: "denied_auth",
                detail: Some(&msg),
            },
        );
        return json_rpc_error(StatusCode::FORBIDDEN, Value::Null, -32003, &msg);
    }
    if let Err(msg) = validate_origin_header(&headers) {
        audit_log_safe(
            &state,
            &NewMcpAuditEntry {
                client_profile_id: "unknown",
                client_profile_name: "unknown",
                tool_name: "http_guard_origin",
                tier_used: McpAccessTier::Tier0ZeroPii,
                records_returned: 0,
                redacted_living_count: 0,
                redacted_resn_count: 0,
                status: "denied_auth",
                detail: Some(&msg),
            },
        );
        return json_rpc_error(StatusCode::FORBIDDEN, Value::Null, -32003, &msg);
    }

    // 2. Constant-Time Bearer-Token-Authentifizierung
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => {
            audit_log_safe(
                &state,
                &NewMcpAuditEntry {
                    client_profile_id: "unknown",
                    client_profile_name: "unknown",
                    tool_name: "http_auth",
                    tier_used: McpAccessTier::Tier0ZeroPii,
                    records_returned: 0,
                    redacted_living_count: 0,
                    redacted_resn_count: 0,
                    status: "denied_auth",
                    detail: Some("Fehlender Bearer-Authorization-Header."),
                },
            );
            return json_rpc_error(
                StatusCode::UNAUTHORIZED,
                Value::Null,
                -32001,
                "Fehlender oder ungültiger Bearer-Token.",
            );
        }
    };

    let profile = {
        let cfg = match state.config.lock() {
            Ok(c) => c,
            Err(_) => {
                return json_rpc_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Value::Null,
                    -32603,
                    "Konfiguration nicht verfügbar.",
                );
            }
        };
        mcp_config::authenticate_bearer_token(&cfg, token)
    };

    let Some(profile) = profile else {
        audit_log_safe(
            &state,
            &NewMcpAuditEntry {
                client_profile_id: "unknown",
                client_profile_name: "unknown",
                tool_name: "http_auth",
                tier_used: McpAccessTier::Tier0ZeroPii,
                records_returned: 0,
                redacted_living_count: 0,
                redacted_resn_count: 0,
                status: "denied_auth",
                detail: Some("Ungültiger oder deaktivierter Bearer-Token."),
            },
        );
        return json_rpc_error(
            StatusCode::UNAUTHORIZED,
            Value::Null,
            -32001,
            "Ungültiger oder deaktivierter Bearer-Token.",
        );
    };

    // last_used_at aktualisieren (best effort)
    if let Ok(mut cfg) = state.config.lock() {
        if let Some(p) = cfg.profiles.iter_mut().find(|p| p.id == profile.id) {
            p.last_used_at = Some(Utc::now().to_rfc3339());
        }
        let _ = mcp_config::save_mcp_config(&state.default_app_dir, &cfg);
    }

    // 3. Eingabegröße prüfen & JSON-RPC 2.0 Anfrage typisiert parsen
    if body.is_empty() || body.len() > MAX_MCP_REQUEST_BODY_BYTES {
        return json_rpc_error(
            StatusCode::PAYLOAD_TOO_LARGE,
            Value::Null,
            -32600,
            "Anfrage-Body ist leer oder überschreitet das Größenlimit.",
        );
    }

    let req: JsonRpcRequest = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => {
            return json_rpc_error(
                StatusCode::BAD_REQUEST,
                Value::Null,
                -32700,
                &format!("Ungültiges JSON: {}", e),
            );
        }
    };

    if let Some(ref version) = req.jsonrpc {
        if version != "2.0" {
            return json_rpc_error(
                StatusCode::BAD_REQUEST,
                req.id.unwrap_or(Value::Null),
                -32600,
                "Nicht unterstützte JSON-RPC-Version (erwartet '2.0').",
            );
        }
    }

    let method = req.method.as_str();
    let id = req.id.unwrap_or(Value::Null);
    let params = req.params.unwrap_or_else(|| json!({}));

    match method {
        "initialize" => {
            let result = json!({
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {
                    "tools": {},
                    "resources": {}
                },
                "serverInfo": {
                    "name": "LineageGraph",
                    "version": env!("CARGO_PKG_VERSION")
                }
            });
            (
                StatusCode::OK,
                Json(json!({ "jsonrpc": "2.0", "id": id, "result": result })),
            )
                .into_response()
        }
        "notifications/initialized" => StatusCode::ACCEPTED.into_response(),
        "ping" => (
            StatusCode::OK,
            Json(json!({ "jsonrpc": "2.0", "id": id, "result": {} })),
        )
            .into_response(),
        "tools/list" => {
            let tools = list_stage2_tools();
            (
                StatusCode::OK,
                Json(json!({ "jsonrpc": "2.0", "id": id, "result": { "tools": tools } })),
            )
                .into_response()
        }
        "tools/call" => {
            let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            handle_tool_call(&state, &profile, id, tool_name, args)
        }
        "resources/list" => {
            let resources = mcp_docs::list_resources();
            let count = resources.as_array().map(|a| a.len()).unwrap_or(0);
            audit_log_safe(
                &state,
                &NewMcpAuditEntry {
                    client_profile_id: &profile.id,
                    client_profile_name: &profile.name,
                    tool_name: "resources/list",
                    tier_used: McpAccessTier::Tier0ZeroPii,
                    records_returned: count,
                    redacted_living_count: 0,
                    redacted_resn_count: 0,
                    status: "ok",
                    detail: None,
                },
            );
            (
                StatusCode::OK,
                Json(json!({ "jsonrpc": "2.0", "id": id, "result": { "resources": resources } })),
            )
                .into_response()
        }
        "resources/read" => {
            let uri = params.get("uri").and_then(|u| u.as_str()).unwrap_or("");
            match mcp_docs::read_resource(uri) {
                Ok((mime, text)) => {
                    audit_log_safe(
                        &state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name: "resources/read",
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 1,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(uri),
                        },
                    );
                    (
                        StatusCode::OK,
                        Json(json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "contents": [{
                                    "uri": uri,
                                    "mimeType": mime,
                                    "text": text
                                }]
                            }
                        })),
                    )
                        .into_response()
                }
                Err(err) => {
                    audit_log_safe(
                        &state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name: "resources/read",
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        other => json_rpc_error(
            StatusCode::NOT_FOUND,
            id,
            -32601,
            &format!("Unbekannte MCP-Methode '{}'.", other),
        ),
    }
}

fn list_stage2_tools() -> Value {
    json!([
        {
            "name": "design_list_documents",
            "description": "Lists available Design Studio documents using Zero-PII tokens (Tier 0).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "document_kind": { "type": "string", "description": "Optional filter: 'master' or 'subtree'." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "design_get_layout_envelope",
            "description": "Returns the strict Zero-PII layout envelope (.lgai.json v1) including localBox, pivot, and treatSubtreesAsRigidBlocks (Tier 0).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "document_id": { "type": "string", "description": "Document ID or document token from design_list_documents." },
                    "dimension_rounding_px": { "type": "integer", "minimum": 1, "maximum": 32, "default": 4 },
                    "treat_subtrees_as_rigid_blocks": { "type": "boolean", "default": false }
                },
                "required": ["document_id"],
                "additionalProperties": false
            }
        },
        {
            "name": "design_get_wireframe_svg",
            "description": "Returns a compact Zero-PII wireframe SVG showing target zones, subtrees, groups, edges, and tokenized node rectangles (Tier 0).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "document_id": { "type": "string", "description": "Document ID or document token." },
                    "treat_subtrees_as_rigid_blocks": { "type": "boolean", "default": false }
                },
                "required": ["document_id"],
                "additionalProperties": false
            }
        },
        {
            "name": "design_preview_layout_solution",
            "description": "Dry-run validates a candidate .lgai.json layout solution without modifying the database (Tier 0).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "document_id": { "type": "string", "description": "Document ID or document token." },
                    "envelope_json": { "type": "string", "description": "JSON string matching lineagegraph-ai-layout-v1." }
                },
                "required": ["document_id", "envelope_json"],
                "additionalProperties": false
            }
        },
        {
            "name": "design_apply_layout_solution",
            "description": "Applies a validated .lgai.json layout solution to the active Design Studio document and notifies the UI (requires allow_design_write).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "document_id": { "type": "string", "description": "Document ID or document token." },
                    "envelope_json": { "type": "string", "description": "JSON string matching lineagegraph-ai-layout-v1." }
                },
                "required": ["document_id", "envelope_json"],
                "additionalProperties": false
            }
        },
        {
            "name": "tree_get_anonymized_overview",
            "description": "Returns aggregated tree statistics, generation depth, privacy breakdown, and anonymized gap counts without any names or dates (Tier 1).",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "research_list_gaps",
            "description": "Lists open research tasks mapped to p-/t-tokens with gap type, coarse decade, coarse region, and priority score (Tier 2, no clear names).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "status": { "type": "string", "default": "open" },
                    "gap_type": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 500, "default": 100 }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "research_list_islands",
            "description": "Lists isolated tree components without clear names using b-/p-tokens, decades, coarse regions, and connection confidence scores (Tier 2).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "active_proband_id": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 200, "default": 50 }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "research_add_task_advice",
            "description": "Appends a clearly marked AI research advice note ([KI-Entwurf / <profile>]) to an existing research_task without overwriting human notes (Tier 2 + allow_research_task_notes).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task_token": { "type": "string", "description": "Task token (t1..) or task ID." },
                    "advice_text": { "type": "string", "description": "Research advice text to append." }
                },
                "required": ["task_token", "advice_text"],
                "additionalProperties": false
            }
        },
        {
            "name": "quality_scan_plausibility",
            "description": "Runs biological-chronological plausibility checks returning anomaly codes on p-/f-tokens only without clear names or exact dates (Tier 2).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "severity": { "type": "string", "description": "Optional filter: error | warning | info." },
                    "code": { "type": "string", "description": "Optional anomaly code filter." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 1000, "default": 200 }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "graph_find_kinship_path",
            "description": "Finds the shortest kinship path between two person tokens including edge roles and generation offset (Tier 2, no clear names).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "from_person_token": { "type": "string" },
                    "to_person_token": { "type": "string" },
                    "max_hops": { "type": "integer", "minimum": 1, "maximum": 50, "default": 20 }
                },
                "required": ["from_person_token", "to_person_token"],
                "additionalProperties": false
            }
        },
        {
            "name": "staging_propose_extracted_records",
            "description": "Queues extracted person records (e.g. church book transcriptions) into ai_staging_proposals with provenance_flag='ai_draft' for human review (requires allow_staging_proposals).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "rationale": { "type": "string" },
                    "records_json": { "type": "string", "description": "JSON array of extracted person deltas." }
                },
                "required": ["records_json"],
                "additionalProperties": false
            }
        },
        {
            "name": "staging_propose_anomaly_fix",
            "description": "Queues a field correction proposal for a person or family token as ai_draft (requires allow_staging_proposals). Core tables are never modified directly.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_token": { "type": "string" },
                    "field_name": { "type": "string" },
                    "proposed_value": { "type": "string" },
                    "rationale": { "type": "string" }
                },
                "required": ["target_token", "field_name", "proposed_value"],
                "additionalProperties": false
            }
        },
        {
            "name": "staging_propose_duplicate_pair",
            "description": "Queues a duplicate candidate pair between two person tokens for manual merge review (requires allow_staging_proposals).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "person_a_token": { "type": "string" },
                    "person_b_token": { "type": "string" },
                    "confidence_score": { "type": "integer", "minimum": 0, "maximum": 100 },
                    "rationale": { "type": "string" }
                },
                "required": ["person_a_token", "person_b_token"],
                "additionalProperties": false
            }
        },
        {
            "name": "staging_list_proposals",
            "description": "Lists status of staging proposals submitted by this client profile (requires allow_staging_proposals).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "status": { "type": "string", "description": "Optional: pending | accepted | rejected." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 200, "default": 50 }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "chronicle_list_branches",
            "description": "Lists configured lineage branches with privacy breakdown counts (requires Tier 2b or Tier 3).",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "chronicle_get_branch_dossier",
            "description": "Returns a branch dossier for biography/chronicle writing. In Tier 2b only HistoricallyPublic persons are included (no NOTEs, living relatives masked). In Tier 3 full local data is returned (requires Tier 2b or Tier 3).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "branch_ref": { "type": "string", "description": "Branch token (b1..) or branch ID." },
                    "max_generations": { "type": "integer", "minimum": 1, "maximum": 30, "default": 15 }
                },
                "required": ["branch_ref"],
                "additionalProperties": false
            }
        },
        {
            "name": "chronicle_propose_chapter_draft",
            "description": "Queues a Markdown or LaTeX (% lg-anchor:) chapter draft as ai_draft in ai_staging_proposals without overwriting .tex files (requires Tier 2b/3 + allow_staging_proposals).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "branch_ref": { "type": "string" },
                    "title": { "type": "string" },
                    "format": { "type": "string", "enum": ["markdown", "latex"], "default": "markdown" },
                    "content": { "type": "string" },
                    "rationale": { "type": "string" }
                },
                "required": ["title", "content"],
                "additionalProperties": false
            }
        },
        {
            "name": "quality_find_name_duplicates",
            "description": "Scans for probable name duplicates within persons visible to the active tier (HistoricallyPublic only in Tier 2b; non-RESN in Tier 3).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "min_score": { "type": "integer", "minimum": 40, "maximum": 100, "default": 70 },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 200, "default": 50 }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "media_list_local_assets",
            "description": "Lists local media_assets metadata. STRICTLY restricted to LocalOnlyOllama + Tier 3 + allow_local_media (always 403 for CloudSafe).",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "media_get_local_asset_base64",
            "description": "Returns base64-encoded image bytes of a local media asset. STRICTLY restricted to LocalOnlyOllama + Tier 3 + allow_local_media (always 403 for CloudSafe).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "asset_id": { "type": "string" }
                },
                "required": ["asset_id"],
                "additionalProperties": false
            }
        },
        {
            "name": "app_get_capabilities",
            "description": "Returns LineageGraph version, MCP protocol version, active client profile permissions/flags, available doc languages, UI-vs-MCP capability matrix, external knowledge policy, and Zero-PII workspace status (Tier 0).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "lang": { "type": "string", "enum": ["de", "en"], "default": "de" }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "docs_get_toc",
            "description": "Returns the hierarchical Table of Contents of the embedded LineageGraph User Guide with exact section_id slugs (Tier 0, Zero-PII).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "lang": { "type": "string", "enum": ["de", "en"], "default": "de" },
                    "max_depth": { "type": "integer", "minimum": 1, "maximum": 3, "default": 3 },
                    "chapter_filter": { "type": "string", "description": "Optional substring filter on chapter, title, or section_id." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "docs_search",
            "description": "Weighted search across the LineageGraph User Guide and optionally use-case routing playbooks, returning compact snippets and section_id slugs (Tier 0, Zero-PII).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Search query (German or English)." },
                    "lang": { "type": "string", "enum": ["de", "en"], "default": "de" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 15, "default": 5 },
                    "include_playbooks": { "type": "boolean", "default": true }
                },
                "required": ["query"],
                "additionalProperties": false
            }
        },
        {
            "name": "docs_get_section",
            "description": "Returns the Markdown content of a specific User Guide section (or glossary anchor) up to 24 KiB, with breadcrumbs and child section IDs (Tier 0, Zero-PII).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "section_id": { "type": "string", "description": "Exact section_id slug or glossary anchor from docs_get_toc / docs_search." },
                    "lang": { "type": "string", "enum": ["de", "en"], "default": "de" },
                    "include_children": { "type": "boolean", "default": false }
                },
                "required": ["section_id"],
                "additionalProperties": false
            }
        },
        {
            "name": "docs_get_guidance",
            "description": "Returns structured LineageGraph guidance: lean use-case routing playbooks, app-specific troubleshooting/boundaries, or UI map/capability matrix/glossary (Tier 0, Zero-PII).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "topic": { "type": "string", "enum": ["use_cases", "troubleshooting", "ui_glossary"] },
                    "id": { "type": "string", "description": "Optional specific playbook, cluster, or UI area ID." },
                    "query": { "type": "string", "description": "Optional filter query." },
                    "lang": { "type": "string", "enum": ["de", "en"], "default": "de" }
                },
                "required": ["topic"],
                "additionalProperties": false
            }
        }
    ])
}

fn tool_ok(id: Value, payload: Value) -> Response {
    let text = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string());
    (
        StatusCode::OK,
        Json(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "content": [{ "type": "text", "text": text }],
                "isError": false
            }
        })),
    )
        .into_response()
}

fn handle_tool_call(
    state: &McpHttpState,
    profile: &mcp_config::McpClientProfile,
    id: Value,
    tool_name: &str,
    args: Value,
) -> Response {
    match tool_name {
        "design_list_documents" => {
            let kind = args
                .get("document_kind")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let result = (|| -> Result<Value, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let docs = design_repo::list_design_documents(&conn, None, kind)?;
                let mut items = Vec::with_capacity(docs.len());
                for d in docs {
                    let doc_token = design_ai_bridge::get_or_create_token(&conn, &d.id, "doc", &d.id)?;
                    items.push(json!({
                        "document_token": doc_token,
                        "document_id": d.id,
                        "document_kind": d.document_kind,
                        "growth_direction": d.growth_direction,
                        "lineage_policy": d.lineage_policy,
                        "card_density_profile": d.card_density_profile,
                        "updated_at": d.updated_at
                    }));
                }
                Ok(json!({
                    "tier": McpAccessTier::Tier0ZeroPii.as_str(),
                    "count": items.len(),
                    "documents": items
                }))
            })();

            match result {
                Ok(val) => {
                    let count = val.get("count").and_then(|c| c.as_u64()).unwrap_or(0) as usize;
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: count,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, val)
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "design_get_layout_envelope" => {
            let doc_ref = match args.get("document_id").and_then(|v| v.as_str()) {
                Some(s) if !s.trim().is_empty() => s.trim(),
                _ => {
                    let msg = "Parameter 'document_id' fehlt.";
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(msg),
                        },
                    );
                    return json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, msg);
                }
            };
            let rounding = args
                .get("dimension_rounding_px")
                .and_then(|v| v.as_u64())
                .unwrap_or(4)
                .clamp(1, 32) as u32;
            let rigid = args
                .get("treat_subtrees_as_rigid_blocks")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            let res = (|| -> Result<LgAiEnvelopeV1, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let real_doc_id = resolve_document_id(&conn, doc_ref)?;
                let mut req = build_envelope_request_with_fallback(
                    &conn,
                    &state.live_metrics,
                    &real_doc_id,
                    rounding,
                    rigid,
                )?;
                // Hartes Zero-PII-Enforcement in Tier 0
                req.privacy_mode = AiPrivacyMode::ZeroPii;
                design_ai_bridge::build_design_ai_envelope(&conn, &req)
            })();

            match res {
                Ok(env) => {
                    let count = env.nodes.len();
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: count,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&env).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "design_get_wireframe_svg" => {
            let doc_ref = match args.get("document_id").and_then(|v| v.as_str()) {
                Some(s) if !s.trim().is_empty() => s.trim(),
                _ => {
                    return json_rpc_error(
                        StatusCode::BAD_REQUEST,
                        id,
                        -32602,
                        "Parameter 'document_id' fehlt.",
                    );
                }
            };
            let rigid = args
                .get("treat_subtrees_as_rigid_blocks")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            let res = (|| -> Result<(String, usize), String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let real_doc_id = resolve_document_id(&conn, doc_ref)?;
                let req = build_envelope_request_with_fallback(
                    &conn,
                    &state.live_metrics,
                    &real_doc_id,
                    4,
                    rigid,
                )?;
                let env = design_ai_bridge::build_design_ai_envelope(&conn, &req)?;
                let svg = render_zero_pii_wireframe_svg(&env);
                Ok((svg, env.nodes.len()))
            })();

            match res {
                Ok((svg, count)) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: count,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(
                        id,
                        json!({
                            "tier": McpAccessTier::Tier0ZeroPii.as_str(),
                            "node_count": count,
                            "svg": svg
                        }),
                    )
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "design_preview_layout_solution" => {
            let doc_ref = args.get("document_id").and_then(|v| v.as_str()).unwrap_or("").trim();
            let envelope_json = args.get("envelope_json").and_then(|v| v.as_str()).unwrap_or("");
            if doc_ref.is_empty() || envelope_json.trim().is_empty() {
                let msg = "Parameter 'document_id' und 'envelope_json' sind erforderlich.";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: McpAccessTier::Tier0ZeroPii,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "validation_error",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, msg);
            }

            let res = (|| -> Result<design_ai_bridge::AiImportValidationReport, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let real_doc_id = resolve_document_id(&conn, doc_ref)?;
                let import_req = build_import_request(
                    &state.live_metrics,
                    &real_doc_id,
                    envelope_json.to_string(),
                );
                design_ai_bridge::preview_design_ai_import(&conn, &import_req)
            })();

            match res {
                Ok(report) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: report.applied_nodes,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&report).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "design_apply_layout_solution" => {
            if !profile.allow_design_write {
                let msg = "Dieses Client-Profil besitzt keine Schreibberechtigung für das Design Studio (allow_design_write = false).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: McpAccessTier::Tier0ZeroPii,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }

            let doc_ref = args.get("document_id").and_then(|v| v.as_str()).unwrap_or("").trim();
            let envelope_json = args.get("envelope_json").and_then(|v| v.as_str()).unwrap_or("");
            if doc_ref.is_empty() || envelope_json.trim().is_empty() {
                let msg = "Parameter 'document_id' und 'envelope_json' sind erforderlich.";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: McpAccessTier::Tier0ZeroPii,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "validation_error",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, msg);
            }

            let res = (|| -> Result<(String, design_ai_bridge::AiImportApplyResult), String> {
                let mut conn = state.db.lock().map_err(|e| e.to_string())?;
                let real_doc_id = resolve_document_id(&conn, doc_ref)?;
                let import_req = build_import_request(
                    &state.live_metrics,
                    &real_doc_id,
                    envelope_json.to_string(),
                );
                let applied = design_ai_bridge::apply_design_ai_import(&mut conn, &import_req)?;
                Ok((real_doc_id, applied))
            })();

            match res {
                Ok((real_doc_id, applied)) => {
                    if let Some(cb) = &state.on_design_updated {
                        cb(&real_doc_id);
                    }
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: applied.report.applied_nodes,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(&real_doc_id),
                        },
                    );
                    tool_ok(id, serde_json::to_value(&applied).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "tree_get_anonymized_overview" => {
            if profile.max_tier < McpAccessTier::Tier1AnonymizedAnalytics {
                let msg = format!(
                    "Zugriff verweigert: '{}' erfordert mindestens Tier 1 (Profil hat {}).",
                    tool_name,
                    profile.max_tier.as_str()
                );
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(&msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, &msg);
            }
            let current_year = Utc::now().year();
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_analytics::tree_get_anonymized_overview(&conn, profile.max_tier, current_year)
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier1AnonymizedAnalytics,
                            records_returned: sr.records_returned,
                            redacted_living_count: sr.redacted_living_count,
                            redacted_resn_count: sr.redacted_resn_count,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier1AnonymizedAnalytics,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "research_list_gaps" => {
            if profile.max_tier < McpAccessTier::Tier2PseudonymizedDomain {
                let msg = format!(
                    "Zugriff verweigert: '{}' erfordert mindestens Tier 2 (Profil hat {}).",
                    tool_name,
                    profile.max_tier.as_str()
                );
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(&msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, &msg);
            }
            let status_filter = args.get("status").and_then(|v| v.as_str());
            let gap_type_filter = args.get("gap_type").and_then(|v| v.as_str());
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(100) as usize;
            let current_year = Utc::now().year();
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_analytics::research_list_gaps(&conn, current_year, status_filter, gap_type_filter, limit)
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: sr.records_returned,
                            redacted_living_count: sr.redacted_living_count,
                            redacted_resn_count: sr.redacted_resn_count,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "research_list_islands" => {
            if profile.max_tier < McpAccessTier::Tier2PseudonymizedDomain {
                let msg = format!(
                    "Zugriff verweigert: '{}' erfordert mindestens Tier 2 (Profil hat {}).",
                    tool_name,
                    profile.max_tier.as_str()
                );
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(&msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, &msg);
            }
            let proband = args.get("active_proband_id").and_then(|v| v.as_str());
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
            let current_year = Utc::now().year();
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_analytics::research_list_islands(&conn, current_year, proband, limit)
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: sr.records_returned,
                            redacted_living_count: sr.redacted_living_count,
                            redacted_resn_count: sr.redacted_resn_count,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "research_add_task_advice" => {
            if profile.max_tier < McpAccessTier::Tier2PseudonymizedDomain
                || !profile.allow_research_task_notes
            {
                let msg = "Dieses Client-Profil darf keine Recherche-Hinweise ergänzen (erfordert Tier 2 + allow_research_task_notes).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let task_ref = args.get("task_token").and_then(|v| v.as_str()).unwrap_or("");
            let advice_text = args.get("advice_text").and_then(|v| v.as_str()).unwrap_or("");
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_analytics::research_add_task_advice(&conn, &profile.name, task_ref, advice_text)
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: sr.records_returned,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(&sr.data.task_token),
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "quality_scan_plausibility" => {
            if profile.max_tier < McpAccessTier::Tier2PseudonymizedDomain {
                let msg = format!(
                    "Zugriff verweigert: '{}' erfordert mindestens Tier 2 (Profil hat {}).",
                    tool_name,
                    profile.max_tier.as_str()
                );
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(&msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, &msg);
            }
            let severity = args.get("severity").and_then(|v| v.as_str());
            let code = args.get("code").and_then(|v| v.as_str());
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(200) as usize;
            let current_year = Utc::now().year();
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_analytics::quality_scan_plausibility(&conn, current_year, severity, code, limit)
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: sr.records_returned,
                            redacted_living_count: sr.redacted_living_count,
                            redacted_resn_count: sr.redacted_resn_count,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "graph_find_kinship_path" => {
            if profile.max_tier < McpAccessTier::Tier2PseudonymizedDomain {
                let msg = format!(
                    "Zugriff verweigert: '{}' erfordert mindestens Tier 2 (Profil hat {}).",
                    tool_name,
                    profile.max_tier.as_str()
                );
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(&msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, &msg);
            }
            let from_tok = args
                .get("from_person_token")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let to_tok = args
                .get("to_person_token")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let max_hops = args.get("max_hops").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_analytics::graph_find_kinship_path(&conn, from_tok, to_tok, max_hops)
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: sr.records_returned,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier2PseudonymizedDomain,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "staging_propose_extracted_records" => {
            if !profile.allow_staging_proposals {
                let msg = "Dieses Client-Profil darf keine Staging-Vorschläge einreichen (allow_staging_proposals = false).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let title = args.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let rationale = args.get("rationale").and_then(|v| v.as_str()).unwrap_or("");
            let records_json = args.get("records_json").and_then(|v| v.as_str()).unwrap_or("");
            let res = (|| -> Result<(mcp_staging::ProposalQueuedDto, usize), String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let queued = mcp_staging::propose_extracted_records(
                    &conn,
                    &profile.name,
                    profile.max_tier,
                    title,
                    rationale,
                    records_json,
                )?;
                let pending = mcp_staging::count_pending_proposals(&conn).unwrap_or(0);
                Ok((queued, pending))
            })();
            match res {
                Ok((queued, pending)) => {
                    if let Ok(slot) = state.on_staging_updated.lock() {
                        if let Some(cb) = slot.as_ref() {
                            cb(pending);
                        }
                    }
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: 1,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(&queued.id),
                        },
                    );
                    tool_ok(id, serde_json::to_value(&queued).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "staging_propose_anomaly_fix" => {
            if !profile.allow_staging_proposals {
                let msg = "Dieses Client-Profil darf keine Staging-Vorschläge einreichen (allow_staging_proposals = false).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let target_tok = args.get("target_token").and_then(|v| v.as_str()).unwrap_or("");
            let field_name = args.get("field_name").and_then(|v| v.as_str()).unwrap_or("");
            let proposed_val = args.get("proposed_value").and_then(|v| v.as_str()).unwrap_or("");
            let rationale = args.get("rationale").and_then(|v| v.as_str()).unwrap_or("");
            let res = (|| -> Result<(mcp_staging::ProposalQueuedDto, usize), String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let queued = mcp_staging::propose_anomaly_fix(
                    &conn,
                    &profile.name,
                    profile.max_tier,
                    target_tok,
                    field_name,
                    proposed_val,
                    rationale,
                )?;
                let pending = mcp_staging::count_pending_proposals(&conn).unwrap_or(0);
                Ok((queued, pending))
            })();
            match res {
                Ok((queued, pending)) => {
                    if let Ok(slot) = state.on_staging_updated.lock() {
                        if let Some(cb) = slot.as_ref() {
                            cb(pending);
                        }
                    }
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: 1,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(&queued.id),
                        },
                    );
                    tool_ok(id, serde_json::to_value(&queued).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "staging_propose_duplicate_pair" => {
            if !profile.allow_staging_proposals {
                let msg = "Dieses Client-Profil darf keine Staging-Vorschläge einreichen (allow_staging_proposals = false).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let pa = args.get("person_a_token").and_then(|v| v.as_str()).unwrap_or("");
            let pb = args.get("person_b_token").and_then(|v| v.as_str()).unwrap_or("");
            let score = args.get("confidence_score").and_then(|v| v.as_u64()).unwrap_or(50) as u32;
            let rationale = args.get("rationale").and_then(|v| v.as_str()).unwrap_or("");
            let res = (|| -> Result<(mcp_staging::ProposalQueuedDto, usize), String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let queued = mcp_staging::propose_duplicate_pair(
                    &conn,
                    &profile.name,
                    profile.max_tier,
                    pa,
                    pb,
                    score,
                    rationale,
                )?;
                let pending = mcp_staging::count_pending_proposals(&conn).unwrap_or(0);
                Ok((queued, pending))
            })();
            match res {
                Ok((queued, pending)) => {
                    if let Ok(slot) = state.on_staging_updated.lock() {
                        if let Some(cb) = slot.as_ref() {
                            cb(pending);
                        }
                    }
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: 1,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(&queued.id),
                        },
                    );
                    tool_ok(id, serde_json::to_value(&queued).unwrap_or_else(|_| json!({})))
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "staging_list_proposals" => {
            if !profile.allow_staging_proposals {
                let msg = "Dieses Client-Profil darf keine Staging-Vorschläge abrufen (allow_staging_proposals = false).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let status_filter = args.get("status").and_then(|v| v.as_str());
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
            let res = (|| -> Result<Vec<Value>, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                // Nur eigene Status-Metadaten zurückgeben (keine current_snapshot_json-Klardaten!)
                let items = mcp_staging::list_proposals(
                    &conn,
                    status_filter,
                    Some(&profile.name),
                    Some(limit),
                )?;
                Ok(items
                    .into_iter()
                    .map(|p| {
                        json!({
                            "id": p.id,
                            "proposal_kind": p.proposal_kind,
                            "provenance_flag": p.provenance_flag,
                            "status": p.status,
                            "created_at": p.created_at,
                            "reviewed_at": p.reviewed_at
                        })
                    })
                    .collect())
            })();
            match res {
                Ok(items) => {
                    let count = items.len();
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: count,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, json!({ "count": count, "proposals": items }))
                }
                Err(err) => json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err),
            }
        }
        "chronicle_list_branches" => {
            if profile.max_tier < McpAccessTier::Tier2bHistoricalPublic {
                let msg = "Zugriff verweigert: chronicle_list_branches erfordert mindestens Tier 2b (explizites Opt-in).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let current_year = Utc::now().year();
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_chronicle::chronicle_list_branches(&conn, profile.max_tier, current_year)
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: sr.records_returned,
                            redacted_living_count: sr.redacted_living_count,
                            redacted_resn_count: sr.redacted_resn_count,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err),
            }
        }
        "chronicle_get_branch_dossier" => {
            if profile.max_tier < McpAccessTier::Tier2bHistoricalPublic {
                let msg = "Zugriff verweigert: chronicle_get_branch_dossier erfordert mindestens Tier 2b (explizites Opt-in).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let branch_ref = args.get("branch_ref").and_then(|v| v.as_str()).unwrap_or("");
            let max_gen = args.get("max_generations").and_then(|v| v.as_u64()).unwrap_or(15) as usize;
            let current_year = Utc::now().year();
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_chronicle::chronicle_get_branch_dossier(
                    &conn,
                    profile.max_tier,
                    current_year,
                    branch_ref,
                    max_gen,
                )
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: sr.records_returned,
                            redacted_living_count: sr.redacted_living_count,
                            redacted_resn_count: sr.redacted_resn_count,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err),
            }
        }
        "chronicle_propose_chapter_draft" => {
            if profile.max_tier < McpAccessTier::Tier2bHistoricalPublic
                || !profile.allow_staging_proposals
            {
                let msg = "chronicle_propose_chapter_draft erfordert Tier 2b/3 und allow_staging_proposals.";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let branch_ref = args.get("branch_ref").and_then(|v| v.as_str());
            let title = args.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let format = args.get("format").and_then(|v| v.as_str()).unwrap_or("markdown");
            let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
            let rationale = args.get("rationale").and_then(|v| v.as_str()).unwrap_or("");
            let res = (|| -> Result<(mcp_staging::ProposalQueuedDto, usize), String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let queued = mcp_chronicle::chronicle_propose_chapter_draft(
                    &conn,
                    &profile.name,
                    profile.max_tier,
                    branch_ref,
                    title,
                    format,
                    content,
                    rationale,
                )?;
                let pending = mcp_staging::count_pending_proposals(&conn).unwrap_or(0);
                Ok((queued, pending))
            })();
            match res {
                Ok((queued, pending)) => {
                    if let Ok(slot) = state.on_staging_updated.lock() {
                        if let Some(cb) = slot.as_ref() {
                            cb(pending);
                        }
                    }
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: 1,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(&queued.id),
                        },
                    );
                    tool_ok(id, serde_json::to_value(&queued).unwrap_or_else(|_| json!({})))
                }
                Err(err) => json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err),
            }
        }
        "quality_find_name_duplicates" => {
            if profile.max_tier < McpAccessTier::Tier2bHistoricalPublic {
                let msg = "Zugriff verweigert: quality_find_name_duplicates erfordert mindestens Tier 2b (explizites Opt-in).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let min_score = args.get("min_score").and_then(|v| v.as_u64()).unwrap_or(70) as u32;
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
            let current_year = Utc::now().year();
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_chronicle::quality_find_name_duplicates(
                    &conn,
                    profile.max_tier,
                    current_year,
                    min_score,
                    limit,
                )
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: profile.max_tier,
                            records_returned: sr.records_returned,
                            redacted_living_count: sr.redacted_living_count,
                            redacted_resn_count: sr.redacted_resn_count,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err),
            }
        }
        "media_list_local_assets" => {
            if profile.profile_kind != McpProfileKind::LocalOnlyOllama
                || profile.max_tier < McpAccessTier::Tier3FullLocal
                || !profile.allow_local_media
            {
                let msg = "Medien-/Scan-Zugriff ist strikt nur für LocalOnlyOllama + Tier 3 + allow_local_media zulässig (§ 22 KUG / Art. 9 DSGVO).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_chronicle::media_list_local_assets(&conn)
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier3FullLocal,
                            records_returned: sr.records_returned,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: None,
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err),
            }
        }
        "media_get_local_asset_base64" => {
            if profile.profile_kind != McpProfileKind::LocalOnlyOllama
                || profile.max_tier < McpAccessTier::Tier3FullLocal
                || !profile.allow_local_media
            {
                let msg = "Medien-/Scan-Zugriff ist strikt nur für LocalOnlyOllama + Tier 3 + allow_local_media zulässig (§ 22 KUG / Art. 9 DSGVO).";
                audit_log_safe(
                    state,
                    &NewMcpAuditEntry {
                        client_profile_id: &profile.id,
                        client_profile_name: &profile.name,
                        tool_name,
                        tier_used: profile.max_tier,
                        records_returned: 0,
                        redacted_living_count: 0,
                        redacted_resn_count: 0,
                        status: "denied_tier",
                        detail: Some(msg),
                    },
                );
                return json_rpc_error(StatusCode::FORBIDDEN, id, -32003, msg);
            }
            let asset_id = args.get("asset_id").and_then(|v| v.as_str()).unwrap_or("");
            let res = (|| -> Result<_, String> {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                mcp_chronicle::media_get_local_asset_base64(&conn, asset_id)
            })();
            match res {
                Ok(sr) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier3FullLocal,
                            records_returned: sr.records_returned,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(asset_id),
                        },
                    );
                    tool_ok(id, serde_json::to_value(&sr.data).unwrap_or_else(|_| json!({})))
                }
                Err(err) => json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err),
            }
        }
        "app_get_capabilities" => {
            let lang = mcp_docs::normalize_lang(args.get("lang").and_then(|v| v.as_str()));
            let (tree_loaded, branch_count, design_doc_count) = match state.db.lock() {
                Ok(conn) => {
                    let ind_count: i64 = conn
                        .query_row("SELECT COUNT(*) FROM individuals", [], |r| r.get(0))
                        .unwrap_or(0);
                    let branches: i64 = conn
                        .query_row("SELECT COUNT(*) FROM lineage_branches", [], |r| r.get(0))
                        .unwrap_or(0);
                    let docs: i64 = conn
                        .query_row("SELECT COUNT(*) FROM design_documents", [], |r| r.get(0))
                        .unwrap_or(0);
                    (ind_count > 0, branches.max(0) as usize, docs.max(0) as usize)
                }
                Err(_) => (false, 0, 0),
            };
            let payload = json!({
                "tier": McpAccessTier::Tier0ZeroPii.as_str(),
                "app_name": "LineageGraph",
                "app_version": env!("CARGO_PKG_VERSION"),
                "mcp_protocol_version": MCP_PROTOCOL_VERSION,
                "active_profile": {
                    "name": profile.name,
                    "profile_kind": profile.profile_kind,
                    "max_tier": profile.max_tier.as_str(),
                    "allow_design_write": profile.allow_design_write,
                    "allow_research_task_notes": profile.allow_research_task_notes,
                    "allow_staging_proposals": profile.allow_staging_proposals,
                    "allow_local_media": profile.allow_local_media
                },
                "docs_languages": mcp_docs::available_languages(),
                "workspace_status_zero_pii": {
                    "tree_loaded": tree_loaded,
                    "branch_count": branch_count,
                    "design_document_count": design_doc_count
                },
                "external_knowledge_policy": mcp_docs::external_knowledge_policy(lang),
                "ui_vs_mcp_matrix": mcp_docs::ui_vs_mcp_matrix()
            });
            audit_log_safe(
                state,
                &NewMcpAuditEntry {
                    client_profile_id: &profile.id,
                    client_profile_name: &profile.name,
                    tool_name,
                    tier_used: McpAccessTier::Tier0ZeroPii,
                    records_returned: 1,
                    redacted_living_count: 0,
                    redacted_resn_count: 0,
                    status: "ok",
                    detail: None,
                },
            );
            tool_ok(id, payload)
        }
        "docs_get_toc" => {
            let lang = args.get("lang").and_then(|v| v.as_str());
            let max_depth = args
                .get("max_depth")
                .and_then(|v| v.as_u64())
                .unwrap_or(3)
                .clamp(1, 3) as u8;
            let chapter_filter = args.get("chapter_filter").and_then(|v| v.as_str());
            let payload = mcp_docs::get_toc(lang, max_depth, chapter_filter);
            let count = payload.get("count").and_then(|c| c.as_u64()).unwrap_or(0) as usize;
            audit_log_safe(
                state,
                &NewMcpAuditEntry {
                    client_profile_id: &profile.id,
                    client_profile_name: &profile.name,
                    tool_name,
                    tier_used: McpAccessTier::Tier0ZeroPii,
                    records_returned: count,
                    redacted_living_count: 0,
                    redacted_resn_count: 0,
                    status: "ok",
                    detail: chapter_filter,
                },
            );
            tool_ok(id, payload)
        }
        "docs_search" => {
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let lang = args.get("lang").and_then(|v| v.as_str());
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(5)
                .clamp(1, 15) as usize;
            let include_playbooks = args
                .get("include_playbooks")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            match mcp_docs::search_guide(query, lang, limit, include_playbooks) {
                Ok(payload) => {
                    let count = payload.get("count").and_then(|c| c.as_u64()).unwrap_or(0) as usize;
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: count,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(query),
                        },
                    );
                    tool_ok(id, payload)
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "docs_get_section" => {
            let section_id = args.get("section_id").and_then(|v| v.as_str()).unwrap_or("");
            let lang = args.get("lang").and_then(|v| v.as_str());
            let include_children = args
                .get("include_children")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            match mcp_docs::get_section(section_id, lang, include_children) {
                Ok(payload) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 1,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(section_id),
                        },
                    );
                    tool_ok(id, payload)
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        "docs_get_guidance" => {
            let topic = args.get("topic").and_then(|v| v.as_str()).unwrap_or("");
            let target_id = args.get("id").and_then(|v| v.as_str());
            let query = args.get("query").and_then(|v| v.as_str());
            let lang = args.get("lang").and_then(|v| v.as_str());
            match mcp_docs::get_guidance(topic, target_id, query, lang) {
                Ok(payload) => {
                    let count = payload.get("count").and_then(|c| c.as_u64()).unwrap_or(1) as usize;
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: count,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "ok",
                            detail: Some(topic),
                        },
                    );
                    tool_ok(id, payload)
                }
                Err(err) => {
                    audit_log_safe(
                        state,
                        &NewMcpAuditEntry {
                            client_profile_id: &profile.id,
                            client_profile_name: &profile.name,
                            tool_name,
                            tier_used: McpAccessTier::Tier0ZeroPii,
                            records_returned: 0,
                            redacted_living_count: 0,
                            redacted_resn_count: 0,
                            status: "validation_error",
                            detail: Some(&err),
                        },
                    );
                    json_rpc_error(StatusCode::BAD_REQUEST, id, -32602, &err)
                }
            }
        }
        other => {
            let msg = format!("Unbekanntes oder in dieser Stufe nicht freigegebenes Tool '{}'.", other);
            audit_log_safe(
                state,
                &NewMcpAuditEntry {
                    client_profile_id: &profile.id,
                    client_profile_name: &profile.name,
                    tool_name: other,
                    tier_used: profile.max_tier,
                    records_returned: 0,
                    redacted_living_count: 0,
                    redacted_resn_count: 0,
                    status: "denied_tier",
                    detail: Some(&msg),
                },
            );
            json_rpc_error(StatusCode::FORBIDDEN, id, -32003, &msg)
        }
    }
}

fn resolve_document_id(conn: &Connection, doc_ref: &str) -> Result<String, String> {
    let exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM design_documents WHERE id = ?1)",
            [doc_ref],
            |r| r.get(0),
        )
        .unwrap_or(false);
    if exists {
        return Ok(doc_ref.to_string());
    }
    let resolved: Option<String> = conn
        .query_row(
            "SELECT real_id FROM design_ai_token_map WHERE entity_kind = 'doc' AND token_id = ?1 LIMIT 1",
            [doc_ref],
            |r| r.get(0),
        )
        .ok();
    resolved.ok_or_else(|| format!("Design-Dokument '{}' nicht gefunden.", doc_ref))
}

fn build_import_request(
    live_metrics: &Arc<Mutex<HashMap<String, DesignLiveMetricsSnapshot>>>,
    real_doc_id: &str,
    envelope_json: String,
) -> AiImportRequest {
    let snapshot = live_metrics
        .lock()
        .ok()
        .and_then(|m| m.get(real_doc_id).cloned());
    if let Some(snap) = snapshot {
        AiImportRequest {
            document_id: real_doc_id.to_string(),
            envelope_json,
            current_nodes: snap.nodes,
            current_groups: snap.groups,
            current_edges: snap.edges,
            canvas: Some(snap.canvas),
        }
    } else {
        AiImportRequest {
            document_id: real_doc_id.to_string(),
            envelope_json,
            current_nodes: Vec::new(),
            current_groups: Vec::new(),
            current_edges: Vec::new(),
            canvas: None,
        }
    }
}

fn build_envelope_request_with_fallback(
    conn: &Connection,
    live_metrics: &Arc<Mutex<HashMap<String, DesignLiveMetricsSnapshot>>>,
    real_doc_id: &str,
    rounding_px: u32,
    treat_subtrees_as_rigid_blocks: bool,
) -> Result<BuildAiEnvelopeRequest, String> {
    if let Some(snap) = live_metrics
        .lock()
        .ok()
        .and_then(|m| m.get(real_doc_id).cloned())
    {
        let mut rules = snap.rules.unwrap_or_default();
        if treat_subtrees_as_rigid_blocks {
            rules.treat_subtrees_as_rigid_blocks = true;
        }
        return Ok(BuildAiEnvelopeRequest {
            document_id: real_doc_id.to_string(),
            privacy_mode: AiPrivacyMode::ZeroPii,
            dimension_rounding_px: rounding_px,
            canvas: snap.canvas,
            rules: Some(rules),
            subtrees: snap.subtrees,
            groups: snap.groups,
            nodes: snap.nodes,
            edges: snap.edges,
        });
    }

    let bundle = design_repo::load_design_tree_bundle(conn, real_doc_id)?;
    Ok(build_fallback_envelope_request(
        &bundle,
        rounding_px,
        treat_subtrees_as_rigid_blocks,
    ))
}

/// Deterministischer Rust-Fallback für geschlossenes Design Studio (100 % Zero-PII).
fn build_fallback_envelope_request(
    bundle: &DesignTreeBundleDto,
    rounding_px: u32,
    treat_subtrees_as_rigid_blocks: bool,
) -> BuildAiEnvelopeRequest {
    let root = &bundle.root_document;
    let default_w = 180.0;
    let default_h = 84.0;

    let mut nodes: Vec<MeasuredNodeInput> = Vec::new();
    let mut seen_person_ids: HashSet<String> = HashSet::new();

    // Alle bekannten Personen & Regel-Personen deterministisch anordnen
    let mut ordered_ids: Vec<String> = Vec::new();
    if seen_person_ids.insert(root.root_person_id.clone()) {
        ordered_ids.push(root.root_person_id.clone());
    }
    for pr in &root.person_rules {
        if !pr.is_hidden && seen_person_ids.insert(pr.person_id.clone()) {
            ordered_ids.push(pr.person_id.clone());
        }
    }
    for kid in &root.known_person_ids {
        if seen_person_ids.insert(kid.clone()) {
            ordered_ids.push(kid.clone());
        }
    }

    let pr_map: HashMap<&str, &design_repo::PersonDesignRuleDto> = root
        .person_rules
        .iter()
        .map(|r| (r.person_id.as_str(), r))
        .collect();

    let mut groups_map: HashMap<String, Vec<String>> = HashMap::new();
    for (idx, pid) in ordered_ids.iter().enumerate() {
        let rule = pr_map.get(pid.as_str()).copied();
        let group_key = rule
            .and_then(|r| r.custom_group_key.clone())
            .unwrap_or_else(|| format!("g_fallback_{}", idx / 4));
        let level = rule.map(|r| r.level_offset).unwrap_or((idx / 4) as i32);
        let is_pinned = rule.map(|r| r.layout_override.is_pinned).unwrap_or(false);
        let scale = rule.map(|r| r.layout_override.scale).unwrap_or(1.0);
        let ox = rule.map(|r| r.layout_override.offset_x).unwrap_or(0.0);
        let oy = rule.map(|r| r.layout_override.offset_y).unwrap_or(0.0);

        let col = (idx % 4) as f64;
        let row = (idx / 4) as f64;
        let x = 80.0 + col * (default_w + 36.0) + ox;
        let y = 80.0 + row * (default_h + 64.0) + oy;

        groups_map.entry(group_key.clone()).or_default().push(pid.clone());
        nodes.push(MeasuredNodeInput {
            person_id: pid.clone(),
            group_key,
            owner_document_id: root.id.clone(),
            level,
            sibling_order: idx % 4,
            width: default_w,
            height: default_h,
            is_capsule: false,
            is_pinned,
            x,
            y,
            scale,
            slot_local_x: 0.0,
            slot_local_y: 0.0,
            local_label: None,
        });
    }

    let mut groups: Vec<MeasuredGroupInput> = Vec::new();
    for gr in &root.group_rules {
        let members = groups_map.remove(&gr.group_key).unwrap_or_default();
        groups.push(MeasuredGroupInput {
            group_key: gr.group_key.clone(),
            owner_document_id: root.id.clone(),
            anchor_parent_id: gr.anchor_parent_id.clone(),
            level: gr.level_override.unwrap_or(0),
            member_ids: members,
            max_columns_per_row: gr.max_columns_per_row,
            is_pinned: gr.layout_override.is_pinned,
            current_zone_id: gr.target_zone_id.clone(),
            x: gr.auto_transform.as_ref().map(|t| t.x).unwrap_or(0.0) + gr.layout_override.offset_x,
            y: gr.auto_transform.as_ref().map(|t| t.y).unwrap_or(0.0) + gr.layout_override.offset_y,
            width: default_w,
            height: default_h,
        });
    }
    for (gkey, members) in groups_map {
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        let mut level = 0;
        for n in nodes.iter().filter(|n| n.group_key == gkey) {
            min_x = min_x.min(n.x);
            min_y = min_y.min(n.y);
            max_x = max_x.max(n.x + n.width);
            max_y = max_y.max(n.y + n.height);
            level = n.level;
        }
        if min_x == f64::MAX {
            min_x = 80.0;
            min_y = 80.0;
            max_x = 80.0 + default_w;
            max_y = 80.0 + default_h;
        }
        groups.push(MeasuredGroupInput {
            group_key: gkey,
            owner_document_id: root.id.clone(),
            anchor_parent_id: None,
            level,
            member_ids: members,
            max_columns_per_row: None,
            is_pinned: false,
            current_zone_id: None,
            x: min_x,
            y: min_y,
            width: (max_x - min_x).max(default_w),
            height: (max_y - min_y).max(default_h),
        });
    }

    let subtrees: Vec<MeasuredSubtreeInput> = root
        .subtree_mounts
        .iter()
        .map(|sm| MeasuredSubtreeInput {
            sub_document_id: sm.sub_document_id.clone(),
            anchor_person_id: sm.anchor_person_id.clone(),
            parent_document_id: root.id.clone(),
            display_mode: sm.display_mode.clone(),
            node_count: 1,
            generation_span: 1,
            is_pinned: sm.layout_override.is_pinned,
            current_zone_id: sm.target_zone_id.clone(),
            current_scale: sm.layout_override.scale,
            current_x: sm.auto_transform.x + sm.layout_override.offset_x,
            current_y: sm.auto_transform.y + sm.layout_override.offset_y,
            local_x: 0.0,
            local_y: 0.0,
            width: default_w,
            height: default_h,
            pivot_x: default_w * 0.5,
            pivot_y: default_h * 0.5,
            local_name: None,
        })
        .collect();

    let edges: Vec<MeasuredEdgeInput> = root
        .edge_waypoints
        .iter()
        .map(|ew| MeasuredEdgeInput {
            edge_key: ew.edge_key.clone(),
            owner_document_id: root.id.clone(),
            parent_person_id: ew.parent_person_id.clone(),
            target_group_key: groups
                .first()
                .map(|g| g.group_key.clone())
                .unwrap_or_default(),
            is_pinned: ew.is_pinned,
            current_waypoints: ew.custom_waypoints.clone(),
        })
        .collect();

    let mut max_w: f64 = 1200.0;
    let mut max_h: f64 = 900.0;
    for n in &nodes {
        max_w = max_w.max(n.x + n.width + 80.0);
        max_h = max_h.max(n.y + n.height + 80.0);
    }

    let mut rules = AiPlacementRules::default();
    rules.treat_subtrees_as_rigid_blocks = treat_subtrees_as_rigid_blocks;

    BuildAiEnvelopeRequest {
        document_id: root.id.clone(),
        privacy_mode: AiPrivacyMode::ZeroPii,
        dimension_rounding_px: rounding_px,
        canvas: AiCanvasSpec {
            x: 0.0,
            y: 0.0,
            width: max_w,
            height: max_h,
            growth_direction: root.growth_direction.clone(),
        },
        rules: Some(rules),
        subtrees,
        groups,
        nodes,
        edges,
    }
}

/// Rendert ein kompaktes Zero-PII-Wireframe-SVG ausschließlich aus Token-IDs & Geometrie.
pub fn render_zero_pii_wireframe_svg(env: &LgAiEnvelopeV1) -> String {
    let cw = env.canvas.width.max(200.0);
    let ch = env.canvas.height.max(200.0);
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}" width="{:.0}" height="{:.0}" data-tier="tier0_zero_pii">"#,
        env.canvas.x, env.canvas.y, cw, ch, cw, ch
    );
    svg.push_str(
        r#"<style>.zone{fill:none;stroke:#2563eb;stroke-dasharray:6 4;stroke-width:2}.grp{fill:rgba(148,163,184,0.08);stroke:#94a3b8;stroke-width:1}.node{fill:#f8fafc;stroke:#334155;stroke-width:1.5}.node.pin{fill:#fef3c7;stroke:#d97706}.lbl{font:11px monospace;fill:#0f172a;text-anchor:middle;dominant-baseline:middle}.edge{fill:none;stroke:#64748b;stroke-width:1.2}</style>"#,
    );

    // Zielzonen
    for z in &env.outer_shapes {
        match &z.shape {
            TargetZoneShapeDto::Polygon { points } if points.len() >= 3 => {
                let pts = points
                    .iter()
                    .map(|p| format!("{:.1},{:.1}", env.canvas.x + p[0] * cw, env.canvas.y + p[1] * ch))
                    .collect::<Vec<_>>()
                    .join(" ");
                svg.push_str(&format!(r#"<polygon class="zone" points="{}" data-id="{}"/>"#, pts, z.id));
            }
            TargetZoneShapeDto::SvgPath { d, .. } => {
                svg.push_str(&format!(r#"<path class="zone" d="{}" data-id="{}"/>"#, d, z.id));
            }
            TargetZoneShapeDto::CircleSector {
                cx, cy, outer_radius, ..
            } => {
                let r = outer_radius * cw.min(ch);
                svg.push_str(&format!(
                    r#"<circle class="zone" cx="{:.1}" cy="{:.1}" r="{:.1}" data-id="{}"/>"#,
                    env.canvas.x + cx * cw,
                    env.canvas.y + cy * ch,
                    r,
                    z.id
                ));
            }
            _ => {}
        }
    }

    // Gruppen
    for g in &env.groups {
        svg.push_str(&format!(
            r#"<rect class="grp" x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="4" data-id="{}"/>"#,
            g.current_box.x, g.current_box.y, g.current_box.w, g.current_box.h, g.id
        ));
    }

    // Kanten
    for e in &env.edges {
        if e.current_waypoints.len() >= 2 {
            let pts = e
                .current_waypoints
                .iter()
                .map(|p| format!("{:.1},{:.1}", p[0], p[1]))
                .collect::<Vec<_>>()
                .join(" ");
            svg.push_str(&format!(r#"<polyline class="edge" points="{}" data-id="{}"/>"#, pts, e.id));
        }
    }

    // Knoten (streng nur Token-IDs, niemals Klarnamen/Daten)
    for n in &env.nodes {
        let cls = if n.is_pinned { "node pin" } else { "node" };
        let cx = n.current_pos.x + n.w * 0.5;
        let cy = n.current_pos.y + n.h * 0.5;
        svg.push_str(&format!(
            r#"<rect class="{}" x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="6" data-id="{}"/>"#,
            cls, n.current_pos.x, n.current_pos.y, n.w, n.h, n.id
        ));
        svg.push_str(&format!(
            r#"<text class="lbl" x="{:.1}" y="{:.1}">{}</text>"#,
            cx, cy, n.id
        ));
    }

    svg.push_str("</svg>");
    svg
}

// ============================================================================
// Security-, Aktivierungs- & UC-1-End-to-End-Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_in_memory_database;
    use crate::mcp_config::{create_profile, CreateMcpProfileInput, McpProfileKind};
    use std::net::TcpStream;

    fn seed_design_db() -> Arc<Mutex<Connection>> {
        let conn = init_in_memory_database().unwrap();
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data)
            VALUES
                ('I_CANARY_1', 'I_CANARY_1', 'SecretNameAlpha', 'CanarySurname', 'M', '15 MAY 1988', '{\"NOTE\": \"SECRET_NOTE\"}'),
                ('I_CANARY_2', 'I_CANARY_2', 'SecretNameBeta', 'CanarySurname', 'F', '20 JUN 1991', '{}');

            INSERT INTO design_documents (
                id, name, root_person_id, document_kind, growth_direction, lineage_policy,
                routing_style, enable_line_bridges, card_density_profile, card_config_json,
                known_person_ids_json, created_at, updated_at
            )
            VALUES (
                'doc_mcp_test', 'Geheimer Stammbaum Titel', 'I_CANARY_1', 'master', 'bottom_up', 'patrilinear',
                'orthogonal_bus', 1, 'standard', '{}',
                '[\"I_CANARY_1\", \"I_CANARY_2\"]', '2026-12-19T00:00:00Z', '2026-12-19T00:00:00Z'
            );
            ",
        )
        .unwrap();
        Arc::new(Mutex::new(conn))
    }

    fn send_raw_http(
        port: u16,
        method: &str,
        host: &str,
        origin: Option<&str>,
        auth: Option<&str>,
        body: &str,
    ) -> (u16, String) {
        use std::io::{Read, Write};
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut req = format!(
            "{} /mcp HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
            method,
            host,
            body.len()
        );
        if let Some(o) = origin {
            req.push_str(&format!("Origin: {}\r\n", o));
        }
        if let Some(a) = auth {
            req.push_str(&format!("Authorization: {}\r\n", a));
        }
        req.push_str("\r\n");
        req.push_str(body);
        stream.write_all(req.as_bytes()).unwrap();
        let mut resp = String::new();
        let _ = stream.read_to_string(&mut resp);
        let status = resp
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|c| c.parse::<u16>().ok())
            .unwrap_or(0);
        let body_part = resp.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        (status, body_part)
    }

    fn pick_free_port() -> u16 {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.local_addr().unwrap().port()
    }

    #[test]
    fn test_default_inactive_no_open_port_and_requires_active_profile() {
        let db = seed_design_db();
        let dir = std::env::temp_dir().join(format!("lg_mcp_srv_inactive_{}", uuid::Uuid::new_v4().simple()));
        let mut cfg = McpConfigFile::default();
        let free_port = pick_free_port();
        cfg.port = free_port;

        let mut rt = McpServerRuntime::new(cfg);
        assert!(!rt.is_running());
        assert!(
            TcpStream::connect(("127.0.0.1", free_port)).is_err(),
            "Im Standardzustand darf kein TCP-Port gebunden sein"
        );

        // Start ohne aktives Profil muss abgewiesen werden
        let err = rt.start(db, dir.clone(), None);
        assert!(err.is_err());
        assert!(!rt.is_running());
        assert!(TcpStream::connect(("127.0.0.1", free_port)).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_http_security_guards_auth_origin_tier_and_stop() {
        let db = seed_design_db();
        let dir = std::env::temp_dir().join(format!("lg_mcp_srv_sec_{}", uuid::Uuid::new_v4().simple()));
        let mut cfg = McpConfigFile::default();
        cfg.port = pick_free_port();

        let ro_created = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "CloudReadOnly".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier0ZeroPii,
                allow_design_write: false,
                allow_research_task_notes: false,
                allow_staging_proposals: false,
                allow_local_media: false,
            },
        )
        .unwrap();
        let rw_created = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "CloudDesignWrite".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier0ZeroPii,
                allow_design_write: true,
                allow_research_task_notes: false,
                allow_staging_proposals: false,
                allow_local_media: false,
            },
        )
        .unwrap();

        let updated_docs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let updated_docs_cb = Arc::clone(&updated_docs);
        let cb: DesignUpdatedCallback = Arc::new(move |doc_id: &str| {
            if let Ok(mut v) = updated_docs_cb.lock() {
                v.push(doc_id.to_string());
            }
        });

        let mut rt = McpServerRuntime::new(cfg);
        let status = rt.start(Arc::clone(&db), dir.clone(), Some(cb)).unwrap();
        let port = status.bound_port.unwrap();
        let host = format!("127.0.0.1:{}", port);

        // 1. Fremder Origin -> 403 Forbidden (CSRF / DNS-Rebinding)
        let (code, _) = send_raw_http(
            port,
            "POST",
            &host,
            Some("https://evil.example"),
            Some(&format!("Bearer {}", ro_created.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
        );
        assert_eq!(code, 403);

        // 2. Fremder Host -> 403 Forbidden (DNS-Rebinding)
        let (code, _) = send_raw_http(
            port,
            "POST",
            "evil.example:80",
            None,
            Some(&format!("Bearer {}", ro_created.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
        );
        assert_eq!(code, 403);

        // 3. Fehlender / falscher Bearer-Token -> 401 Unauthorized
        let (code, _) = send_raw_http(port, "POST", &host, None, None, r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#);
        assert_eq!(code, 401);
        let (code, _) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some("Bearer lgmcp_invalid"),
            r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
        );
        assert_eq!(code, 401);

        // 4. initialize + tools/list
        let (code, body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", ro_created.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        );
        assert_eq!(code, 200);
        assert!(body.contains("LineageGraph"));

        let (code, body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", ro_created.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
        );
        assert_eq!(code, 200);
        assert!(body.contains("design_get_layout_envelope"));
        assert!(body.contains("design_get_wireframe_svg"));

        // 5. design_list_documents & design_get_layout_envelope (Zero-PII-Canary-Check!)
        let (code, env_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", ro_created.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"design_get_layout_envelope","arguments":{"document_id":"doc_mcp_test","treat_subtrees_as_rigid_blocks":true}}}"#,
        );
        assert_eq!(code, 200);
        for leak in ["SecretNameAlpha", "SecretNameBeta", "CanarySurname", "15 MAY 1988", "SECRET_NOTE", "Geheimer Stammbaum Titel"] {
            assert!(!env_body.contains(leak), "Tier-0 Envelope leak: {}", leak);
        }
        assert!(env_body.contains("treatSubtreesAsRigidBlocks"));

        // 6. design_get_wireframe_svg (Zero-PII!)
        let (code, svg_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", ro_created.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"design_get_wireframe_svg","arguments":{"document_id":"doc_mcp_test"}}}"#,
        );
        assert_eq!(code, 200);
        assert!(svg_body.contains("<svg"));
        assert!(!svg_body.contains("SecretNameAlpha"));

        // 7. Write-Tool ohne allow_design_write -> 403 + Audit-Eintrag 'denied_tier'
        let (code, _) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", ro_created.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"design_apply_layout_solution","arguments":{"document_id":"doc_mcp_test","envelope_json":"{}"}}}"#,
        );
        assert_eq!(code, 403);

        // 8. Roundtrip: Envelope aus dem Read-Response extrahieren -> preview -> apply mit RW-Profil
        let rpc_env: Value = serde_json::from_str(&env_body).unwrap();
        let envelope_text = rpc_env["result"]["content"][0]["text"].as_str().unwrap().to_string();
        let preview_req = json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "design_preview_layout_solution",
                "arguments": {
                    "document_id": "doc_mcp_test",
                    "envelope_json": envelope_text
                }
            }
        });
        let (code, prev_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", rw_created.plaintext_token)),
            &preview_req.to_string(),
        );
        assert_eq!(code, 200);
        assert!(prev_body.contains("valid"));

        let apply_req = json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "design_apply_layout_solution",
                "arguments": {
                    "document_id": "doc_mcp_test",
                    "envelope_json": envelope_text
                }
            }
        });
        let (code, _) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", rw_created.plaintext_token)),
            &apply_req.to_string(),
        );
        assert_eq!(code, 200);
        assert_eq!(updated_docs.lock().unwrap().as_slice(), &["doc_mcp_test"]);

        // Audit-Log enthält denied_auth, denied_tier und ok
        let audit_statuses: Vec<String> = {
            let conn = db.lock().unwrap();
            mcp_data_layer::list_mcp_audit_entries(&conn, None)
                .unwrap()
                .into_iter()
                .map(|e| e.status)
                .collect()
        };
        assert!(audit_statuses.iter().any(|s| s == "denied_auth"));
        assert!(audit_statuses.iter().any(|s| s == "denied_tier"));
        assert!(audit_statuses.iter().any(|s| s == "ok"));

        // 9. Not-Aus / Stopp schließt Port sofort
        let stopped = rt.stop();
        assert!(!stopped.running);
        assert!(stopped.bound_port.is_none());
        assert!(
            TcpStream::connect(("127.0.0.1", port)).is_err(),
            "Nach Stopp muss der TCP-Port sofort geschlossen sein"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_stage3_tools_tier_enforcement_and_zero_pii() {
        let db = seed_design_db();
        {
            let conn = db.lock().unwrap();
            conn.execute_batch(
                "
                INSERT INTO research_tasks (id, person_id, gap_type, context_json, status, priority_score, notes, created_at, updated_at)
                VALUES ('T_MCP', 'I_CANARY_1', 'MISSING_DEATH', '{}', 'open', 70, 'EXISTING_NOTE', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
                ",
            )
            .unwrap();
        }
        let dir = std::env::temp_dir().join(format!("lg_mcp_srv_s3_{}", uuid::Uuid::new_v4().simple()));
        let mut cfg = McpConfigFile::default();
        cfg.port = pick_free_port();

        let t0 = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "Tier0Only".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier0ZeroPii,
                allow_design_write: false,
                allow_research_task_notes: false,
                allow_staging_proposals: false,
                allow_local_media: false,
            },
        )
        .unwrap();
        let t2_ro = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "Tier2ReadOnly".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier2PseudonymizedDomain,
                allow_design_write: false,
                allow_research_task_notes: false,
                allow_staging_proposals: false,
                allow_local_media: false,
            },
        )
        .unwrap();
        let t2_adv = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "Tier2Advice".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier2PseudonymizedDomain,
                allow_design_write: false,
                allow_research_task_notes: true,
                allow_staging_proposals: false,
                allow_local_media: false,
            },
        )
        .unwrap();

        let mut rt = McpServerRuntime::new(cfg);
        let status = rt.start(Arc::clone(&db), dir.clone(), None).unwrap();
        let port = status.bound_port.unwrap();
        let host = format!("127.0.0.1:{}", port);

        // Tier 0 darf Tier-1- und Tier-2-Tools nicht aufrufen -> 403
        for denied_tool in ["tree_get_anonymized_overview", "research_list_gaps", "quality_scan_plausibility"] {
            let req = json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": { "name": denied_tool, "arguments": {} }
            });
            let (code, _) = send_raw_http(
                port,
                "POST",
                &host,
                None,
                Some(&format!("Bearer {}", t0.plaintext_token)),
                &req.to_string(),
            );
            assert_eq!(code, 403, "Tier 0 must be blocked from {}", denied_tool);
        }

        // Tier 2 ReadOnly darf research_list_gaps & overview lesen (ohne Klarnamen), aber NICHT advice schreiben
        let (code, gaps_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", t2_ro.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"research_list_gaps","arguments":{}}}"#,
        );
        assert_eq!(code, 200);
        assert!(!gaps_body.contains("SecretNameAlpha"));
        assert!(!gaps_body.contains("EXISTING_NOTE"));

        let (code, _) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", t2_ro.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"research_add_task_advice","arguments":{"task_token":"t1","advice_text":"Test"}}}"#,
        );
        assert_eq!(code, 403);

        // Tier 2 mit allow_research_task_notes darf anhängen
        let (code, _) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", t2_adv.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"research_add_task_advice","arguments":{"task_token":"t1","advice_text":"Standesamt anfragen"}}}"#,
        );
        assert_eq!(code, 200);
        let note: String = db
            .lock()
            .unwrap()
            .query_row("SELECT notes FROM research_tasks WHERE id = 'T_MCP'", [], |r| r.get(0))
            .unwrap();
        assert!(note.contains("EXISTING_NOTE"));
        assert!(note.contains("[KI-Entwurf / Tier2Advice]"));
        assert!(note.contains("Standesamt anfragen"));

        let _ = rt.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_stage4_staging_capability_and_ai_draft_queueing() {
        let db = seed_design_db();
        let dir = std::env::temp_dir().join(format!("lg_mcp_srv_s4_{}", uuid::Uuid::new_v4().simple()));
        let mut cfg = McpConfigFile::default();
        cfg.port = pick_free_port();

        let no_stage = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "NoStaging".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier2PseudonymizedDomain,
                allow_design_write: false,
                allow_research_task_notes: false,
                allow_staging_proposals: false,
                allow_local_media: false,
            },
        )
        .unwrap();
        let can_stage = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "CanStage".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier2PseudonymizedDomain,
                allow_design_write: false,
                allow_research_task_notes: false,
                allow_staging_proposals: true,
                allow_local_media: false,
            },
        )
        .unwrap();

        let notified = Arc::new(Mutex::new(Vec::<usize>::new()));
        let notified_cb = Arc::clone(&notified);
        let mut rt = McpServerRuntime::new(cfg);
        rt.set_staging_updated_callback(Some(Arc::new(move |count| {
            notified_cb.lock().unwrap().push(count);
        })));
        let status = rt.start(Arc::clone(&db), dir.clone(), None).unwrap();
        let port = status.bound_port.unwrap();
        let host = format!("127.0.0.1:{}", port);

        // Ohne allow_staging_proposals -> 403
        let (code, _) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", no_stage.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"staging_propose_anomaly_fix","arguments":{"target_token":"I_CANARY_1","field_name":"birth_date","proposed_value":"1889"}}}"#,
        );
        assert_eq!(code, 403);

        // Mit allow_staging_proposals -> 200, ai_draft, pending, Kerndaten unberührt!
        let (code, body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", can_stage.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"staging_propose_anomaly_fix","arguments":{"target_token":"I_CANARY_1","field_name":"birth_date","proposed_value":"1889","rationale":"Check"}}}"#,
        );
        assert_eq!(code, 200);
        assert!(body.contains("ai_draft"));
        assert_eq!(notified.lock().unwrap().as_slice(), &[1]);
        let core_birth: String = db
            .lock()
            .unwrap()
            .query_row("SELECT birth_date FROM individuals WHERE id = 'I_CANARY_1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(core_birth, "15 MAY 1988");

        // staging_list_proposals liefert nur eigene Metadaten ohne Klarnamen
        let (code, list_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", can_stage.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"staging_list_proposals","arguments":{}}}"#,
        );
        assert_eq!(code, 200);
        assert!(list_body.contains("ai_draft"));
        assert!(!list_body.contains("SecretNameAlpha"));

        let _ = rt.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_stage5_tier2b_vs_tier3_media_hard_block() {
        let db = seed_design_db();
        {
            let conn = db.lock().unwrap();
            conn.execute_batch(
                "
                INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, death_date, json_data)
                VALUES ('I_HIST_S5', 'I_HIST_S5', 'GeorgHist', 'Froning', 'M', '01 JAN 1840', '01 JAN 1900', '{\"NOTE\":\"NO_2B_LEAK\"}');
                INSERT INTO lineage_branches (id, root_person_id, anchor_person_id, name, short_code, color, notes, created_at, updated_at)
                VALUES ('B_S5', 'I_HIST_S5', 'I_HIST_S5', 'Stamm S5', 'S5', '#000', '', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z');
                INSERT INTO media_assets (id, file_name, mime_type, width, height, byte_size, data, created_at)
                VALUES ('M_S5', 'doc.png', 'image/png', 1, 1, 4, X'89504E47', '2026-01-01T00:00:00Z');
                ",
            )
            .unwrap();
        }
        let dir = std::env::temp_dir().join(format!("lg_mcp_srv_s5_{}", uuid::Uuid::new_v4().simple()));
        let mut cfg = McpConfigFile::default();
        cfg.port = pick_free_port();

        let cloud_2b = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "Cloud2b".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier2bHistoricalPublic,
                allow_design_write: false,
                allow_research_task_notes: false,
                allow_staging_proposals: true,
                allow_local_media: false,
            },
        )
        .unwrap();
        let local_3 = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "OllamaTier3".to_string(),
                profile_kind: McpProfileKind::LocalOnlyOllama,
                max_tier: McpAccessTier::Tier3FullLocal,
                allow_design_write: false,
                allow_research_task_notes: false,
                allow_staging_proposals: true,
                allow_local_media: true,
            },
        )
        .unwrap();

        let mut rt = McpServerRuntime::new(cfg);
        let status = rt.start(Arc::clone(&db), dir.clone(), None).unwrap();
        let port = status.bound_port.unwrap();
        let host = format!("127.0.0.1:{}", port);

        // Cloud2b darf historisches Dossier ohne NOTEs abrufen
        let (code, body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", cloud_2b.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"chronicle_get_branch_dossier","arguments":{"branch_ref":"B_S5"}}}"#,
        );
        assert_eq!(code, 200);
        assert!(body.contains("GeorgHist"));
        assert!(!body.contains("NO_2B_LEAK"));

        // Cloud2b erhält IMMER 403 auf lokale Medien-Tools!
        for media_tool in [
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"media_list_local_assets","arguments":{}}}"#,
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"media_get_local_asset_base64","arguments":{"asset_id":"M_S5"}}}"#,
        ] {
            let (code, _) = send_raw_http(
                port,
                "POST",
                &host,
                None,
                Some(&format!("Bearer {}", cloud_2b.plaintext_token)),
                media_tool,
            );
            assert_eq!(code, 403, "CloudSafe must ALWAYS be denied media access");
        }

        // LocalOnlyOllama (Tier 3 + allow_local_media) erhält 200 OK
        let (code, media_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&format!("Bearer {}", local_3.plaintext_token)),
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"media_get_local_asset_base64","arguments":{"asset_id":"M_S5"}}}"#,
        );
        assert_eq!(code, 200);
        assert!(media_body.contains("iVBORw=="));

        let _ = rt.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_docs_capabilities_and_resources_tier0() {
        let db = seed_design_db();
        let dir = std::env::temp_dir().join(format!("lg_mcp_srv_docs_{}", uuid::Uuid::new_v4().simple()));
        let mut cfg = McpConfigFile::default();
        cfg.port = pick_free_port();

        let cloud_t0 = create_profile(
            &mut cfg,
            CreateMcpProfileInput {
                name: "CloudTier0Docs".to_string(),
                profile_kind: McpProfileKind::CloudSafe,
                max_tier: McpAccessTier::Tier0ZeroPii,
                allow_design_write: false,
                allow_research_task_notes: false,
                allow_staging_proposals: false,
                allow_local_media: false,
            },
        )
        .unwrap();

        let mut rt = McpServerRuntime::new(cfg);
        let status = rt.start(Arc::clone(&db), dir.clone(), None).unwrap();
        let port = status.bound_port.unwrap();
        let host = format!("127.0.0.1:{}", port);
        let auth = format!("Bearer {}", cloud_t0.plaintext_token);

        // 1. initialize advertises tools + resources
        let (code, init_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&auth),
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        );
        assert_eq!(code, 200);
        assert!(init_body.contains("\"resources\""));

        // 2. tools/list contains all 5 new Tier-0 tools
        let (code, list_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&auth),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
        );
        assert_eq!(code, 200);
        for t in [
            "app_get_capabilities",
            "docs_get_toc",
            "docs_search",
            "docs_get_section",
            "docs_get_guidance",
        ] {
            assert!(list_body.contains(t), "Missing tool in tools/list: {}", t);
        }

        // 3. app_get_capabilities (Zero-PII)
        let (code, cap_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&auth),
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"app_get_capabilities","arguments":{"lang":"de"}}}"#,
        );
        assert_eq!(code, 200);
        assert!(cap_body.contains("tier0_zero_pii"));
        assert!(cap_body.contains("ui_vs_mcp_matrix"));
        assert!(!cap_body.contains("SecretNameAlpha"));

        // 4. docs_get_toc, docs_search, docs_get_section, docs_get_guidance
        let (code, toc_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&auth),
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"docs_get_toc","arguments":{"lang":"de","max_depth":2}}}"#,
        );
        assert_eq!(code, 200);
        assert!(toc_body.contains("29-ki-anbindung"));

        let (code, search_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&auth),
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"docs_search","arguments":{"query":"3-Wege-Merge","lang":"de","limit":5}}}"#,
        );
        assert_eq!(code, 200);
        assert!(search_body.contains("gedcom_3way_merge"));

        let (code, sec_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&auth),
            r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"docs_get_section","arguments":{"section_id":"293-mcp-server-client-profile--werkzeuge","lang":"de"}}}"#,
        );
        assert_eq!(code, 200);
        assert!(sec_body.contains("MCP-Server"));

        let (code, guid_body) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&auth),
            r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"docs_get_guidance","arguments":{"topic":"troubleshooting","query":"403","lang":"de"}}}"#,
        );
        assert_eq!(code, 200);
        assert!(guid_body.contains("mcp_auth_and_staging"));

        // 5. resources/list & resources/read
        let (code, res_list) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&auth),
            r#"{"jsonrpc":"2.0","id":8,"method":"resources/list","params":{}}"#,
        );
        assert_eq!(code, 200);
        assert!(res_list.contains("lineagegraph://docs/user-guide/de"));

        let (code, res_read) = send_raw_http(
            port,
            "POST",
            &host,
            None,
            Some(&auth),
            r#"{"jsonrpc":"2.0","id":9,"method":"resources/read","params":{"uri":"lineagegraph://docs/use-cases"}}"#,
        );
        assert_eq!(code, 200);
        assert!(res_read.contains("gedcom_3way_merge"));

        // Audit-Log hat Tier-0-Einträge protokolliert
        let logged_tools: Vec<String> = {
            let conn = db.lock().unwrap();
            mcp_data_layer::list_mcp_audit_entries(&conn, None)
                .unwrap()
                .into_iter()
                .filter(|e| e.tier_used == "tier0_zero_pii" && e.status == "ok")
                .map(|e| e.tool_name)
                .collect()
        };
        assert!(logged_tools.contains(&"app_get_capabilities".to_string()));
        assert!(logged_tools.contains(&"docs_search".to_string()));
        assert!(logged_tools.contains(&"resources/read".to_string()));

        let _ = rt.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
