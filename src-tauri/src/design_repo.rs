use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use pbkdf2::pbkdf2_hmac_array;
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::Path;

const LGPROJ_MAGIC: &[u8; 8] = b"LGPROJ01";
const PBKDF2_ITERS: u32 = 100_000;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MediaAssetMetaDto {
    pub id: String,
    pub file_name: String,
    pub mime_type: String,
    pub width: i32,
    pub height: i32,
    pub byte_size: i64,
    pub created_at: String,
}

fn default_scale_one() -> f64 {
    1.0
}

fn default_true() -> bool {
    true
}

fn default_life_dates_layout() -> String {
    "single".to_string()
}

fn default_fill_ratio() -> f64 {
    0.65
}

fn default_harmonization_mode() -> String {
    "locked_uniform".to_string()
}

fn default_min_relative_scale() -> f64 {
    0.80
}

fn default_min_name_font_size_px() -> f64 {
    9.0
}

fn default_layout_mode() -> String {
    "hierarchical_bands".to_string()
}

fn default_relaxation_iterations() -> u32 {
    100
}

fn default_container_padding_px() -> f64 {
    24.0
}

fn default_crossing_weight() -> f64 {
    10.0
}

fn default_bridge_style() -> String {
    "arc".to_string()
}

fn default_edge_line_spacing_px() -> f64 {
    8.0
}

fn default_edge_obstacle_padding_px() -> f64 {
    12.0
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Transform2DDto {
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub rotation_deg: f64,
    #[serde(default = "default_scale_one")]
    pub scale: f64,
}

impl Default for Transform2DDto {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            rotation_deg: 0.0,
            scale: 1.0,
        }
    }
}

/// Einheitliche, nicht-destruktive Override-Struktur für Einzelknoten, Gruppen und Subbäume.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LayoutOverrideDto {
    #[serde(default)]
    pub offset_x: f64,
    #[serde(default)]
    pub offset_y: f64,
    #[serde(default)]
    pub rotation_deg: f64,
    #[serde(default = "default_scale_one")]
    pub scale: f64,
    #[serde(default)]
    pub is_pinned: bool,
}

impl Default for LayoutOverrideDto {
    fn default() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 0.0,
            rotation_deg: 0.0,
            scale: 1.0,
            is_pinned: false,
        }
    }
}

/// Frei konfigurierbare Kachelinhalte (serialisiert kompatibel mit Frontend `CardDisplayConfig`).
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default, rename_all = "camelCase")]
pub struct CardDisplayConfigDto {
    pub line1_bold: bool,
    pub line1_italic: bool,
    pub line2_bold: bool,
    pub line2_italic: bool,
    pub line3_bold: bool,
    pub line3_italic: bool,
    pub line4_bold: bool,
    pub line4_italic: bool,
    pub line5_bold: bool,
    pub line5_italic: bool,

    pub show_person_name: bool,
    pub show_henry_id: bool,
    pub show_generation: bool,

    pub life_dates_layout: String,
    pub show_birth_date: bool,
    pub show_birth_place: bool,
    pub show_death_date: bool,
    pub show_death_place: bool,
    pub show_chr_date: bool,
    pub show_chr_place: bool,
    pub show_only_years: bool,
    pub show_occupation: bool,

    pub show_marriage_counter: bool,
    pub show_marriage_date: bool,
    pub show_marriage_place: bool,
    pub show_spouse_name: bool,
    pub show_spouse_henry_id: bool,

    pub show_spouse_birth_date: bool,
    pub show_spouse_birth_place: bool,
    pub show_spouse_death_date: bool,
    pub show_spouse_death_place: bool,
    pub show_divorce: bool,

    pub dynamic_compact_height: bool,
}

impl Default for CardDisplayConfigDto {
    fn default() -> Self {
        Self {
            line1_bold: false,
            line1_italic: false,
            line2_bold: true,
            line2_italic: false,
            line3_bold: false,
            line3_italic: false,
            line4_bold: true,
            line4_italic: false,
            line5_bold: false,
            line5_italic: false,

            show_person_name: default_true(),
            show_henry_id: default_true(),
            show_generation: default_true(),

            life_dates_layout: default_life_dates_layout(),
            show_birth_date: default_true(),
            show_birth_place: false,
            show_death_date: default_true(),
            show_death_place: false,
            show_chr_date: false,
            show_chr_place: false,
            show_only_years: false,
            show_occupation: false,

            show_marriage_counter: default_true(),
            show_marriage_date: default_true(),
            show_marriage_place: false,
            show_spouse_name: default_true(),
            show_spouse_henry_id: default_true(),

            show_spouse_birth_date: false,
            show_spouse_birth_place: false,
            show_spouse_death_date: false,
            show_spouse_death_place: false,
            show_divorce: default_true(),

            dynamic_compact_height: default_true(),
        }
    }
}

/// Geometrie einer Hintergrund-Zielform (normiert [0..1] oder SVG-Masken-Pfad für ComfyUI-Abgleich).
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TargetZoneShapeDto {
    Polygon {
        points: Vec<[f64; 2]>,
    },
    CircleSector {
        cx: f64,
        cy: f64,
        inner_radius: f64,
        outer_radius: f64,
        start_angle_deg: f64,
        end_angle_deg: f64,
    },
    SvgPath {
        d: String,
        #[serde(default)]
        view_box: Option<[f64; 4]>,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DesignTargetZoneDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub sort_order: i32,
    pub shape: TargetZoneShapeDto,
    #[serde(default)]
    pub guide_axis: Option<Vec<[f64; 2]>>,
    #[serde(default)]
    pub allow_auto_rotation: bool,
    #[serde(default = "default_fill_ratio")]
    pub target_fill_ratio: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct CardScaleHarmonizationDto {
    #[serde(default = "default_harmonization_mode")]
    pub mode: String, // "locked_uniform" | "bounded_ratio" | "independent_fit"
    #[serde(default = "default_min_relative_scale")]
    pub min_relative_scale: f64,
    #[serde(default = "default_scale_one")]
    pub max_relative_scale: f64,
    #[serde(default = "default_min_name_font_size_px")]
    pub min_name_font_size_px: f64,
    #[serde(default = "default_true")]
    pub harmonize_card_profile: bool,
}

impl Default for CardScaleHarmonizationDto {
    fn default() -> Self {
        Self {
            mode: default_harmonization_mode(),
            min_relative_scale: default_min_relative_scale(),
            max_relative_scale: default_scale_one(),
            min_name_font_size_px: default_min_name_font_size_px(),
            harmonize_card_profile: true,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct PlacementSettingsDto {
    #[serde(default = "default_layout_mode")]
    pub layout_mode: String, // "hierarchical_bands" | "flexible_hierarchy" | "shape_packed"
    #[serde(default)]
    pub break_generation_levels: bool,
    #[serde(default)]
    pub enable_force_relaxation: bool,
    #[serde(default = "default_relaxation_iterations")]
    pub relaxation_iterations: u32,
    #[serde(default = "default_container_padding_px")]
    pub container_padding_px: f64,
    #[serde(default = "default_crossing_weight")]
    pub crossing_weight: f64,
    #[serde(default = "default_scale_one")]
    pub computed_world_scale: f64,
    #[serde(default)]
    pub scale_harmonization: CardScaleHarmonizationDto,
    #[serde(default = "default_bridge_style")]
    pub bridge_style: String, // "arc" | "gap"
    #[serde(default = "default_edge_obstacle_padding_px")]
    pub edge_obstacle_padding_px: f64,
    #[serde(default = "default_edge_line_spacing_px")]
    pub edge_line_spacing_px: f64,
    #[serde(default)]
    pub solved_origin_x: Option<f64>,
    #[serde(default)]
    pub solved_top_y: Option<f64>,
    #[serde(default)]
    pub show_panel_qr_codes: bool,
    #[serde(default)]
    pub panel_qr_base_url: Option<String>,
}

impl Default for PlacementSettingsDto {
    fn default() -> Self {
        Self {
            layout_mode: default_layout_mode(),
            break_generation_levels: false,
            enable_force_relaxation: false,
            relaxation_iterations: default_relaxation_iterations(),
            container_padding_px: default_container_padding_px(),
            crossing_weight: default_crossing_weight(),
            computed_world_scale: 1.0,
            scale_harmonization: CardScaleHarmonizationDto::default(),
            bridge_style: default_bridge_style(),
            edge_obstacle_padding_px: default_edge_obstacle_padding_px(),
            edge_line_spacing_px: default_edge_line_spacing_px(),
            solved_origin_x: None,
            solved_top_y: None,
            show_panel_qr_codes: false,
            panel_qr_base_url: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PersonDesignRuleDto {
    pub person_id: String,
    pub is_hidden: bool,
    pub custom_group_key: Option<String>,
    pub level_offset: i32,
    pub implex_active_parent_id: Option<String>,
    pub split_children_by_marriage: bool,
    #[serde(default)]
    pub layout_override: LayoutOverrideDto,
    #[serde(default)]
    pub needs_review: bool,
    #[serde(default)]
    pub review_reason: Option<String>,
    #[serde(default)]
    pub auto_placed_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GroupDesignRuleDto {
    pub group_key: String,
    pub anchor_parent_id: Option<String>,
    pub max_columns_per_row: Option<i32>,
    #[serde(default)]
    pub relative_delta_x: f64,
    pub dock_target_group_key: Option<String>,
    pub custom_member_ids: Option<Vec<String>>,
    pub level_override: Option<i32>,
    #[serde(default)]
    pub detach_from_level_band: bool,
    #[serde(default)]
    pub target_zone_id: Option<String>,
    #[serde(default)]
    pub auto_transform: Option<Transform2DDto>,
    #[serde(default)]
    pub layout_override: LayoutOverrideDto,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SubtreeMountRuleDto {
    pub anchor_person_id: String,
    pub sub_document_id: String,
    pub display_mode: String, // "inline" | "capsule" | "detached_panel"
    #[serde(default)]
    pub relative_delta_x: f64,
    #[serde(default)]
    pub target_zone_id: Option<String>,
    #[serde(default)]
    pub detach_from_level_bands: bool,
    #[serde(default)]
    pub auto_transform: Transform2DDto,
    #[serde(default)]
    pub layout_override: LayoutOverrideDto,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EdgeWaypointRuleDto {
    pub edge_key: String,
    pub parent_person_id: String,
    pub lane_offset_delta: f64,
    pub vertical_channel_delta_x: f64,
    #[serde(default)]
    pub bus_offset_delta: f64,
    #[serde(default)]
    pub custom_waypoints: Vec<[f64; 2]>,
    #[serde(default)]
    pub is_pinned: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DesignDocumentDto {
    pub id: String,
    pub name: String,
    pub root_person_id: String,
    pub document_kind: String,    // "master" | "subtree"
    pub growth_direction: String, // "bottom_up" | "top_down"
    pub lineage_policy: String,   // "patrilinear" | "matrilinear" | "oldest_branch"
    pub routing_style: String,    // "orthogonal_bus" | "organic_bezier"
    pub enable_line_bridges: bool,
    pub card_density_profile: String, // "detail" | "standard" | "compact_years" | "narrow"
    pub card_config_json: String,
    #[serde(default)]
    pub card_display_config: Option<CardDisplayConfigDto>,
    pub bg_asset_id: Option<String>,
    pub bg_config_json: Option<String>,
    #[serde(default)]
    pub placement_settings: PlacementSettingsDto,
    #[serde(default)]
    pub known_person_ids: Vec<String>,
    #[serde(default = "default_true")]
    pub show_master_root_tree: bool,
    #[serde(default)]
    pub target_zones: Vec<DesignTargetZoneDto>,
    pub created_at: String,
    pub updated_at: String,
    pub person_rules: Vec<PersonDesignRuleDto>,
    pub group_rules: Vec<GroupDesignRuleDto>,
    pub subtree_mounts: Vec<SubtreeMountRuleDto>,
    pub edge_waypoints: Vec<EdgeWaypointRuleDto>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DesignDocumentSummaryDto {
    pub id: String,
    pub name: String,
    pub root_person_id: String,
    pub document_kind: String,
    pub growth_direction: String,
    pub lineage_policy: String,
    pub card_density_profile: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DesignTreeBundleDto {
    pub root_document: DesignDocumentDto,
    pub sub_documents: HashMap<String, DesignDocumentDto>,
    pub media_assets: HashMap<String, String>,
    pub media_metas: HashMap<String, MediaAssetMetaDto>,
}

/// Normiert einen Winkel in Grad auf das halboffene Intervall `(-180.0, 180.0]`.
pub fn normalize_angle_deg(deg: f64) -> f64 {
    if !deg.is_finite() {
        return 0.0;
    }
    let mut a = deg % 360.0;
    if a <= -180.0 {
        a += 360.0;
    } else if a > 180.0 {
        a -= 360.0;
    }
    if a == -0.0 {
        0.0
    } else {
        a
    }
}

/// Komponiert eine Basis-Transformation mit einem nicht-destruktiven `LayoutOverride`.
pub fn compose_transform(base: &Transform2DDto, ovr: &LayoutOverrideDto) -> Transform2DDto {
    let base_scale = if base.scale.is_finite() && base.scale > 0.0 {
        base.scale
    } else {
        1.0
    };
    let ovr_scale = if ovr.scale.is_finite() && ovr.scale > 0.0 {
        ovr.scale
    } else {
        1.0
    };
    Transform2DDto {
        x: base.x + ovr.offset_x,
        y: base.y + ovr.offset_y,
        rotation_deg: normalize_angle_deg(base.rotation_deg + ovr.rotation_deg),
        scale: (base_scale * ovr_scale).clamp(0.1, 10.0),
    }
}

/// Wendet ein manuelles Verschiebungs-/Drehungs-/Skalierungs-Delta auf eine Personenregel an.
/// Setzt automatisch `is_pinned = true`, lässt `needs_review` aber zwingend unberührt!
pub fn apply_manual_person_override_delta(
    rule: &mut PersonDesignRuleDto,
    dx: f64,
    dy: f64,
    d_rot_deg: f64,
    scale_factor: f64,
) {
    let moved = dx.abs() > 1e-6
        || dy.abs() > 1e-6
        || d_rot_deg.abs() > 1e-6
        || (scale_factor - 1.0).abs() > 1e-6;
    rule.layout_override.offset_x += dx;
    rule.layout_override.offset_y += dy;
    rule.layout_override.rotation_deg =
        normalize_angle_deg(rule.layout_override.rotation_deg + d_rot_deg);
    let cur_scale = if rule.layout_override.scale.is_finite() && rule.layout_override.scale > 0.0 {
        rule.layout_override.scale
    } else {
        1.0
    };
    let factor = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    rule.layout_override.scale = (cur_scale * factor).clamp(0.25, 4.0);
    if moved {
        rule.layout_override.is_pinned = true;
    }
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{:02x}", b);
    }
    hex
}

pub fn store_media_asset_bytes(
    conn: &Connection,
    file_name: &str,
    mime_type: &str,
    width: i32,
    height: i32,
    data: &[u8],
) -> Result<MediaAssetMetaDto, String> {
    if data.is_empty() {
        return Err("Bilddatei ist leer.".to_string());
    }
    let hash_id = sha256_hex(data);
    let now = chrono::Utc::now().to_rfc3339();
    let byte_size = data.len() as i64;

    conn.execute(
        "INSERT OR IGNORE INTO media_assets (id, file_name, mime_type, width, height, byte_size, data, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![hash_id, file_name, mime_type, width, height, byte_size, data, now],
    )
    .map_err(|e| e.to_string())?;

    conn.query_row(
        "SELECT id, file_name, mime_type, width, height, byte_size, created_at FROM media_assets WHERE id = ?1",
        [&hash_id],
        |r| {
            Ok(MediaAssetMetaDto {
                id: r.get(0)?,
                file_name: r.get(1)?,
                mime_type: r.get(2)?,
                width: r.get(3)?,
                height: r.get(4)?,
                byte_size: r.get(5)?,
                created_at: r.get(6)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn store_media_asset_from_data_url(
    conn: &Connection,
    file_name: &str,
    data_url: &str,
    width: i32,
    height: i32,
) -> Result<MediaAssetMetaDto, String> {
    let trimmed = data_url.trim();
    if !trimmed.starts_with("data:") {
        return Err("Ungültige Data-URL für Media-Asset.".to_string());
    }
    let comma_idx = trimmed
        .find(',')
        .ok_or_else(|| "Fehlendes Komma in Data-URL.".to_string())?;
    let header = &trimmed[5..comma_idx];
    let payload_str = &trimmed[comma_idx + 1..];

    let mime_type = header
        .split(';')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("application/octet-stream");

    let bytes = if header.contains(";base64") {
        B64.decode(payload_str)
            .map_err(|e| format!("Base64-Dekodierung fehlgeschlagen: {}", e))?
    } else {
        payload_str.as_bytes().to_vec()
    };

    store_media_asset_bytes(conn, file_name, mime_type, width, height, &bytes)
}

pub fn get_media_asset_data_url(
    conn: &Connection,
    asset_id: &str,
) -> Result<Option<(MediaAssetMetaDto, String)>, String> {
    let row = conn.query_row(
        "SELECT id, file_name, mime_type, width, height, byte_size, data, created_at FROM media_assets WHERE id = ?1",
        [asset_id],
        |r| {
            let meta = MediaAssetMetaDto {
                id: r.get(0)?,
                file_name: r.get(1)?,
                mime_type: r.get(2)?,
                width: r.get(3)?,
                height: r.get(4)?,
                byte_size: r.get(5)?,
                created_at: r.get(7)?,
            };
            let blob: Vec<u8> = r.get(6)?;
            Ok((meta, blob))
        },
    );

    match row {
        Ok((meta, blob)) => {
            let encoded = B64.encode(&blob);
            let data_url = format!("data:{};base64,{}", meta.mime_type, encoded);
            Ok(Some((meta, data_url)))
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn list_design_documents(
    conn: &Connection,
    root_person_id: Option<&str>,
    document_kind: Option<&str>,
) -> Result<Vec<DesignDocumentSummaryDto>, String> {
    let mut sql = String::from(
        "SELECT id, name, root_person_id, document_kind, growth_direction, lineage_policy, card_density_profile, created_at, updated_at
         FROM design_documents WHERE 1=1",
    );
    let mut param_vals: Vec<String> = Vec::new();
    if let Some(rid) = root_person_id.filter(|s| !s.trim().is_empty()) {
        param_vals.push(rid.trim().to_string());
        sql.push_str(&format!(" AND root_person_id = ?{}", param_vals.len()));
    }
    if let Some(kind) = document_kind.filter(|s| !s.trim().is_empty()) {
        param_vals.push(kind.trim().to_string());
        sql.push_str(&format!(" AND document_kind = ?{}", param_vals.len()));
    }
    sql.push_str(" ORDER BY updated_at DESC, created_at DESC");

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = match param_vals.len() {
        0 => stmt.query_map([], map_summary_row),
        1 => stmt.query_map([&param_vals[0]], map_summary_row),
        _ => stmt.query_map([&param_vals[0], &param_vals[1]], map_summary_row),
    }
    .map_err(|e| e.to_string())?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

fn map_summary_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<DesignDocumentSummaryDto> {
    Ok(DesignDocumentSummaryDto {
        id: r.get(0)?,
        name: r.get(1)?,
        root_person_id: r.get(2)?,
        document_kind: r.get(3)?,
        growth_direction: r.get(4)?,
        lineage_policy: r.get(5)?,
        card_density_profile: r.get(6)?,
        created_at: r.get(7)?,
        updated_at: r.get(8)?,
    })
}

fn shape_kind_of(shape: &TargetZoneShapeDto) -> &'static str {
    match shape {
        TargetZoneShapeDto::Polygon { .. } => "polygon",
        TargetZoneShapeDto::CircleSector { .. } => "circle_sector",
        TargetZoneShapeDto::SvgPath { .. } => "svg_path",
    }
}

pub fn load_design_document(conn: &Connection, document_id: &str) -> Result<DesignDocumentDto, String> {
    let mut doc = conn
        .query_row(
            "SELECT id, name, root_person_id, document_kind, growth_direction, lineage_policy,
                    routing_style, enable_line_bridges, card_density_profile, card_config_json,
                    bg_asset_id, bg_config_json, placement_settings_json, known_person_ids_json,
                    show_master_root_tree, created_at, updated_at
             FROM design_documents WHERE id = ?1",
            [document_id],
            |r| {
                let card_config_json: String = r.get(9)?;
                let placement_json: String = r.get(12)?;
                let known_json: String = r.get(13)?;
                let show_master_root_tree = r.get::<_, i32>(14).unwrap_or(1) != 0;

                let card_display_config = serde_json::from_str::<CardDisplayConfigDto>(&card_config_json)
                    .ok()
                    .unwrap_or_default();
                let placement_settings = serde_json::from_str::<PlacementSettingsDto>(&placement_json)
                    .unwrap_or_default();
                let known_person_ids = serde_json::from_str::<Vec<String>>(&known_json)
                    .unwrap_or_default();

                Ok(DesignDocumentDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    root_person_id: r.get(2)?,
                    document_kind: r.get(3)?,
                    growth_direction: r.get(4)?,
                    lineage_policy: r.get(5)?,
                    routing_style: r.get(6)?,
                    enable_line_bridges: r.get::<_, i32>(7)? != 0,
                    card_density_profile: r.get(8)?,
                    card_config_json,
                    card_display_config: Some(card_display_config),
                    bg_asset_id: r.get(10)?,
                    bg_config_json: r.get(11)?,
                    placement_settings,
                    known_person_ids,
                    show_master_root_tree,
                    target_zones: Vec::new(),
                    created_at: r.get(15)?,
                    updated_at: r.get(16)?,
                    person_rules: Vec::new(),
                    group_rules: Vec::new(),
                    subtree_mounts: Vec::new(),
                    edge_waypoints: Vec::new(),
                })
            },
        )
        .map_err(|e| format!("Design-Dokument '{}' nicht gefunden: {}", document_id, e))?;

    {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, sort_order, shape_json, guide_axis_json, allow_auto_rotation, target_fill_ratio
                 FROM design_target_zones WHERE document_id = ?1 ORDER BY sort_order ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([document_id], |r| {
                let shape_json: String = r.get(3)?;
                let guide_json: Option<String> = r.get(4)?;
                let shape = serde_json::from_str::<TargetZoneShapeDto>(&shape_json).unwrap_or(
                    TargetZoneShapeDto::Polygon { points: Vec::new() },
                );
                let guide_axis = guide_json
                    .as_deref()
                    .and_then(|s| serde_json::from_str::<Vec<[f64; 2]>>(s).ok());
                Ok(DesignTargetZoneDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    sort_order: r.get(2)?,
                    shape,
                    guide_axis,
                    allow_auto_rotation: r.get::<_, i32>(5)? != 0,
                    target_fill_ratio: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?;
        doc.target_zones = rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    }

    {
        let mut stmt = conn
            .prepare(
                "SELECT person_id, is_hidden, custom_group_key, level_offset, implex_active_parent_id, split_children_by_marriage,
                        override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned,
                        needs_review, review_reason, auto_placed_at
                 FROM design_person_rules WHERE document_id = ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([document_id], |r| {
                Ok(PersonDesignRuleDto {
                    person_id: r.get(0)?,
                    is_hidden: r.get::<_, i32>(1)? != 0,
                    custom_group_key: r.get(2)?,
                    level_offset: r.get(3)?,
                    implex_active_parent_id: r.get(4)?,
                    split_children_by_marriage: r.get::<_, i32>(5)? != 0,
                    layout_override: LayoutOverrideDto {
                        offset_x: r.get(6)?,
                        offset_y: r.get(7)?,
                        rotation_deg: r.get(8)?,
                        scale: r.get(9)?,
                        is_pinned: r.get::<_, i32>(10)? != 0,
                    },
                    needs_review: r.get::<_, i32>(11)? != 0,
                    review_reason: r.get(12)?,
                    auto_placed_at: r.get(13)?,
                })
            })
            .map_err(|e| e.to_string())?;
        doc.person_rules = rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    }

    {
        let mut stmt = conn
            .prepare(
                "SELECT group_key, anchor_parent_id, max_columns_per_row, relative_delta_x,
                        dock_target_group_key, custom_member_ids_json, level_override,
                        detach_from_level_band, target_zone_id, auto_x, auto_y, auto_rotation_deg, auto_scale,
                        override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned
                 FROM design_group_rules WHERE document_id = ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([document_id], |r| {
                let members_json: Option<String> = r.get(5)?;
                let custom_member_ids = members_json
                    .as_deref()
                    .and_then(|s| serde_json::from_str::<Vec<String>>(s).ok());
                let auto_x: Option<f64> = r.get(9)?;
                let auto_y: Option<f64> = r.get(10)?;
                let auto_rot: f64 = r.get(11)?;
                let auto_scale: f64 = r.get(12)?;
                let auto_transform = match (auto_x, auto_y) {
                    (Some(x), Some(y)) => Some(Transform2DDto {
                        x,
                        y,
                        rotation_deg: auto_rot,
                        scale: auto_scale,
                    }),
                    _ => None,
                };
                let rel_dx: f64 = r.get(3)?;
                let ovr_dx: f64 = r.get(13)?;
                let effective_dx = if ovr_dx.abs() > 1e-9 { ovr_dx } else { rel_dx };
                Ok(GroupDesignRuleDto {
                    group_key: r.get(0)?,
                    anchor_parent_id: r.get(1)?,
                    max_columns_per_row: r.get(2)?,
                    relative_delta_x: effective_dx,
                    dock_target_group_key: r.get(4)?,
                    custom_member_ids,
                    level_override: r.get(6)?,
                    detach_from_level_band: r.get::<_, i32>(7)? != 0,
                    target_zone_id: r.get(8)?,
                    auto_transform,
                    layout_override: LayoutOverrideDto {
                        offset_x: effective_dx,
                        offset_y: r.get(14)?,
                        rotation_deg: r.get(15)?,
                        scale: r.get(16)?,
                        is_pinned: r.get::<_, i32>(17)? != 0,
                    },
                })
            })
            .map_err(|e| e.to_string())?;
        doc.group_rules = rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    }

    // Etwaige alte __card_offset__::<personId> Einträge verlustfrei in person_rules überführen
    let mut legacy_card_offsets: HashMap<String, f64> = HashMap::new();
    for gr in &doc.group_rules {
        if let Some(pid) = gr.group_key.strip_prefix("__card_offset__::") {
            let dx = gr.layout_override.offset_x;
            if dx.abs() > 1e-6 {
                legacy_card_offsets.insert(pid.to_string(), dx);
            }
        }
    }
    for (pid, dx) in legacy_card_offsets {
        if let Some(existing) = doc.person_rules.iter_mut().find(|pr| pr.person_id == pid) {
            if existing.layout_override.offset_x.abs() < 1e-6 {
                existing.layout_override.offset_x = dx;
            }
        } else {
            doc.person_rules.push(PersonDesignRuleDto {
                person_id: pid,
                is_hidden: false,
                custom_group_key: None,
                level_offset: 0,
                implex_active_parent_id: None,
                split_children_by_marriage: false,
                layout_override: LayoutOverrideDto {
                    offset_x: dx,
                    ..Default::default()
                },
                needs_review: false,
                review_reason: None,
                auto_placed_at: None,
            });
        }
    }

    {
        let mut stmt = conn
            .prepare(
                "SELECT anchor_person_id, sub_document_id, display_mode, relative_delta_x,
                        target_zone_id, detach_from_level_bands, auto_x, auto_y, auto_rotation_deg, auto_scale,
                        override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned
                 FROM design_subtree_mounts WHERE parent_document_id = ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([document_id], |r| {
                let rel_dx: f64 = r.get(3)?;
                let ovr_dx: f64 = r.get(10)?;
                let effective_dx = if ovr_dx.abs() > 1e-9 { ovr_dx } else { rel_dx };
                Ok(SubtreeMountRuleDto {
                    anchor_person_id: r.get(0)?,
                    sub_document_id: r.get(1)?,
                    display_mode: r.get(2)?,
                    relative_delta_x: effective_dx,
                    target_zone_id: r.get(4)?,
                    detach_from_level_bands: r.get::<_, i32>(5)? != 0,
                    auto_transform: Transform2DDto {
                        x: r.get(6)?,
                        y: r.get(7)?,
                        rotation_deg: r.get(8)?,
                        scale: r.get(9)?,
                    },
                    layout_override: LayoutOverrideDto {
                        offset_x: effective_dx,
                        offset_y: r.get(11)?,
                        rotation_deg: r.get(12)?,
                        scale: r.get(13)?,
                        is_pinned: r.get::<_, i32>(14)? != 0,
                    },
                })
            })
            .map_err(|e| e.to_string())?;
        doc.subtree_mounts = rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    }

    {
        let mut stmt = conn
            .prepare(
                "SELECT edge_key, parent_person_id, lane_offset_delta, vertical_channel_delta_x,
                        bus_offset_delta, custom_waypoints_json, is_pinned
                 FROM design_edge_waypoints WHERE document_id = ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([document_id], |r| {
                let wp_json: String = r.get(5)?;
                let custom_waypoints =
                    serde_json::from_str::<Vec<[f64; 2]>>(&wp_json).unwrap_or_default();
                Ok(EdgeWaypointRuleDto {
                    edge_key: r.get(0)?,
                    parent_person_id: r.get(1)?,
                    lane_offset_delta: r.get(2)?,
                    vertical_channel_delta_x: r.get(3)?,
                    bus_offset_delta: r.get(4)?,
                    custom_waypoints,
                    is_pinned: r.get::<_, i32>(6)? != 0,
                })
            })
            .map_err(|e| e.to_string())?;
        doc.edge_waypoints = rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    }

    Ok(doc)
}

pub fn load_design_tree_bundle(
    conn: &Connection,
    document_id: &str,
) -> Result<DesignTreeBundleDto, String> {
    let root_document = load_design_document(conn, document_id)?;
    let mut sub_documents: HashMap<String, DesignDocumentDto> = HashMap::new();
    let mut media_assets: HashMap<String, String> = HashMap::new();
    let mut media_metas: HashMap<String, MediaAssetMetaDto> = HashMap::new();

    let mut visited: HashSet<String> = HashSet::new();
    visited.insert(root_document.id.clone());

    let mut asset_ids_to_load: HashSet<String> = HashSet::new();
    if let Some(ref aid) = root_document.bg_asset_id {
        asset_ids_to_load.insert(aid.clone());
    }

    let mut queue: VecDeque<String> = VecDeque::new();
    for m in &root_document.subtree_mounts {
        if !visited.contains(&m.sub_document_id) {
            queue.push_back(m.sub_document_id.clone());
        }
    }

    while let Some(sub_id) = queue.pop_front() {
        if visited.contains(&sub_id) {
            continue;
        }
        visited.insert(sub_id.clone());
        if let Ok(sub_doc) = load_design_document(conn, &sub_id) {
            if let Some(ref aid) = sub_doc.bg_asset_id {
                asset_ids_to_load.insert(aid.clone());
            }
            for m in &sub_doc.subtree_mounts {
                if !visited.contains(&m.sub_document_id) {
                    queue.push_back(m.sub_document_id.clone());
                }
            }
            sub_documents.insert(sub_id, sub_doc);
        }
    }

    for aid in asset_ids_to_load {
        if let Ok(Some((meta, data_url))) = get_media_asset_data_url(conn, &aid) {
            media_assets.insert(aid.clone(), data_url);
            media_metas.insert(aid, meta);
        }
    }

    Ok(DesignTreeBundleDto {
        root_document,
        sub_documents,
        media_assets,
        media_metas,
    })
}

fn check_subtree_mount_cycle(
    conn: &Connection,
    doc_id: &str,
    direct_children: &[SubtreeMountRuleDto],
) -> Result<(), String> {
    let mut visited: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    for m in direct_children {
        if m.sub_document_id == doc_id {
            return Err("Zyklische Sub-Baum-Einbindung erkannt (Selbstreferenz).".to_string());
        }
        queue.push_back(m.sub_document_id.clone());
    }

    while let Some(cur) = queue.pop_front() {
        if !visited.insert(cur.clone()) {
            continue;
        }
        let mut stmt = conn
            .prepare("SELECT sub_document_id FROM design_subtree_mounts WHERE parent_document_id = ?1")
            .map_err(|e| e.to_string())?;
        let children: Vec<String> = stmt
            .query_map([&cur], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        for child_id in children {
            if child_id == doc_id {
                return Err("Zyklische Sub-Baum-Einbindung verhindert: Ziel-Sub-Baum bindet diesen Baum bereits ein.".to_string());
            }
            if !visited.contains(&child_id) {
                queue.push_back(child_id);
            }
        }
    }
    Ok(())
}

pub fn save_design_document(
    conn: &mut Connection,
    doc: DesignDocumentDto,
    overwrite_same_name: bool,
) -> Result<DesignDocumentSummaryDto, String> {
    save_design_document_checked(conn, doc, overwrite_same_name, None, true)
}

/// Saves a design document inside an IMMEDIATE transaction with optional optimistic locking
/// against `expected_updated_at` to prevent blind overwrites across concurrent clients.
pub fn save_design_document_checked(
    conn: &mut Connection,
    mut doc: DesignDocumentDto,
    overwrite_same_name: bool,
    expected_updated_at: Option<&str>,
    force_overwrite: bool,
) -> Result<DesignDocumentSummaryDto, String> {
    let trimmed_name = doc.name.trim().to_string();
    if trimmed_name.is_empty() {
        return Err("Design-Name darf nicht leer sein.".to_string());
    }
    doc.name = trimmed_name;

    let person_exists: bool = conn
        .query_row(
            "SELECT count(*) FROM individuals WHERE id = ?1",
            [&doc.root_person_id],
            |r| r.get::<_, i64>(0),
        )
        .map_err(|e| e.to_string())?
        > 0;
    if !person_exists {
        return Err(format!(
            "Spitzenahn / Ankerperson '{}' existiert nicht in der Datenbank.",
            doc.root_person_id
        ));
    }

    let now = chrono::Utc::now().to_rfc3339();
    if doc.created_at.trim().is_empty() {
        doc.created_at = now.clone();
    }
    doc.updated_at = now;

    if doc.id.trim().is_empty() {
        if overwrite_same_name {
            let existing: Option<String> = conn
                .query_row(
                    "SELECT id FROM design_documents WHERE root_person_id = ?1 AND name = ?2 AND document_kind = ?3 LIMIT 1",
                    params![doc.root_person_id, doc.name, doc.document_kind],
                    |r| r.get(0),
                )
                .ok();
            doc.id = existing.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        } else {
            doc.id = uuid::Uuid::new_v4().to_string();
        }
    }

    check_subtree_mount_cycle(conn, &doc.id, &doc.subtree_mounts)?;

    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;

    if !force_overwrite {
        if let Some(exp) = expected_updated_at.map(str::trim).filter(|s| !s.is_empty()) {
            let current_db_updated: Option<String> = tx
                .query_row(
                    "SELECT updated_at FROM design_documents WHERE id = ?1",
                    [&doc.id],
                    |r| r.get(0),
                )
                .ok();
            if let Some(ref db_ts) = current_db_updated {
                if db_ts != exp {
                    return Err(format!("DESIGN_CONFLICT:{}", db_ts));
                }
            }
        }
    }

    if let Some(ref cfg) = doc.card_display_config {
        doc.card_config_json = serde_json::to_string(cfg).unwrap_or_else(|_| "{}".to_string());
    } else if doc.card_config_json.trim().is_empty() {
        doc.card_config_json = "{}".to_string();
    }

    let placement_settings_json =
        serde_json::to_string(&doc.placement_settings).unwrap_or_else(|_| "{}".to_string());
    let mut dedup_known: Vec<String> = Vec::with_capacity(doc.known_person_ids.len());
    let mut seen_known: HashSet<String> = HashSet::new();
    for pid in &doc.known_person_ids {
        if seen_known.insert(pid.clone()) {
            dedup_known.push(pid.clone());
        }
    }
    let known_person_ids_json =
        serde_json::to_string(&dedup_known).unwrap_or_else(|_| "[]".to_string());

    tx.execute(
        "INSERT INTO design_documents (
            id, name, root_person_id, document_kind, growth_direction, lineage_policy,
            routing_style, enable_line_bridges, card_density_profile, card_config_json,
            bg_asset_id, bg_config_json, placement_settings_json, known_person_ids_json,
            show_master_root_tree, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            root_person_id = excluded.root_person_id,
            document_kind = excluded.document_kind,
            growth_direction = excluded.growth_direction,
            lineage_policy = excluded.lineage_policy,
            routing_style = excluded.routing_style,
            enable_line_bridges = excluded.enable_line_bridges,
            card_density_profile = excluded.card_density_profile,
            card_config_json = excluded.card_config_json,
            bg_asset_id = excluded.bg_asset_id,
            bg_config_json = excluded.bg_config_json,
            placement_settings_json = excluded.placement_settings_json,
            known_person_ids_json = excluded.known_person_ids_json,
            show_master_root_tree = excluded.show_master_root_tree,
            updated_at = excluded.updated_at",
        params![
            doc.id,
            doc.name,
            doc.root_person_id,
            doc.document_kind,
            doc.growth_direction,
            doc.lineage_policy,
            doc.routing_style,
            if doc.enable_line_bridges { 1 } else { 0 },
            doc.card_density_profile,
            doc.card_config_json,
            doc.bg_asset_id,
            doc.bg_config_json,
            placement_settings_json,
            known_person_ids_json,
            if doc.show_master_root_tree { 1 } else { 0 },
            doc.created_at,
            doc.updated_at
        ],
    )
    .map_err(|e| e.to_string())?;

    tx.execute("DELETE FROM design_target_zones WHERE document_id = ?1", [&doc.id])
        .map_err(|e| e.to_string())?;
    for z in &doc.target_zones {
        let shape_kind = shape_kind_of(&z.shape);
        let shape_json = serde_json::to_string(&z.shape).map_err(|e| e.to_string())?;
        let guide_axis_json = z
            .guide_axis
            .as_ref()
            .and_then(|g| serde_json::to_string(g).ok());
        tx.execute(
            "INSERT INTO design_target_zones (
                id, document_id, name, sort_order, shape_kind, shape_json,
                guide_axis_json, allow_auto_rotation, target_fill_ratio
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                z.id,
                doc.id,
                z.name,
                z.sort_order,
                shape_kind,
                shape_json,
                guide_axis_json,
                if z.allow_auto_rotation { 1 } else { 0 },
                z.target_fill_ratio
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.execute("DELETE FROM design_person_rules WHERE document_id = ?1", [&doc.id])
        .map_err(|e| e.to_string())?;
    for pr in &doc.person_rules {
        let p_ok: bool = tx
            .query_row("SELECT count(*) FROM individuals WHERE id = ?1", [&pr.person_id], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            > 0;
        if !p_ok {
            continue;
        }
        let imp_parent = pr.implex_active_parent_id.as_ref().filter(|pid| {
            tx.query_row("SELECT count(*) FROM individuals WHERE id = ?1", [pid], |r| r.get::<_, i64>(0))
                .unwrap_or(0)
                > 0
        });
        tx.execute(
            "INSERT INTO design_person_rules (
                document_id, person_id, is_hidden, custom_group_key, level_offset,
                implex_active_parent_id, split_children_by_marriage,
                override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned,
                needs_review, review_reason, auto_placed_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                doc.id,
                pr.person_id,
                if pr.is_hidden { 1 } else { 0 },
                pr.custom_group_key,
                pr.level_offset,
                imp_parent,
                if pr.split_children_by_marriage { 1 } else { 0 },
                pr.layout_override.offset_x,
                pr.layout_override.offset_y,
                normalize_angle_deg(pr.layout_override.rotation_deg),
                if pr.layout_override.scale > 0.0 { pr.layout_override.scale } else { 1.0 },
                if pr.layout_override.is_pinned { 1 } else { 0 },
                if pr.needs_review { 1 } else { 0 },
                pr.review_reason,
                pr.auto_placed_at
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.execute("DELETE FROM design_group_rules WHERE document_id = ?1", [&doc.id])
        .map_err(|e| e.to_string())?;
    for gr in &doc.group_rules {
        let anchor_parent = gr.anchor_parent_id.as_ref().filter(|pid| {
            tx.query_row("SELECT count(*) FROM individuals WHERE id = ?1", [pid], |r| r.get::<_, i64>(0))
                .unwrap_or(0)
                > 0
        });
        let members_json = gr
            .custom_member_ids
            .as_ref()
            .and_then(|v| serde_json::to_string(v).ok());
        let ovr_dx = if gr.layout_override.offset_x.abs() > 1e-9 {
            gr.layout_override.offset_x
        } else {
            gr.relative_delta_x
        };
        let (auto_x, auto_y, auto_rot, auto_scale) = match &gr.auto_transform {
            Some(at) => (
                Some(at.x),
                Some(at.y),
                normalize_angle_deg(at.rotation_deg),
                if at.scale > 0.0 { at.scale } else { 1.0 },
            ),
            None => (None, None, 0.0, 1.0),
        };
        tx.execute(
            "INSERT INTO design_group_rules (
                document_id, group_key, anchor_parent_id, max_columns_per_row,
                relative_delta_x, dock_target_group_key, custom_member_ids_json, level_override,
                detach_from_level_band, target_zone_id, auto_x, auto_y, auto_rotation_deg, auto_scale,
                override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
            params![
                doc.id,
                gr.group_key,
                anchor_parent,
                gr.max_columns_per_row,
                ovr_dx,
                gr.dock_target_group_key,
                members_json,
                gr.level_override,
                if gr.detach_from_level_band { 1 } else { 0 },
                gr.target_zone_id,
                auto_x,
                auto_y,
                auto_rot,
                auto_scale,
                ovr_dx,
                gr.layout_override.offset_y,
                normalize_angle_deg(gr.layout_override.rotation_deg),
                if gr.layout_override.scale > 0.0 { gr.layout_override.scale } else { 1.0 },
                if gr.layout_override.is_pinned { 1 } else { 0 }
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.execute("DELETE FROM design_subtree_mounts WHERE parent_document_id = ?1", [&doc.id])
        .map_err(|e| e.to_string())?;
    for m in &doc.subtree_mounts {
        let anchor_ok: bool = tx
            .query_row("SELECT count(*) FROM individuals WHERE id = ?1", [&m.anchor_person_id], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            > 0;
        let sub_ok: bool = tx
            .query_row("SELECT count(*) FROM design_documents WHERE id = ?1", [&m.sub_document_id], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            > 0;
        if !anchor_ok || !sub_ok {
            continue;
        }
        let ovr_dx = if m.layout_override.offset_x.abs() > 1e-9 {
            m.layout_override.offset_x
        } else {
            m.relative_delta_x
        };
        tx.execute(
            "INSERT INTO design_subtree_mounts (
                parent_document_id, anchor_person_id, sub_document_id, display_mode, relative_delta_x,
                target_zone_id, detach_from_level_bands, auto_x, auto_y, auto_rotation_deg, auto_scale,
                override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                doc.id,
                m.anchor_person_id,
                m.sub_document_id,
                m.display_mode,
                ovr_dx,
                m.target_zone_id,
                if m.detach_from_level_bands { 1 } else { 0 },
                m.auto_transform.x,
                m.auto_transform.y,
                normalize_angle_deg(m.auto_transform.rotation_deg),
                if m.auto_transform.scale > 0.0 { m.auto_transform.scale } else { 1.0 },
                ovr_dx,
                m.layout_override.offset_y,
                normalize_angle_deg(m.layout_override.rotation_deg),
                if m.layout_override.scale > 0.0 { m.layout_override.scale } else { 1.0 },
                if m.layout_override.is_pinned { 1 } else { 0 }
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.execute("DELETE FROM design_edge_waypoints WHERE document_id = ?1", [&doc.id])
        .map_err(|e| e.to_string())?;
    for wp in &doc.edge_waypoints {
        let p_ok: bool = tx
            .query_row("SELECT count(*) FROM individuals WHERE id = ?1", [&wp.parent_person_id], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            > 0;
        if !p_ok {
            continue;
        }
        let wp_json = serde_json::to_string(&wp.custom_waypoints).unwrap_or_else(|_| "[]".to_string());
        tx.execute(
            "INSERT INTO design_edge_waypoints (
                document_id, edge_key, parent_person_id, lane_offset_delta, vertical_channel_delta_x,
                bus_offset_delta, custom_waypoints_json, is_pinned
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                doc.id,
                wp.edge_key,
                wp.parent_person_id,
                wp.lane_offset_delta,
                wp.vertical_channel_delta_x,
                if wp.bus_offset_delta.is_finite() { wp.bus_offset_delta } else { 0.0 },
                wp_json,
                if wp.is_pinned { 1 } else { 0 }
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(DesignDocumentSummaryDto {
        id: doc.id,
        name: doc.name,
        root_person_id: doc.root_person_id,
        document_kind: doc.document_kind,
        growth_direction: doc.growth_direction,
        lineage_policy: doc.lineage_policy,
        card_density_profile: doc.card_density_profile,
        created_at: doc.created_at,
        updated_at: doc.updated_at,
    })
}

pub fn delete_design_document(conn: &Connection, document_id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM design_documents WHERE id = ?1", [document_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn touch_design_document_tx(tx: &Transaction, document_id: &str) -> Result<String, String> {
    let now = chrono::Utc::now().to_rfc3339();
    let affected = tx
        .execute(
            "UPDATE design_documents SET updated_at = ?1 WHERE id = ?2",
            params![now, document_id],
        )
        .map_err(|e| e.to_string())?;
    if affected == 0 {
        return Err(format!("Design-Dokument '{}' nicht gefunden.", document_id));
    }
    Ok(now)
}

/// Legt eine Hintergrund-Zielzone an oder aktualisiert sie (Polygon, Kreissektor oder SVG-Pfad).
pub fn upsert_design_target_zone(
    conn: &mut Connection,
    document_id: &str,
    mut zone: DesignTargetZoneDto,
) -> Result<DesignTargetZoneDto, String> {
    if zone.id.trim().is_empty() {
        zone.id = format!("zone_{}", uuid::Uuid::new_v4().simple());
    }
    zone.name = zone.name.trim().to_string();
    if zone.name.is_empty() {
        zone.name = "Zielzone".to_string();
    }
    if !zone.target_fill_ratio.is_finite() || zone.target_fill_ratio <= 0.05 {
        zone.target_fill_ratio = 0.65;
    } else {
        zone.target_fill_ratio = zone.target_fill_ratio.clamp(0.1, 0.95);
    }

    let shape_kind = shape_kind_of(&zone.shape);
    let shape_json = serde_json::to_string(&zone.shape).map_err(|e| e.to_string())?;
    let guide_axis_json = zone
        .guide_axis
        .as_ref()
        .and_then(|g| serde_json::to_string(g).ok());

    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    touch_design_document_tx(&tx, document_id)?;

    tx.execute(
        "INSERT INTO design_target_zones (
            id, document_id, name, sort_order, shape_kind, shape_json,
            guide_axis_json, allow_auto_rotation, target_fill_ratio
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        ON CONFLICT(document_id, id) DO UPDATE SET
            name = excluded.name,
            sort_order = excluded.sort_order,
            shape_kind = excluded.shape_kind,
            shape_json = excluded.shape_json,
            guide_axis_json = excluded.guide_axis_json,
            allow_auto_rotation = excluded.allow_auto_rotation,
            target_fill_ratio = excluded.target_fill_ratio",
        params![
            zone.id,
            document_id,
            zone.name,
            zone.sort_order,
            shape_kind,
            shape_json,
            guide_axis_json,
            if zone.allow_auto_rotation { 1 } else { 0 },
            zone.target_fill_ratio
        ],
    )
    .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(zone)
}

pub fn delete_design_target_zone(
    conn: &mut Connection,
    document_id: &str,
    zone_id: &str,
) -> Result<(), String> {
    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    touch_design_document_tx(&tx, document_id)?;
    tx.execute(
        "DELETE FROM design_target_zones WHERE document_id = ?1 AND id = ?2",
        params![document_id, zone_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE design_group_rules SET target_zone_id = NULL WHERE document_id = ?1 AND target_zone_id = ?2",
        params![document_id, zone_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE design_subtree_mounts SET target_zone_id = NULL WHERE parent_document_id = ?1 AND target_zone_id = ?2",
        params![document_id, zone_id],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

/// Aktualisiert die konfigurierbaren Kachel-Anzeigefelder (`CardDisplayConfigDto`) direkt am Dokument.
pub fn update_card_display_config(
    conn: &mut Connection,
    document_id: &str,
    config: CardDisplayConfigDto,
) -> Result<String, String> {
    let cfg_json = serde_json::to_string(&config).map_err(|e| e.to_string())?;
    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    let updated_at = touch_design_document_tx(&tx, document_id)?;
    tx.execute(
        "UPDATE design_documents SET card_config_json = ?1, updated_at = ?2 WHERE id = ?3",
        params![cfg_json, updated_at, document_id],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(updated_at)
}

/// Speichert oder aktualisiert das nicht-destruktive `LayoutOverride` einer Einzelperson.
/// Setzt bei `auto_pin_on_change = true` automatisch `is_pinned = true`, bewahrt aber
/// zwingend einen bestehenden `needs_review`-Status bis zur expliziten Quittierung!
pub fn upsert_person_layout_override(
    conn: &mut Connection,
    document_id: &str,
    person_id: &str,
    mut layout_override: LayoutOverrideDto,
    auto_pin_on_change: bool,
) -> Result<PersonDesignRuleDto, String> {
    if auto_pin_on_change {
        layout_override.is_pinned = true;
    }
    layout_override.rotation_deg = normalize_angle_deg(layout_override.rotation_deg);
    if !layout_override.scale.is_finite() || layout_override.scale <= 0.0 {
        layout_override.scale = 1.0;
    } else {
        layout_override.scale = layout_override.scale.clamp(0.25, 4.0);
    }

    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    touch_design_document_tx(&tx, document_id)?;

    let person_ok: bool = tx
        .query_row(
            "SELECT count(*) FROM individuals WHERE id = ?1",
            [person_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
        > 0;
    if !person_ok {
        return Err(format!("Person '{}' existiert nicht.", person_id));
    }

    tx.execute(
        "INSERT INTO design_person_rules (
            document_id, person_id, is_hidden, custom_group_key, level_offset,
            implex_active_parent_id, split_children_by_marriage,
            override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned,
            needs_review, review_reason, auto_placed_at
        ) VALUES (?1, ?2, 0, NULL, 0, NULL, 0, ?3, ?4, ?5, ?6, ?7, 0, NULL, NULL)
        ON CONFLICT(document_id, person_id) DO UPDATE SET
            override_offset_x = excluded.override_offset_x,
            override_offset_y = excluded.override_offset_y,
            override_rotation_deg = excluded.override_rotation_deg,
            override_scale = excluded.override_scale,
            is_pinned = excluded.is_pinned",
        params![
            document_id,
            person_id,
            layout_override.offset_x,
            layout_override.offset_y,
            layout_override.rotation_deg,
            layout_override.scale,
            if layout_override.is_pinned { 1 } else { 0 }
        ],
    )
    .map_err(|e| e.to_string())?;

    let updated = tx
        .query_row(
            "SELECT person_id, is_hidden, custom_group_key, level_offset, implex_active_parent_id, split_children_by_marriage,
                    override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned,
                    needs_review, review_reason, auto_placed_at
             FROM design_person_rules WHERE document_id = ?1 AND person_id = ?2",
            params![document_id, person_id],
            |r| {
                Ok(PersonDesignRuleDto {
                    person_id: r.get(0)?,
                    is_hidden: r.get::<_, i32>(1)? != 0,
                    custom_group_key: r.get(2)?,
                    level_offset: r.get(3)?,
                    implex_active_parent_id: r.get(4)?,
                    split_children_by_marriage: r.get::<_, i32>(5)? != 0,
                    layout_override: LayoutOverrideDto {
                        offset_x: r.get(6)?,
                        offset_y: r.get(7)?,
                        rotation_deg: r.get(8)?,
                        scale: r.get(9)?,
                        is_pinned: r.get::<_, i32>(10)? != 0,
                    },
                    needs_review: r.get::<_, i32>(11)? != 0,
                    review_reason: r.get(12)?,
                    auto_placed_at: r.get(13)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(updated)
}

/// Aktualisiert die globalen Auto-Placement- und Kachel-Harmonisierungs-Einstellungen am Dokument.
pub fn update_placement_settings(
    conn: &mut Connection,
    document_id: &str,
    settings: PlacementSettingsDto,
) -> Result<String, String> {
    let settings_json = serde_json::to_string(&settings).map_err(|e| e.to_string())?;
    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    let updated_at = touch_design_document_tx(&tx, document_id)?;
    tx.execute(
        "UPDATE design_documents SET placement_settings_json = ?1, updated_at = ?2 WHERE id = ?3",
        params![settings_json, updated_at, document_id],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(updated_at)
}

/// Aktualisiert die nicht-destruktive 2D-Transformation (Translation, Rotation, Scale, Pinning)
/// sowie optionale Zielzonen-Bindung eines eingebetteten Subbaum-Containers.
/// Lässt `needs_review` von Personen im Eltern- und Sub-Dokument zwingend unberührt!
pub fn upsert_subtree_mount_override(
    conn: &mut Connection,
    parent_document_id: &str,
    anchor_person_id: &str,
    mut layout_override: LayoutOverrideDto,
    target_zone_id: Option<String>,
    detach_from_level_bands: Option<bool>,
    auto_pin_on_change: bool,
) -> Result<SubtreeMountRuleDto, String> {
    if auto_pin_on_change {
        layout_override.is_pinned = true;
    }
    layout_override.rotation_deg = normalize_angle_deg(layout_override.rotation_deg);
    if !layout_override.scale.is_finite() || layout_override.scale <= 0.0 {
        layout_override.scale = 1.0;
    } else {
        layout_override.scale = layout_override.scale.clamp(0.2, 4.0);
    }

    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    touch_design_document_tx(&tx, parent_document_id)?;

    let existing_detach: i32 = tx
        .query_row(
            "SELECT detach_from_level_bands FROM design_subtree_mounts
             WHERE parent_document_id = ?1 AND anchor_person_id = ?2",
            params![parent_document_id, anchor_person_id],
            |r| r.get(0),
        )
        .map_err(|_| {
            format!(
                "Subbaum-Mount für Ankerperson '{}' in Dokument '{}' nicht gefunden.",
                anchor_person_id, parent_document_id
            )
        })?;

    let effective_detach = match detach_from_level_bands {
        Some(v) => {
            if v {
                1
            } else {
                0
            }
        }
        None => existing_detach,
    };

    tx.execute(
        "UPDATE design_subtree_mounts SET
            relative_delta_x = ?1,
            override_offset_x = ?1,
            override_offset_y = ?2,
            override_rotation_deg = ?3,
            override_scale = ?4,
            is_pinned = ?5,
            target_zone_id = ?6,
            detach_from_level_bands = ?7
         WHERE parent_document_id = ?8 AND anchor_person_id = ?9",
        params![
            layout_override.offset_x,
            layout_override.offset_y,
            layout_override.rotation_deg,
            layout_override.scale,
            if layout_override.is_pinned { 1 } else { 0 },
            target_zone_id,
            effective_detach,
            parent_document_id,
            anchor_person_id
        ],
    )
    .map_err(|e| e.to_string())?;

    let updated = tx
        .query_row(
            "SELECT anchor_person_id, sub_document_id, display_mode, relative_delta_x,
                    target_zone_id, detach_from_level_bands, auto_x, auto_y, auto_rotation_deg, auto_scale,
                    override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned
             FROM design_subtree_mounts
             WHERE parent_document_id = ?1 AND anchor_person_id = ?2",
            params![parent_document_id, anchor_person_id],
            |r| {
                let ovr_dx: f64 = r.get(10)?;
                Ok(SubtreeMountRuleDto {
                    anchor_person_id: r.get(0)?,
                    sub_document_id: r.get(1)?,
                    display_mode: r.get(2)?,
                    relative_delta_x: ovr_dx,
                    target_zone_id: r.get(4)?,
                    detach_from_level_bands: r.get::<_, i32>(5)? != 0,
                    auto_transform: Transform2DDto {
                        x: r.get(6)?,
                        y: r.get(7)?,
                        rotation_deg: r.get(8)?,
                        scale: r.get(9)?,
                    },
                    layout_override: LayoutOverrideDto {
                        offset_x: ovr_dx,
                        offset_y: r.get(11)?,
                        rotation_deg: r.get(12)?,
                        scale: r.get(13)?,
                        is_pinned: r.get::<_, i32>(14)? != 0,
                    },
                })
            },
        )
        .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(updated)
}

/// Aktualisiert oder erstellt das nicht-destruktive `LayoutOverride` einer Geschwistergruppe.
pub fn upsert_group_layout_override(
    conn: &mut Connection,
    document_id: &str,
    group_key: &str,
    mut layout_override: LayoutOverrideDto,
    auto_pin_on_change: bool,
) -> Result<GroupDesignRuleDto, String> {
    if auto_pin_on_change {
        layout_override.is_pinned = true;
    }
    layout_override.rotation_deg = normalize_angle_deg(layout_override.rotation_deg);
    if !layout_override.scale.is_finite() || layout_override.scale <= 0.0 {
        layout_override.scale = 1.0;
    } else {
        layout_override.scale = layout_override.scale.clamp(0.2, 4.0);
    }

    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    touch_design_document_tx(&tx, document_id)?;

    tx.execute(
        "INSERT INTO design_group_rules (
            document_id, group_key, anchor_parent_id, max_columns_per_row,
            relative_delta_x, dock_target_group_key, custom_member_ids_json, level_override,
            detach_from_level_band, target_zone_id, auto_x, auto_y, auto_rotation_deg, auto_scale,
            override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned
        ) VALUES (?1, ?2, NULL, NULL, ?3, NULL, NULL, NULL, 0, NULL, NULL, NULL, 0.0, 1.0, ?3, ?4, ?5, ?6, ?7)
        ON CONFLICT(document_id, group_key) DO UPDATE SET
            relative_delta_x = excluded.relative_delta_x,
            override_offset_x = excluded.override_offset_x,
            override_offset_y = excluded.override_offset_y,
            override_rotation_deg = excluded.override_rotation_deg,
            override_scale = excluded.override_scale,
            is_pinned = excluded.is_pinned",
        params![
            document_id,
            group_key,
            layout_override.offset_x,
            layout_override.offset_y,
            layout_override.rotation_deg,
            layout_override.scale,
            if layout_override.is_pinned { 1 } else { 0 }
        ],
    )
    .map_err(|e| e.to_string())?;

    let updated = tx
        .query_row(
            "SELECT group_key, anchor_parent_id, max_columns_per_row, relative_delta_x,
                    dock_target_group_key, custom_member_ids_json, level_override,
                    detach_from_level_band, target_zone_id, auto_x, auto_y, auto_rotation_deg, auto_scale,
                    override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned
             FROM design_group_rules WHERE document_id = ?1 AND group_key = ?2",
            params![document_id, group_key],
            |r| {
                let members_json: Option<String> = r.get(5)?;
                let custom_member_ids = members_json
                    .as_deref()
                    .and_then(|s| serde_json::from_str::<Vec<String>>(s).ok());
                let auto_x: Option<f64> = r.get(9)?;
                let auto_y: Option<f64> = r.get(10)?;
                let auto_transform = match (auto_x, auto_y) {
                    (Some(x), Some(y)) => Some(Transform2DDto {
                        x,
                        y,
                        rotation_deg: r.get(11)?,
                        scale: r.get(12)?,
                    }),
                    _ => None,
                };
                let ovr_dx: f64 = r.get(13)?;
                Ok(GroupDesignRuleDto {
                    group_key: r.get(0)?,
                    anchor_parent_id: r.get(1)?,
                    max_columns_per_row: r.get(2)?,
                    relative_delta_x: ovr_dx,
                    dock_target_group_key: r.get(4)?,
                    custom_member_ids,
                    level_override: r.get(6)?,
                    detach_from_level_band: r.get::<_, i32>(7)? != 0,
                    target_zone_id: r.get(8)?,
                    auto_transform,
                    layout_override: LayoutOverrideDto {
                        offset_x: ovr_dx,
                        offset_y: r.get(14)?,
                        rotation_deg: r.get(15)?,
                        scale: r.get(16)?,
                        is_pinned: r.get::<_, i32>(17)? != 0,
                    },
                })
            },
        )
        .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(updated)
}

/// Speichert oder aktualisiert manuelle Kanten-Wegpunkte (`custom_waypoints_json` & `is_pinned`)
/// in `design_edge_waypoints`, sodass das A*-Routing diese beim Neuladen respektiert.
pub fn upsert_edge_waypoint(
    conn: &mut Connection,
    document_id: &str,
    mut waypoint: EdgeWaypointRuleDto,
) -> Result<EdgeWaypointRuleDto, String> {
    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    touch_design_document_tx(&tx, document_id)?;

    let parent_ok: bool = tx
        .query_row(
            "SELECT count(*) FROM individuals WHERE id = ?1",
            [&waypoint.parent_person_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
        > 0;
    if !parent_ok {
        return Err(format!(
            "Elternperson '{}' für Wegpunkt '{}' existiert nicht.",
            waypoint.parent_person_id, waypoint.edge_key
        ));
    }

    if !waypoint.lane_offset_delta.is_finite() {
        waypoint.lane_offset_delta = 0.0;
    }
    if !waypoint.vertical_channel_delta_x.is_finite() {
        waypoint.vertical_channel_delta_x = 0.0;
    }
    if !waypoint.bus_offset_delta.is_finite() {
        waypoint.bus_offset_delta = 0.0;
    }
    let wp_json = serde_json::to_string(&waypoint.custom_waypoints).unwrap_or_else(|_| "[]".to_string());

    tx.execute(
        "INSERT INTO design_edge_waypoints (
            document_id, edge_key, parent_person_id, lane_offset_delta, vertical_channel_delta_x,
            bus_offset_delta, custom_waypoints_json, is_pinned
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ON CONFLICT(document_id, edge_key) DO UPDATE SET
            parent_person_id = excluded.parent_person_id,
            lane_offset_delta = excluded.lane_offset_delta,
            vertical_channel_delta_x = excluded.vertical_channel_delta_x,
            bus_offset_delta = excluded.bus_offset_delta,
            custom_waypoints_json = excluded.custom_waypoints_json,
            is_pinned = excluded.is_pinned",
        params![
            document_id,
            waypoint.edge_key,
            waypoint.parent_person_id,
            waypoint.lane_offset_delta,
            waypoint.vertical_channel_delta_x,
            waypoint.bus_offset_delta,
            wp_json,
            if waypoint.is_pinned { 1 } else { 0 }
        ],
    )
    .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(waypoint)
}

/// Entfernt eine benutzerdefinierte Kanten-Wegpunktregel aus `design_edge_waypoints`.
pub fn delete_edge_waypoint(
    conn: &mut Connection,
    document_id: &str,
    edge_key: &str,
) -> Result<(), String> {
    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    touch_design_document_tx(&tx, document_id)?;
    tx.execute(
        "DELETE FROM design_edge_waypoints WHERE document_id = ?1 AND edge_key = ?2",
        params![document_id, edge_key],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

/// Quittiert (`mark_resolved = true`) oder markiert (`mark_resolved = false`) den Suspect-/Review-Status
/// ausgewählter Personen in einem Design-Dokument, ohne `is_pinned` oder manuelle Overrides zu verändern.
pub fn resolve_review_flag(
    conn: &mut Connection,
    document_id: &str,
    person_ids: &[String],
    mark_resolved: bool,
    reason: Option<&str>,
) -> Result<usize, String> {
    if person_ids.is_empty() {
        return Ok(0);
    }

    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    let now = touch_design_document_tx(&tx, document_id)?;

    let mut updated_count = 0usize;
    let mut newly_known: Vec<String> = Vec::new();
    let effective_reason = reason
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("manual");

    for pid in person_ids {
        let p_ok: bool = tx
            .query_row("SELECT count(*) FROM individuals WHERE id = ?1", [pid], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            > 0;
        if !p_ok {
            continue;
        }

        if mark_resolved {
            tx.execute(
                "INSERT INTO design_person_rules (
                    document_id, person_id, is_hidden, custom_group_key, level_offset,
                    implex_active_parent_id, split_children_by_marriage,
                    override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned,
                    needs_review, review_reason, auto_placed_at
                ) VALUES (?1, ?2, 0, NULL, 0, NULL, 0, 0.0, 0.0, 0.0, 1.0, 0, 0, NULL, NULL)
                ON CONFLICT(document_id, person_id) DO UPDATE SET
                    needs_review = 0,
                    review_reason = NULL",
                params![document_id, pid],
            )
            .map_err(|e| e.to_string())?;
            newly_known.push(pid.clone());
        } else {
            tx.execute(
                "INSERT INTO design_person_rules (
                    document_id, person_id, is_hidden, custom_group_key, level_offset,
                    implex_active_parent_id, split_children_by_marriage,
                    override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned,
                    needs_review, review_reason, auto_placed_at
                ) VALUES (?1, ?2, 0, NULL, 0, NULL, 0, 0.0, 0.0, 0.0, 1.0, 0, 1, ?3, ?4)
                ON CONFLICT(document_id, person_id) DO UPDATE SET
                    needs_review = 1,
                    review_reason = excluded.review_reason,
                    auto_placed_at = COALESCE(design_person_rules.auto_placed_at, excluded.auto_placed_at)",
                params![document_id, pid, effective_reason, now],
            )
            .map_err(|e| e.to_string())?;
        }
        updated_count += 1;
    }

    if mark_resolved && !newly_known.is_empty() {
        let known_raw: String = tx
            .query_row(
                "SELECT known_person_ids_json FROM design_documents WHERE id = ?1",
                [document_id],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| "[]".to_string());
        let mut known_vec = serde_json::from_str::<Vec<String>>(&known_raw).unwrap_or_default();
        let mut seen: HashSet<String> = known_vec.iter().cloned().collect();
        for pid in newly_known {
            if seen.insert(pid.clone()) {
                known_vec.push(pid);
            }
        }
        let next_known_json = serde_json::to_string(&known_vec).unwrap_or_else(|_| "[]".to_string());
        tx.execute(
            "UPDATE design_documents SET known_person_ids_json = ?1 WHERE id = ?2",
            params![next_known_json, document_id],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(updated_count)
}

/// Migriert verlustfrei etwaige Altdaten aus `design_layouts` in das neue relationale Design-Schema.
pub fn migrate_legacy_design_layouts(conn: &Connection) -> Result<(), String> {
    let mut stmt = match conn.prepare(
        "SELECT id, proband_id, name, created_at, layout_data, COALESCE(layout_type, 'master'), anchor_person_id
         FROM design_layouts
         WHERE id NOT IN (SELECT id FROM design_documents)",
    ) {
        Ok(s) => s,
        Err(_) => return Ok(()),
    };

    let legacy_rows: Vec<(String, String, String, String, String, String, Option<String>)> = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();

    if legacy_rows.is_empty() {
        return Ok(());
    }

    struct PendingMount {
        parent_doc_id: String,
        anchor_person_id: String,
        sub_doc_id: String,
    }
    let mut pending_mounts: Vec<PendingMount> = Vec::new();

    for (id, proband_id, name, created_at, layout_data, layout_type, anchor_person_id) in legacy_rows {
        let doc_kind = if layout_type == "subtree" { "subtree" } else { "master" };
        let root_id = if doc_kind == "subtree" {
            anchor_person_id.clone().unwrap_or_else(|| proband_id.clone())
        } else {
            proband_id.clone()
        };

        let root_exists: bool = conn
            .query_row("SELECT count(*) FROM individuals WHERE id = ?1", [&root_id], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            > 0;
        if !root_exists {
            continue;
        }

        let parsed: serde_json::Value = serde_json::from_str(&layout_data).unwrap_or_else(|_| serde_json::json!({}));

        let card_config_json = parsed
            .get("cardConfig")
            .map(|v| serde_json::to_string(v).unwrap_or_else(|_| "{}".to_string()))
            .unwrap_or_else(|| "{}".to_string());

        let mut bg_asset_id: Option<String> = None;
        let bg_config_val = parsed.get("backgroundConfig").cloned();
        let bg_config_json = bg_config_val
            .as_ref()
            .and_then(|v| serde_json::to_string(v).ok());

        if let Some(bg_data_url) = parsed.get("backgroundImageData").and_then(|v| v.as_str()) {
            if !bg_data_url.trim().is_empty() {
                let fname = bg_config_val
                    .as_ref()
                    .and_then(|v| v.get("fileName"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("background.png");
                let w = bg_config_val
                    .as_ref()
                    .and_then(|v| v.get("naturalWidth"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let h = bg_config_val
                    .as_ref()
                    .and_then(|v| v.get("naturalHeight"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                if let Ok(meta) = store_media_asset_from_data_url(conn, fname, bg_data_url, w, h) {
                    bg_asset_id = Some(meta.id);
                }
            }
        }

        let _ = conn.execute(
            "INSERT OR IGNORE INTO design_documents (
                id, name, root_person_id, document_kind, growth_direction, lineage_policy,
                routing_style, enable_line_bridges, card_density_profile, card_config_json,
                bg_asset_id, bg_config_json, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, 'bottom_up', 'patrilinear', 'orthogonal_bus', 1, 'standard', ?5, ?6, ?7, ?8, ?8)",
            params![id, name, root_id, doc_kind, card_config_json, bg_asset_id, bg_config_json, created_at],
        );

        if let Some(groups) = parsed.get("siblingGroups").and_then(|v| v.as_array()) {
            for g in groups {
                let g_id = g.get("id").and_then(|v| v.as_str()).unwrap_or("");
                if g_id.is_empty() {
                    continue;
                }
                let is_hidden = g.get("isHidden").and_then(|v| v.as_bool()).unwrap_or(false);
                let parent_id = g.get("parentId").and_then(|v| v.as_str()).map(|s| s.to_string());
                let level = g.get("level").and_then(|v| v.as_i64()).map(|n| n as i32);
                let members: Vec<String> = g
                    .get("memberIds")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|x| x.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default();

                if is_hidden {
                    for mid in &members {
                        let p_ok = conn
                            .query_row("SELECT count(*) FROM individuals WHERE id = ?1", [mid], |r| r.get::<_, i64>(0))
                            .unwrap_or(0)
                            > 0;
                        if p_ok {
                            let _ = conn.execute(
                                "INSERT OR IGNORE INTO design_person_rules (document_id, person_id, is_hidden, custom_group_key, level_offset, split_children_by_marriage)
                                 VALUES (?1, ?2, 1, ?3, 0, 0)",
                                params![id, mid, g_id],
                            );
                        }
                    }
                }

                let rel_dx = g
                    .get("manualDeltaX")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                let valid_parent = parent_id.filter(|pid| {
                    conn.query_row("SELECT count(*) FROM individuals WHERE id = ?1", [pid], |r| r.get::<_, i64>(0))
                        .unwrap_or(0)
                        > 0
                });
                let members_json = serde_json::to_string(&members).ok();
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO design_group_rules (document_id, group_key, anchor_parent_id, max_columns_per_row, relative_delta_x, custom_member_ids_json, level_override)
                     VALUES (?1, ?2, ?3, NULL, ?4, ?5, ?6)",
                    params![id, g_id, valid_parent, rel_dx, members_json, level],
                );
            }
        }

        if let Some(refs) = parsed.get("subLayoutReferences").and_then(|v| v.as_array()) {
            for r in refs {
                if let (Some(sub_id), Some(anchor)) = (
                    r.get("layoutId").and_then(|v| v.as_str()),
                    r.get("anchorPersonId").and_then(|v| v.as_str()),
                ) {
                    pending_mounts.push(PendingMount {
                        parent_doc_id: id.clone(),
                        anchor_person_id: anchor.to_string(),
                        sub_doc_id: sub_id.to_string(),
                    });
                }
            }
        }
    }

    for pm in pending_mounts {
        let sub_exists = conn
            .query_row("SELECT count(*) FROM design_documents WHERE id = ?1", [&pm.sub_doc_id], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            > 0;
        let anchor_exists = conn
            .query_row("SELECT count(*) FROM individuals WHERE id = ?1", [&pm.anchor_person_id], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            > 0;
        if sub_exists && anchor_exists && pm.parent_doc_id != pm.sub_doc_id {
            let _ = conn.execute(
                "INSERT OR IGNORE INTO design_subtree_mounts (parent_document_id, anchor_person_id, sub_document_id, display_mode, relative_delta_x)
                 VALUES (?1, ?2, ?3, 'inline', 0.0)",
                params![pm.parent_doc_id, pm.anchor_person_id, pm.sub_doc_id],
            );
        }
    }

    Ok(())
}

/// Aktualisiert Design-Referenzen während eines 2-Phasen-ID-Tauschs (wenn PRAGMA foreign_keys = OFF aktiv ist).
pub fn rename_person_design_references(
    conn: &Connection,
    from_id: &str,
    to_id: &str,
) -> Result<(), String> {
    let queries = [
        "UPDATE design_documents SET root_person_id = ?1 WHERE root_person_id = ?2",
        "UPDATE design_person_rules SET person_id = ?1 WHERE person_id = ?2",
        "UPDATE design_person_rules SET implex_active_parent_id = ?1 WHERE implex_active_parent_id = ?2",
        "UPDATE design_group_rules SET anchor_parent_id = ?1 WHERE anchor_parent_id = ?2",
        "UPDATE design_subtree_mounts SET anchor_person_id = ?1 WHERE anchor_person_id = ?2",
        "UPDATE design_edge_waypoints SET parent_person_id = ?1 WHERE parent_person_id = ?2",
    ];
    for sql in queries {
        conn.execute(sql, params![to_id, from_id])
            .map_err(|e| e.to_string())?;
    }
    let _ = conn.execute(
        "UPDATE OR IGNORE design_ai_token_map SET real_id = ?1 WHERE entity_kind = 'person' AND real_id = ?2",
        params![to_id, from_id],
    );
    let _ = conn.execute(
        "UPDATE OR IGNORE mcp_token_map SET real_id = ?1 WHERE entity_kind = 'person' AND real_id = ?2",
        params![to_id, from_id],
    );
    Ok(())
}

/// Überträgt Design-Regeln bei einer Personen-Zusammenführung (`merge_persons_internal`) von `source_id` auf `target_id`.
pub fn reconcile_design_on_person_merge(
    tx: &Transaction,
    target_id: &str,
    source_id: &str,
) -> Result<(), String> {
    tx.execute(
        "UPDATE design_documents SET root_person_id = ?1 WHERE root_person_id = ?2",
        params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE design_person_rules
         SET needs_review = 1,
             review_reason = COALESCE(review_reason, 'gedcom_merge')
         WHERE person_id = ?1
           AND EXISTS (
               SELECT 1 FROM design_person_rules src
               WHERE src.document_id = design_person_rules.document_id
                 AND src.person_id = ?2
                 AND src.needs_review = 1
           )",
        params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE OR IGNORE design_person_rules SET person_id = ?1 WHERE person_id = ?2",
        params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM design_person_rules WHERE person_id = ?1", [source_id])
        .map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE design_person_rules SET implex_active_parent_id = ?1 WHERE implex_active_parent_id = ?2",
        params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE design_group_rules SET anchor_parent_id = ?1 WHERE anchor_parent_id = ?2",
        params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE OR IGNORE design_subtree_mounts SET anchor_person_id = ?1 WHERE anchor_person_id = ?2",
        params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM design_subtree_mounts WHERE anchor_person_id = ?1", [source_id])
        .map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE design_edge_waypoints SET parent_person_id = ?1 WHERE parent_person_id = ?2",
        params![target_id, source_id],
    )
    .map_err(|e| e.to_string())?;

    let _ = tx.execute(
        "UPDATE OR IGNORE design_ai_token_map SET real_id = ?1 WHERE entity_kind = 'person' AND real_id = ?2",
        params![target_id, source_id],
    );
    let _ = tx.execute(
        "DELETE FROM design_ai_token_map WHERE entity_kind = 'person' AND real_id = ?1",
        [source_id],
    );
    let _ = tx.execute(
        "UPDATE OR IGNORE mcp_token_map SET real_id = ?1 WHERE entity_kind = 'person' AND real_id = ?2",
        params![target_id, source_id],
    );
    let _ = tx.execute(
        "DELETE FROM mcp_token_map WHERE entity_kind = 'person' AND real_id = ?1",
        [source_id],
    );

    Ok(())
}

/// Exportiert die gesamte aktive SQLite-Datenbank (inkl. Personen, Design-Dokumente & Media-Assets)
/// als Passwort-verschlüsseltes AES-256-GCM Archiv (`.lgproj`).
pub fn export_encrypted_project(
    conn: &Connection,
    target_path: &Path,
    password: &str,
) -> Result<(), String> {
    if password.len() < 4 {
        return Err("Das Passwort muss mindestens 4 Zeichen lang sein.".to_string());
    }

    let temp_db = std::env::temp_dir().join(format!("lg_export_{}.db", uuid::Uuid::new_v4().simple()));
    if temp_db.exists() {
        let _ = fs::remove_file(&temp_db);
    }
    let temp_str = temp_db.to_string_lossy().to_string();

    conn.execute("VACUUM INTO ?1", [&temp_str])
        .map_err(|e| format!("Datenbank-Snapshot fehlgeschlagen: {}", e))?;

    // Lokale KI-Pseudonym-Zuordnungen und MCP-Audit-Logs verlassen niemals die eigene Datenbank
    {
        let tmp_conn = Connection::open(&temp_db)
            .map_err(|e| format!("Snapshot-Bereinigung fehlgeschlagen: {}", e))?;
        let mut cleared_any = false;
        for table in [
            "design_ai_token_map",
            "mcp_token_map",
            "mcp_audit_log",
            "ai_staging_proposals",
        ] {
            let exists: bool = tmp_conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
                    [table],
                    |r| r.get(0),
                )
                .unwrap_or(false);
            if exists {
                let deleted = tmp_conn
                    .execute(&format!("DELETE FROM {}", table), [])
                    .map_err(|e| format!("Bereinigung von {} fehlgeschlagen: {}", table, e))?;
                if deleted > 0 {
                    cleared_any = true;
                }
            }
        }
        if cleared_any {
            tmp_conn
                .execute("VACUUM", [])
                .map_err(|e| format!("Snapshot-VACUUM fehlgeschlagen: {}", e))?;
        }
    }

    let db_bytes = fs::read(&temp_db).map_err(|e| format!("Lesen des Snapshots fehlgeschlagen: {}", e))?;
    let _ = fs::remove_file(&temp_db);

    let salt: [u8; 16] = rand::random();
    let nonce_bytes: [u8; 12] = rand::random();

    let key = pbkdf2_hmac_array::<Sha256, 32>(password.as_bytes(), &salt, PBKDF2_ITERS);

    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| format!("AES-Init fehlgeschlagen: {}", e))?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, db_bytes.as_ref())
        .map_err(|e| format!("Verschlüsselung fehlgeschlagen: {}", e))?;

    let mut out = Vec::with_capacity(8 + 16 + 12 + ciphertext.len());
    out.extend_from_slice(LGPROJ_MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);

    fs::write(target_path, &out).map_err(|e| format!("Schreiben von '{}' fehlgeschlagen: {}", target_path.display(), e))?;
    Ok(())
}

/// Entschlüsselt eine `.lgproj`-Projektdatei, validiert die SQLite-Integrität und installiert sie als neuen Stammbaum.
pub fn decrypt_project_to_temp_db(source_path: &Path, password: &str) -> Result<Vec<u8>, String> {
    let raw = fs::read(source_path)
        .map_err(|e| format!("Lesen von '{}' fehlgeschlagen: {}", source_path.display(), e))?;

    if raw.len() < 8 + 16 + 12 + 16 || &raw[0..8] != LGPROJ_MAGIC {
        return Err("Ungültiges oder beschädigtes .lgproj-Projektformat.".to_string());
    }

    let salt = &raw[8..24];
    let nonce_bytes = &raw[24..36];
    let ciphertext = &raw[36..];

    let key = pbkdf2_hmac_array::<Sha256, 32>(password.as_bytes(), salt, PBKDF2_ITERS);

    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| format!("AES-Init fehlgeschlagen: {}", e))?;
    let nonce = Nonce::from_slice(nonce_bytes);
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "Entschlüsselung fehlgeschlagen: Falsches Passwort oder beschädigte Datei.".to_string())?;

    if plaintext.len() < 16 || &plaintext[0..16] != b"SQLite format 3\0" {
        return Err("Entschlüsselte Datei ist keine gültige SQLite-Datenbank.".to_string());
    }

    Ok(plaintext)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed_v2_database_with_data() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;
            CREATE TABLE individuals (
                id TEXT PRIMARY KEY,
                xref_id TEXT NOT NULL,
                given_name TEXT,
                surname TEXT,
                sex TEXT,
                henry_code TEXT,
                generation INTEGER DEFAULT 0,
                json_data TEXT NOT NULL
            );
            CREATE TABLE design_documents (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                root_person_id TEXT NOT NULL,
                document_kind TEXT NOT NULL DEFAULT 'master',
                growth_direction TEXT NOT NULL DEFAULT 'bottom_up',
                lineage_policy TEXT NOT NULL DEFAULT 'patrilinear',
                routing_style TEXT NOT NULL DEFAULT 'orthogonal_bus',
                enable_line_bridges INTEGER NOT NULL DEFAULT 1,
                card_density_profile TEXT NOT NULL DEFAULT 'standard',
                card_config_json TEXT NOT NULL,
                bg_asset_id TEXT,
                bg_config_json TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE design_person_rules (
                document_id TEXT NOT NULL,
                person_id TEXT NOT NULL,
                is_hidden INTEGER NOT NULL DEFAULT 0,
                custom_group_key TEXT,
                level_offset INTEGER NOT NULL DEFAULT 0,
                implex_active_parent_id TEXT,
                split_children_by_marriage INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (document_id, person_id)
            );
            CREATE TABLE design_group_rules (
                document_id TEXT NOT NULL,
                group_key TEXT NOT NULL,
                anchor_parent_id TEXT,
                max_columns_per_row INTEGER,
                relative_delta_x REAL NOT NULL DEFAULT 0.0,
                dock_target_group_key TEXT,
                custom_member_ids_json TEXT,
                level_override INTEGER,
                PRIMARY KEY (document_id, group_key)
            );
            CREATE TABLE design_subtree_mounts (
                parent_document_id TEXT NOT NULL,
                anchor_person_id TEXT NOT NULL,
                sub_document_id TEXT NOT NULL,
                display_mode TEXT NOT NULL DEFAULT 'inline',
                relative_delta_x REAL NOT NULL DEFAULT 0.0,
                PRIMARY KEY (parent_document_id, anchor_person_id)
            );
            CREATE TABLE design_edge_waypoints (
                document_id TEXT NOT NULL,
                edge_key TEXT NOT NULL,
                parent_person_id TEXT NOT NULL,
                lane_offset_delta REAL NOT NULL DEFAULT 0.0,
                vertical_channel_delta_x REAL NOT NULL DEFAULT 0.0,
                PRIMARY KEY (document_id, edge_key)
            );

            INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
            VALUES ('I1', 'I1', 'Ahn', 'Weber', 'M', '{}'),
                   ('I2', 'I2', 'Kind', 'Weber', 'F', '{}');

            INSERT INTO design_documents (
                id, name, root_person_id, document_kind, growth_direction, lineage_policy,
                routing_style, enable_line_bridges, card_density_profile, card_config_json,
                created_at, updated_at
            ) VALUES (
                'doc1', 'Legacy v2 Baum', 'I1', 'master', 'bottom_up', 'patrilinear',
                'orthogonal_bus', 1, 'standard', '{\"showHenryId\":true,\"showBirthPlace\":true}',
                '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'
            );

            INSERT INTO design_group_rules (
                document_id, group_key, anchor_parent_id, relative_delta_x
            ) VALUES ('doc1', 'doc1::grp_I1', 'I1', 42.5);
            ",
        )
        .unwrap();
        conn
    }

    #[test]
    fn test_sqlite_migration_v2_to_v3_preserves_data_and_adds_columns() {
        let conn = seed_v2_database_with_data();
        crate::db::ensure_design_v3_schema(&conn).unwrap();
        // Idempotenz prüfen: zweiter Aufruf darf nicht fehlschlagen
        crate::db::ensure_design_v3_schema(&conn).unwrap();

        let doc = load_design_document(&conn, "doc1").unwrap();
        assert_eq!(doc.name, "Legacy v2 Baum");
        assert_eq!(doc.group_rules.len(), 1);
        assert!((doc.group_rules[0].layout_override.offset_x - 42.5).abs() < 1e-6);
        assert!(doc.target_zones.is_empty());
        assert_eq!(doc.placement_settings.layout_mode, "hierarchical_bands");
        assert!(doc.card_display_config.as_ref().unwrap().show_birth_place);
        assert!(doc.card_display_config.as_ref().unwrap().show_person_name);
    }

    #[test]
    fn test_card_display_config_and_target_zones_roundtrip() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
             VALUES ('I1', 'I1', 'Johann', 'Weber', 'M', '{}')",
            [],
        )
        .unwrap();

        let mut card_cfg = CardDisplayConfigDto::default();
        card_cfg.show_person_name = true;
        card_cfg.show_marriage_place = true;
        card_cfg.show_spouse_henry_id = false;
        card_cfg.show_occupation = true;

        let mut doc = DesignDocumentDto {
            id: "doc_v3".to_string(),
            name: "Design Studio v3".to_string(),
            root_person_id: "I1".to_string(),
            document_kind: "master".to_string(),
            growth_direction: "bottom_up".to_string(),
            lineage_policy: "patrilinear".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            enable_line_bridges: true,
            card_density_profile: "detail".to_string(),
            card_config_json: String::new(),
            card_display_config: Some(card_cfg.clone()),
            bg_asset_id: None,
            bg_config_json: None,
            placement_settings: PlacementSettingsDto {
                layout_mode: "shape_packed".to_string(),
                break_generation_levels: true,
                enable_force_relaxation: true,
                relaxation_iterations: 120,
                container_padding_px: 20.0,
                crossing_weight: 15.0,
                computed_world_scale: 1.45,
                scale_harmonization: CardScaleHarmonizationDto {
                    mode: "bounded_ratio".to_string(),
                    min_relative_scale: 0.85,
                    max_relative_scale: 1.0,
                    min_name_font_size_px: 9.5,
                    harmonize_card_profile: true,
                },
                ..Default::default()
            },
            known_person_ids: vec!["I1".to_string()],
            show_master_root_tree: true,
            target_zones: vec![
                DesignTargetZoneDto {
                    id: "z_poly".to_string(),
                    name: "Hauptkrone".to_string(),
                    sort_order: 0,
                    shape: TargetZoneShapeDto::Polygon {
                        points: vec![[0.1, 0.1], [0.9, 0.1], [0.5, 0.7]],
                    },
                    guide_axis: Some(vec![[0.5, 0.7], [0.5, 0.1]]),
                    allow_auto_rotation: true,
                    target_fill_ratio: 0.65,
                },
                DesignTargetZoneDto {
                    id: "z_svg".to_string(),
                    name: "ComfyUI Maske".to_string(),
                    sort_order: 1,
                    shape: TargetZoneShapeDto::SvgPath {
                        d: "M 0.2 0.2 L 0.8 0.2 L 0.8 0.6 Z".to_string(),
                        view_box: Some([0.0, 0.0, 1024.0, 1024.0]),
                    },
                    guide_axis: None,
                    allow_auto_rotation: false,
                    target_fill_ratio: 0.7,
                },
            ],
            created_at: String::new(),
            updated_at: String::new(),
            person_rules: Vec::new(),
            group_rules: Vec::new(),
            subtree_mounts: Vec::new(),
            edge_waypoints: Vec::new(),
        };

        save_design_document(&mut conn, doc.clone(), false).unwrap();

        // Einzel-CRUD: Sektor-Zone hinzufügen + CardDisplayConfig gezielt ändern
        upsert_design_target_zone(
            &mut conn,
            "doc_v3",
            DesignTargetZoneDto {
                id: "z_sector".to_string(),
                name: "Fächer".to_string(),
                sort_order: 2,
                shape: TargetZoneShapeDto::CircleSector {
                    cx: 0.5,
                    cy: 0.8,
                    inner_radius: 0.15,
                    outer_radius: 0.45,
                    start_angle_deg: -70.0,
                    end_angle_deg: 70.0,
                },
                guide_axis: None,
                allow_auto_rotation: true,
                target_fill_ratio: 0.6,
            },
        )
        .unwrap();

        card_cfg.show_marriage_place = false;
        card_cfg.show_spouse_henry_id = true;
        update_card_display_config(&mut conn, "doc_v3", card_cfg).unwrap();

        delete_design_target_zone(&mut conn, "doc_v3", "z_poly").unwrap();

        doc = load_design_document(&conn, "doc_v3").unwrap();
        assert_eq!(doc.target_zones.len(), 2);
        assert_eq!(doc.target_zones[0].id, "z_svg");
        assert_eq!(doc.target_zones[1].id, "z_sector");
        match &doc.target_zones[0].shape {
            TargetZoneShapeDto::SvgPath { d, view_box } => {
                assert!(d.contains("M 0.2 0.2"));
                assert_eq!(*view_box, Some([0.0, 0.0, 1024.0, 1024.0]));
            }
            _ => panic!("Erwartete SvgPath-Zone"),
        }
        let loaded_cfg = doc.card_display_config.unwrap();
        assert!(!loaded_cfg.show_marriage_place);
        assert!(loaded_cfg.show_spouse_henry_id);
        assert!(loaded_cfg.show_occupation);
        assert_eq!(doc.placement_settings.scale_harmonization.min_name_font_size_px, 9.5);
    }

    #[test]
    fn test_manual_override_pins_node_without_clearing_needs_review() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
            VALUES ('I1', 'I1', 'Vater', 'Weber', 'M', '{}'),
                   ('I2', 'I2', 'Kind', 'Weber', 'F', '{}');
            ",
        )
        .unwrap();

        let doc = DesignDocumentDto {
            id: "doc_review".to_string(),
            name: "Lebendes Dokument".to_string(),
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
            placement_settings: PlacementSettingsDto::default(),
            known_person_ids: vec!["I1".to_string()],
            show_master_root_tree: true,
            target_zones: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
            person_rules: vec![PersonDesignRuleDto {
                person_id: "I2".to_string(),
                is_hidden: false,
                custom_group_key: None,
                level_offset: 0,
                implex_active_parent_id: None,
                split_children_by_marriage: false,
                layout_override: LayoutOverrideDto::default(),
                needs_review: true,
                review_reason: Some("incremental_insert".to_string()),
                auto_placed_at: Some("2026-12-04T12:00:00Z".to_string()),
            }],
            group_rules: Vec::new(),
            subtree_mounts: Vec::new(),
            edge_waypoints: Vec::new(),
        };
        save_design_document(&mut conn, doc, false).unwrap();

        // 1. Manuelles Verschieben / Drehen pinnt automatisch, darf needs_review aber NICHT löschen!
        let mut rule = load_design_document(&conn, "doc_review")
            .unwrap()
            .person_rules
            .into_iter()
            .find(|r| r.person_id == "I2")
            .unwrap();
        apply_manual_person_override_delta(&mut rule, 25.0, -12.0, 15.0, 1.0);
        assert!(rule.layout_override.is_pinned);
        assert!(rule.needs_review);

        let updated_rule = upsert_person_layout_override(
            &mut conn,
            "doc_review",
            "I2",
            rule.layout_override.clone(),
            true,
        )
        .unwrap();
        assert!(updated_rule.layout_override.is_pinned);
        assert!(updated_rule.needs_review, "needs_review muss nach Verschiebung aktiv bleiben");
        assert_eq!(updated_rule.review_reason.as_deref(), Some("incremental_insert"));

        let composed = compose_transform(
            &Transform2DDto {
                x: 100.0,
                y: 200.0,
                rotation_deg: 170.0,
                scale: 1.0,
            },
            &updated_rule.layout_override,
        );
        assert!((composed.x - 125.0).abs() < 1e-6);
        assert!((composed.y - 188.0).abs() < 1e-6);
        assert!((composed.rotation_deg - (-175.0)).abs() < 1e-6);

        // 2. Erst explizites resolve_review_flag löscht needs_review, während Pin + Delta erhalten bleiben
        let count = resolve_review_flag(
            &mut conn,
            "doc_review",
            &["I2".to_string()],
            true,
            None,
        )
        .unwrap();
        assert_eq!(count, 1);

        let after_resolve = load_design_document(&conn, "doc_review").unwrap();
        assert!(after_resolve.known_person_ids.contains(&"I2".to_string()));
        let final_rule = after_resolve
            .person_rules
            .into_iter()
            .find(|r| r.person_id == "I2")
            .unwrap();
        assert!(!final_rule.needs_review);
        assert_eq!(final_rule.review_reason, None);
        assert!(final_rule.layout_override.is_pinned);
        assert!((final_rule.layout_override.offset_x - 25.0).abs() < 1e-6);
        assert!((final_rule.layout_override.offset_y - (-12.0)).abs() < 1e-6);
        assert!((final_rule.layout_override.rotation_deg - 15.0).abs() < 1e-6);
    }

    #[test]
    fn test_subtree_mount_override_pins_container_and_preserves_member_needs_review() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
            VALUES ('I1', 'I1', 'Stamm', 'Weber', 'M', '{}'),
                   ('I2', 'I2', 'ZweigAnker', 'Weber', 'M', '{}'),
                   ('I3', 'I3', 'NeuKind', 'Weber', 'F', '{}');
            ",
        )
        .unwrap();

        let sub_doc = DesignDocumentDto {
            id: "sub_branch".to_string(),
            name: "Ast I2".to_string(),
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
            placement_settings: PlacementSettingsDto::default(),
            known_person_ids: vec!["I2".to_string()],
            show_master_root_tree: true,
            target_zones: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
            person_rules: vec![PersonDesignRuleDto {
                person_id: "I3".to_string(),
                is_hidden: false,
                custom_group_key: None,
                level_offset: 0,
                implex_active_parent_id: None,
                split_children_by_marriage: false,
                layout_override: LayoutOverrideDto::default(),
                needs_review: true,
                review_reason: Some("incremental_insert".to_string()),
                auto_placed_at: Some("2026-12-04T15:00:00Z".to_string()),
            }],
            group_rules: Vec::new(),
            subtree_mounts: Vec::new(),
            edge_waypoints: Vec::new(),
        };
        save_design_document(&mut conn, sub_doc, false).unwrap();

        let master_doc = DesignDocumentDto {
            id: "master_main".to_string(),
            name: "Master".to_string(),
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
            placement_settings: PlacementSettingsDto::default(),
            known_person_ids: vec!["I1".to_string(), "I2".to_string()],
            show_master_root_tree: true,
            target_zones: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
            person_rules: Vec::new(),
            group_rules: Vec::new(),
            subtree_mounts: vec![SubtreeMountRuleDto {
                anchor_person_id: "I2".to_string(),
                sub_document_id: "sub_branch".to_string(),
                display_mode: "inline".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: None,
                detach_from_level_bands: false,
                auto_transform: Transform2DDto::default(),
                layout_override: LayoutOverrideDto::default(),
            }],
            edge_waypoints: Vec::new(),
        };
        save_design_document(&mut conn, master_doc, false).unwrap();

        let updated_mount = upsert_subtree_mount_override(
            &mut conn,
            "master_main",
            "I2",
            LayoutOverrideDto {
                offset_x: 120.0,
                offset_y: -45.0,
                rotation_deg: -28.0,
                scale: 0.85,
                is_pinned: false,
            },
            Some("zone_left".to_string()),
            Some(true),
            true,
        )
        .unwrap();

        assert!(updated_mount.layout_override.is_pinned);
        assert!(updated_mount.detach_from_level_bands);
        assert_eq!(updated_mount.target_zone_id.as_deref(), Some("zone_left"));
        assert!((updated_mount.layout_override.offset_x - 120.0).abs() < 1e-6);
        assert!((updated_mount.layout_override.offset_y - (-45.0)).abs() < 1e-6);
        assert!((updated_mount.layout_override.rotation_deg - (-28.0)).abs() < 1e-6);
        assert!((updated_mount.layout_override.scale - 0.85).abs() < 1e-6);

        let reloaded_sub = load_design_document(&conn, "sub_branch").unwrap();
        let i3_rule = reloaded_sub
            .person_rules
            .iter()
            .find(|r| r.person_id == "I3")
            .unwrap();
        assert!(
            i3_rule.needs_review,
            "needs_review im Subbaum muss nach Container-Transformation erhalten bleiben"
        );
    }

    #[test]
    fn test_export_encrypted_project_clears_mcp_and_design_ai_tables() {
        let conn = crate::db::init_in_memory_database().unwrap();
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
            VALUES ('I1', 'I1', 'Anna', 'Weber', 'F', '{}'),
                   ('I2', 'I2', 'Bruno', 'Weber', 'M', '{}');

            INSERT INTO design_documents (
                id, name, root_person_id, document_kind, growth_direction, lineage_policy,
                routing_style, enable_line_bridges, card_density_profile, card_config_json,
                created_at, updated_at
            )
            VALUES (
                'doc_export', 'ExportTest', 'I1', 'master', 'bottom_up', 'patrilinear',
                'orthogonal_bus', 1, 'standard', '{}', '2026-12-19T00:00:00Z', '2026-12-19T00:00:00Z'
            );

            INSERT INTO design_ai_token_map (document_id, entity_kind, real_id, token_id, created_at)
            VALUES ('doc_export', 'person', 'I1', 'n1', '2026-12-19T00:00:00Z');

            INSERT INTO mcp_token_map (entity_kind, real_id, token_id, created_at)
            VALUES ('person', 'I1', 'p1', '2026-12-19T00:00:00Z'),
                   ('person', 'I2', 'p2', '2026-12-19T00:00:00Z');

            INSERT INTO mcp_audit_log (
                timestamp, client_profile_id, client_profile_name, tool_name, tier_used,
                records_returned, redacted_living_count, redacted_resn_count, status, detail
            )
            VALUES (
                '2026-12-19T00:00:00Z', 'prof_test', 'TestClient', 'tree_get_anonymized_overview',
                'tier1_anonymized_analytics', 1, 1, 0, 'ok', 'local audit entry'
            );

            INSERT INTO ai_staging_proposals (
                id, proposal_kind, client_profile_name, tier_used, provenance_flag,
                target_real_id, title, rationale, payload_json, status, created_at
            )
            VALUES (
                'prop_export_1', 'anomaly_fix', 'TestClient', 'tier2_pseudonymized_domain',
                'ai_draft', 'I1', 'Fix date', 'Test rationale', '{}', 'pending', '2026-12-19T00:00:00Z'
            );
            ",
        )
        .unwrap();

        let export_path =
            std::env::temp_dir().join(format!("lg_mcp_export_test_{}.lgproj", uuid::Uuid::new_v4().simple()));
        let decrypted_db_path =
            std::env::temp_dir().join(format!("lg_mcp_decrypt_test_{}.db", uuid::Uuid::new_v4().simple()));
        let password = format!("pw-{}", uuid::Uuid::new_v4());

        export_encrypted_project(&conn, &export_path, &password).unwrap();
        let decrypted_bytes = decrypt_project_to_temp_db(&export_path, &password).unwrap();
        fs::write(&decrypted_db_path, &decrypted_bytes).unwrap();

        let dec_conn = Connection::open(&decrypted_db_path).unwrap();
        for table in [
            "design_ai_token_map",
            "mcp_token_map",
            "mcp_audit_log",
            "ai_staging_proposals",
        ] {
            let count: i64 = dec_conn
                .query_row(&format!("SELECT COUNT(*) FROM {}", table), [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 0, "Exportierte .lgproj-DB darf keine Zeilen in {} enthalten", table);
        }
        let indi_count: i64 = dec_conn
            .query_row("SELECT COUNT(*) FROM individuals", [], |r| r.get(0))
            .unwrap();
        assert_eq!(indi_count, 2, "Stammdaten müssen im Export erhalten bleiben");

        drop(dec_conn);
        let _ = fs::remove_file(&export_path);
        let _ = fs::remove_file(&decrypted_db_path);
    }

    #[test]
    fn test_mcp_token_map_synced_on_rename_and_merge() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
            VALUES ('I1', 'I1', 'Target', 'Weber', 'M', '{}'),
                   ('I2', 'I2', 'Source', 'Weber', 'M', '{}'),
                   ('I3', 'I3', 'RenameMe', 'Weber', 'F', '{}');

            INSERT INTO mcp_token_map (entity_kind, real_id, token_id, created_at)
            VALUES ('person', 'I2', 'p1', '2026-12-19T00:00:00Z'),
                   ('person', 'I3', 'p2', '2026-12-19T00:00:00Z');
            ",
        )
        .unwrap();

        // Rename sync: I3 -> I3_NEW
        conn.execute_batch("PRAGMA foreign_keys = OFF;").unwrap();
        rename_person_design_references(&conn, "I3", "I3_NEW").unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        let renamed_tok: String = conn
            .query_row(
                "SELECT token_id FROM mcp_token_map WHERE entity_kind = 'person' AND real_id = 'I3_NEW'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(renamed_tok, "p2");

        // Merge sync: I2 -> I1 (I1 hat noch kein Token -> übernimmt p1, I2 entfernt)
        let tx = conn.transaction().unwrap();
        reconcile_design_on_person_merge(&tx, "I1", "I2").unwrap();
        tx.commit().unwrap();

        let merged_tok: String = conn
            .query_row(
                "SELECT token_id FROM mcp_token_map WHERE entity_kind = 'person' AND real_id = 'I1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(merged_tok, "p1");
        let old_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM mcp_token_map WHERE entity_kind = 'person' AND real_id = 'I2'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(old_count, 0);
    }

    #[test]
    fn test_tafel_composer_detached_panel_and_master_root_toggle_roundtrip() {
        let mut conn = seed_v2_database_with_data();
        crate::db::ensure_design_v3_schema(&conn).unwrap();
        conn.execute_batch(
            "INSERT OR IGNORE INTO individuals (id, xref_id, given_name, surname, sex, json_data)
             VALUES ('I1', 'I1', 'Ahnherr', 'Test', 'M', '{}'),
                    ('I2', 'I2', 'Zweig', 'Test', 'F', '{}');",
        )
        .unwrap();

        let sub_doc = DesignDocumentDto {
            id: "sub_panel_1".to_string(),
            name: "Nordzweig".to_string(),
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
            placement_settings: PlacementSettingsDto::default(),
            known_person_ids: vec!["I2".to_string()],
            show_master_root_tree: true,
            target_zones: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
            person_rules: Vec::new(),
            group_rules: Vec::new(),
            subtree_mounts: Vec::new(),
            edge_waypoints: Vec::new(),
        };
        save_design_document(&mut conn, sub_doc, false).unwrap();

        let mut ps = PlacementSettingsDto::default();
        ps.show_panel_qr_codes = true;
        ps.panel_qr_base_url = Some("https://lineagegraph-viewer.web.app/treffen/".to_string());

        let master_doc = DesignDocumentDto {
            id: "master_tafel".to_string(),
            name: "Wandposter 2026".to_string(),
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
            placement_settings: ps,
            known_person_ids: vec!["I1".to_string(), "I2".to_string()],
            show_master_root_tree: false,
            target_zones: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
            person_rules: Vec::new(),
            group_rules: Vec::new(),
            subtree_mounts: vec![SubtreeMountRuleDto {
                anchor_person_id: "I2".to_string(),
                sub_document_id: "sub_panel_1".to_string(),
                display_mode: "detached_panel".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: None,
                detach_from_level_bands: true,
                auto_transform: Transform2DDto::default(),
                layout_override: LayoutOverrideDto::default(),
            }],
            edge_waypoints: Vec::new(),
        };
        save_design_document(&mut conn, master_doc, false).unwrap();

        let loaded = load_design_document(&conn, "master_tafel").unwrap();
        assert!(!loaded.show_master_root_tree);
        assert!(loaded.placement_settings.show_panel_qr_codes);
        assert_eq!(
            loaded.placement_settings.panel_qr_base_url.as_deref(),
            Some("https://lineagegraph-viewer.web.app/treffen/")
        );
        assert_eq!(loaded.subtree_mounts.len(), 1);
        assert_eq!(loaded.subtree_mounts[0].display_mode, "detached_panel");

        // Legacy JSON without show_master_root_tree must default to true
        let legacy_json = serde_json::json!({
            "id": "legacy",
            "name": "Legacy",
            "root_person_id": "I1",
            "document_kind": "master",
            "growth_direction": "bottom_up",
            "lineage_policy": "patrilinear",
            "routing_style": "orthogonal_bus",
            "enable_line_bridges": true,
            "card_density_profile": "standard",
            "card_config_json": "{}",
            "bg_asset_id": null,
            "bg_config_json": null,
            "created_at": "",
            "updated_at": "",
            "person_rules": [],
            "group_rules": [],
            "subtree_mounts": [],
            "edge_waypoints": []
        });
        let legacy: DesignDocumentDto = serde_json::from_value(legacy_json).unwrap();
        assert!(legacy.show_master_root_tree);
        assert!(!legacy.placement_settings.show_panel_qr_codes);
    }
}
