use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::design_repo::{
    self, DesignDocumentDto, DesignTargetZoneDto, DesignTreeBundleDto, EdgeWaypointRuleDto,
    GroupDesignRuleDto, LayoutOverrideDto, PersonDesignRuleDto, TargetZoneShapeDto, Transform2DDto,
};

pub const LGAI_FORMAT_V1: &str = "lineagegraph-ai-layout-v1";

// ============================================================================
// Datenvertrag v1: .lgai.json (strikte Allowlist, camelCase)
// ============================================================================

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AiPrivacyMode {
    ZeroPii,
    LocalFull,
}

impl Default for AiPrivacyMode {
    fn default() -> Self {
        AiPrivacyMode::ZeroPii
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiCanvasSpec {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub growth_direction: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiPlacementRules {
    pub strict_outer_shape_containment: bool,
    pub upright_cards_only: bool,
    pub prevent_card_overlaps: bool,
    pub min_card_gap_px: f64,
    pub minimize_edge_bridges: bool,
    pub compact_parent_child_distance: bool,
    pub respect_pinned_elements: bool,
    pub allowed_subtree_scale_range: [f64; 2],
    #[serde(default)]
    pub treat_subtrees_as_rigid_blocks: bool,
}

impl Default for AiPlacementRules {
    fn default() -> Self {
        Self {
            strict_outer_shape_containment: true,
            upright_cards_only: true,
            prevent_card_overlaps: true,
            min_card_gap_px: 10.0,
            minimize_edge_bridges: true,
            compact_parent_child_distance: true,
            respect_pinned_elements: true,
            allowed_subtree_scale_range: [0.75, 1.15],
            treat_subtrees_as_rigid_blocks: false,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiOuterShape {
    pub id: String,
    #[serde(default)]
    pub assigned_subtree_ids: Vec<String>,
    #[serde(default = "default_fill_ratio")]
    pub target_fill_ratio: f64,
    pub shape: TargetZoneShapeDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_name: Option<String>,
}

fn default_fill_ratio() -> f64 {
    0.68
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiSubtreeSpec {
    pub id: String,
    pub anchor_node_id: String,
    #[serde(default)]
    pub parent_subtree_id: Option<String>,
    pub display_mode: String,
    pub node_count: usize,
    pub generation_span: usize,
    pub is_pinned: bool,
    #[serde(default)]
    pub current_zone_id: Option<String>,
    pub current_scale: f64,
    #[serde(default)]
    pub current_x: f64,
    #[serde(default)]
    pub current_y: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_box: Option<AiBox2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pivot: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiBox2D {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiGroupSpec {
    pub id: String,
    pub owner_subtree_id: String,
    #[serde(default)]
    pub anchor_parent_node_id: Option<String>,
    pub level: i32,
    pub member_node_ids: Vec<String>,
    #[serde(default)]
    pub max_columns_per_row: Option<i32>,
    pub is_pinned: bool,
    #[serde(default)]
    pub current_zone_id: Option<String>,
    pub current_box: AiBox2D,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiNodePos {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiNodeSpec {
    pub id: String,
    pub group_id: String,
    pub owner_subtree_id: String,
    pub level: i32,
    pub sibling_order: usize,
    pub w: f64,
    pub h: f64,
    pub is_capsule: bool,
    pub is_pinned: bool,
    pub current_pos: AiNodePos,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_label: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiEdgeSpec {
    pub id: String,
    pub from_node_id: String,
    pub to_group_id: String,
    pub is_pinned: bool,
    #[serde(default)]
    pub current_waypoints: Vec<[f64; 2]>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiSubtreePlacement {
    pub id: String,
    #[serde(default)]
    pub target_zone_id: Option<String>,
    pub x: f64,
    pub y: f64,
    #[serde(default = "default_one")]
    pub scale: f64,
    #[serde(default)]
    pub rotation_deg: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiGroupPlacement {
    pub id: String,
    #[serde(default)]
    pub target_zone_id: Option<String>,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub max_columns_per_row: Option<i32>,
    #[serde(default = "default_true")]
    pub detach_from_level_band: bool,
    #[serde(default = "default_one")]
    pub scale: f64,
    #[serde(default)]
    pub rotation_deg: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiNodePlacement {
    pub id: String,
    pub x: f64,
    pub y: f64,
    #[serde(default = "default_one")]
    pub scale: f64,
    #[serde(default)]
    pub rotation_deg: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiEdgeWaypointSolution {
    pub id: String,
    #[serde(default)]
    pub waypoints: Vec<[f64; 2]>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiBackgroundSolution {
    pub data_url: String,
    #[serde(default)]
    pub width: i32,
    #[serde(default)]
    pub height: i32,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "default_bg_scale")]
    pub scale: f64,
    #[serde(default = "default_bg_opacity")]
    pub opacity: f64,
}

fn default_one() -> f64 {
    1.0
}
fn default_true() -> bool {
    true
}
fn default_bg_scale() -> f64 {
    100.0
}
fn default_bg_opacity() -> f64 {
    45.0
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AiLayoutSolution {
    #[serde(default)]
    pub outer_shapes: Option<Vec<AiOuterShape>>,
    #[serde(default)]
    pub subtree_placements: Vec<AiSubtreePlacement>,
    #[serde(default)]
    pub group_placements: Vec<AiGroupPlacement>,
    #[serde(default)]
    pub node_placements: Vec<AiNodePlacement>,
    #[serde(default)]
    pub edge_waypoints: Vec<AiEdgeWaypointSolution>,
    #[serde(default)]
    pub background: Option<AiBackgroundSolution>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LgAiEnvelopeV1 {
    pub format: String,
    pub exported_at: String,
    pub document_token: String,
    pub privacy_mode: AiPrivacyMode,
    pub dimension_rounding_px: u32,
    pub canvas: AiCanvasSpec,
    pub rules: AiPlacementRules,
    pub outer_shapes: Vec<AiOuterShape>,
    pub subtrees: Vec<AiSubtreeSpec>,
    pub groups: Vec<AiGroupSpec>,
    pub nodes: Vec<AiNodeSpec>,
    pub edges: Vec<AiEdgeSpec>,
    pub solution: AiLayoutSolution,
}

// ============================================================================
// IPC Request- & Response-DTOs (Frontend <-> Rust)
// ============================================================================

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MeasuredSubtreeInput {
    pub sub_document_id: String,
    pub anchor_person_id: String,
    pub parent_document_id: String,
    pub display_mode: String,
    pub node_count: usize,
    pub generation_span: usize,
    pub is_pinned: bool,
    pub current_zone_id: Option<String>,
    pub current_scale: f64,
    pub current_x: f64,
    pub current_y: f64,
    #[serde(default)]
    pub local_x: f64,
    #[serde(default)]
    pub local_y: f64,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub height: f64,
    #[serde(default)]
    pub pivot_x: f64,
    #[serde(default)]
    pub pivot_y: f64,
    pub local_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MeasuredGroupInput {
    pub group_key: String,
    pub owner_document_id: String,
    pub anchor_parent_id: Option<String>,
    pub level: i32,
    pub member_ids: Vec<String>,
    pub max_columns_per_row: Option<i32>,
    pub is_pinned: bool,
    pub current_zone_id: Option<String>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MeasuredNodeInput {
    pub person_id: String,
    pub group_key: String,
    pub owner_document_id: String,
    pub level: i32,
    pub sibling_order: usize,
    pub width: f64,
    pub height: f64,
    pub is_capsule: bool,
    pub is_pinned: bool,
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    #[serde(default)]
    pub slot_local_x: f64,
    #[serde(default)]
    pub slot_local_y: f64,
    pub local_label: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MeasuredEdgeInput {
    pub edge_key: String,
    pub owner_document_id: String,
    pub parent_person_id: String,
    pub target_group_key: String,
    pub is_pinned: bool,
    #[serde(default)]
    pub current_waypoints: Vec<[f64; 2]>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BuildAiEnvelopeRequest {
    pub document_id: String,
    #[serde(default)]
    pub privacy_mode: AiPrivacyMode,
    #[serde(default = "default_rounding_px")]
    pub dimension_rounding_px: u32,
    pub canvas: AiCanvasSpec,
    #[serde(default)]
    pub rules: Option<AiPlacementRules>,
    pub subtrees: Vec<MeasuredSubtreeInput>,
    pub groups: Vec<MeasuredGroupInput>,
    pub nodes: Vec<MeasuredNodeInput>,
    pub edges: Vec<MeasuredEdgeInput>,
}

fn default_rounding_px() -> u32 {
    4
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AiImportRequest {
    pub document_id: String,
    pub envelope_json: String,
    #[serde(default)]
    pub current_nodes: Vec<MeasuredNodeInput>,
    #[serde(default)]
    pub current_groups: Vec<MeasuredGroupInput>,
    #[serde(default)]
    pub current_edges: Vec<MeasuredEdgeInput>,
    #[serde(default)]
    pub canvas: Option<AiCanvasSpec>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AiImportValidationReport {
    pub valid: bool,
    pub document_matched: bool,
    pub privacy_mode: AiPrivacyMode,
    pub outer_shapes_count: usize,
    pub applied_subtrees: usize,
    pub applied_groups: usize,
    pub applied_nodes: usize,
    pub applied_edges: usize,
    pub skipped_pinned_count: usize,
    #[serde(default)]
    pub skipped_rigid_subtree_items: usize,
    pub unknown_token_count: usize,
    pub new_unplaced_person_count: usize,
    pub overlap_count: usize,
    pub out_of_bounds_count: usize,
    pub estimated_edge_crossings: usize,
    pub has_background_image: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AiImportApplyResult {
    pub bundle: DesignTreeBundleDto,
    pub report: AiImportValidationReport,
}

// ============================================================================
// Token-Tresor (SQLite: design_ai_token_map)
// ============================================================================

fn prefix_for_kind(kind: &str) -> &'static str {
    match kind {
        "person" => "n",
        "group" => "g",
        "subtree" => "st",
        "zone" => "z",
        "edge" => "e",
        "doc" => "doc_",
        _ => "t",
    }
}

pub fn get_or_create_token(
    conn: &Connection,
    document_id: &str,
    entity_kind: &str,
    real_id: &str,
) -> Result<String, String> {
    if let Some(existing) = conn
        .query_row(
            "SELECT token_id FROM design_ai_token_map WHERE document_id = ?1 AND entity_kind = ?2 AND real_id = ?3",
            params![document_id, entity_kind, real_id],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
    {
        return Ok(existing);
    }

    let prefix = prefix_for_kind(entity_kind);
    let token_id = if entity_kind == "doc" {
        let short_hex = &uuid::Uuid::new_v4().simple().to_string()[..6];
        format!("{}{}", prefix, short_hex)
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT token_id FROM design_ai_token_map WHERE document_id = ?1 AND entity_kind = ?2",
            )
            .map_err(|e| e.to_string())?;
        let existing_tokens: Vec<String> = stmt
            .query_map(params![document_id, entity_kind], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        let mut max_num: u64 = 0;
        for tok in existing_tokens {
            if let Some(rest) = tok.strip_prefix(prefix) {
                if let Ok(num) = rest.parse::<u64>() {
                    if num > max_num {
                        max_num = num;
                    }
                }
            }
        }
        format!("{}{}", prefix, max_num + 1)
    };

    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO design_ai_token_map (document_id, entity_kind, real_id, token_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![document_id, entity_kind, real_id, token_id, now],
    )
    .map_err(|e| format!("Token-Zuordnung konnte nicht gespeichert werden: {}", e))?;

    Ok(token_id)
}

fn register_explicit_token(
    conn: &Connection,
    document_id: &str,
    entity_kind: &str,
    real_id: &str,
    token_id: &str,
) -> Result<(), String> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT OR IGNORE INTO design_ai_token_map (document_id, entity_kind, real_id, token_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![document_id, entity_kind, real_id, token_id, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_reverse_token_map(
    conn: &Connection,
    document_id: &str,
) -> Result<HashMap<(String, String), String>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT entity_kind, token_id, real_id FROM design_ai_token_map WHERE document_id = ?1",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([document_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    let mut map = HashMap::new();
    for row in rows {
        let (kind, tok, real) = row.map_err(|e| e.to_string())?;
        map.insert((kind, tok), real);
    }
    Ok(map)
}

pub fn reset_document_tokens(conn: &Connection, document_id: &str) -> Result<usize, String> {
    conn.execute(
        "DELETE FROM design_ai_token_map WHERE document_id = ?1",
        [document_id],
    )
    .map_err(|e| e.to_string())
}

fn round_dim(val: f64, grid: u32) -> f64 {
    if !val.is_finite() {
        return 0.0;
    }
    if grid <= 1 {
        return (val * 10.0).round() / 10.0;
    }
    let g = grid as f64;
    (val / g).ceil() * g
}

fn round_coord(val: f64) -> f64 {
    if !val.is_finite() {
        return 0.0;
    }
    (val * 100.0).round() / 100.0
}

// ============================================================================
// Allowlist-Export: build_design_ai_envelope
// ============================================================================

pub fn build_design_ai_envelope(
    conn: &Connection,
    req: &BuildAiEnvelopeRequest,
) -> Result<LgAiEnvelopeV1, String> {
    let bundle = design_repo::load_design_tree_bundle(conn, &req.document_id)?;
    let root_doc = &bundle.root_document;
    let is_local_full = req.privacy_mode == AiPrivacyMode::LocalFull;
    let grid = req.dimension_rounding_px;

    let doc_token = get_or_create_token(conn, &req.document_id, "doc", &req.document_id)?;
    let root_st_token = get_or_create_token(conn, &req.document_id, "subtree", &req.document_id)?;

    // Zonen-Tokens vergeben
    let mut zone_token_by_real: HashMap<String, String> = HashMap::new();
    for z in &root_doc.target_zones {
        let ztok = get_or_create_token(conn, &req.document_id, "zone", &z.id)?;
        zone_token_by_real.insert(z.id.clone(), ztok);
    }

    // Subtree-Tokens vergeben (inkl. Master als st1)
    let mut subtree_token_by_doc: HashMap<String, String> = HashMap::new();
    subtree_token_by_doc.insert(req.document_id.clone(), root_st_token.clone());
    for st in &req.subtrees {
        if !subtree_token_by_doc.contains_key(&st.sub_document_id) {
            let st_tok =
                get_or_create_token(conn, &req.document_id, "subtree", &st.sub_document_id)?;
            subtree_token_by_doc.insert(st.sub_document_id.clone(), st_tok);
        }
    }

    // Personen-Tokens vergeben
    let mut node_token_by_real: HashMap<String, String> = HashMap::new();
    for n in &req.nodes {
        if !node_token_by_real.contains_key(&n.person_id) {
            let ntok = get_or_create_token(conn, &req.document_id, "person", &n.person_id)?;
            node_token_by_real.insert(n.person_id.clone(), ntok);
        }
    }
    for st in &req.subtrees {
        if !node_token_by_real.contains_key(&st.anchor_person_id) {
            let ntok =
                get_or_create_token(conn, &req.document_id, "person", &st.anchor_person_id)?;
            node_token_by_real.insert(st.anchor_person_id.clone(), ntok);
        }
    }

    // Gruppen-Tokens vergeben
    let mut group_token_by_real: HashMap<String, String> = HashMap::new();
    for g in &req.groups {
        if !group_token_by_real.contains_key(&g.group_key) {
            let gtok = get_or_create_token(conn, &req.document_id, "group", &g.group_key)?;
            group_token_by_real.insert(g.group_key.clone(), gtok);
        }
    }

    // Kanten-Tokens vergeben
    let mut edge_token_by_real: HashMap<String, String> = HashMap::new();
    for e in &req.edges {
        if !edge_token_by_real.contains_key(&e.edge_key) {
            let etok = get_or_create_token(conn, &req.document_id, "edge", &e.edge_key)?;
            edge_token_by_real.insert(e.edge_key.clone(), etok);
        }
    }

    // Subtrees aufbauen (Master + eingebettete Teilbäume)
    let mut assigned_subtrees_by_zone: HashMap<String, Vec<String>> = HashMap::new();
    let mut subtrees_out: Vec<AiSubtreeSpec> = Vec::new();

    let master_node_count = req
        .nodes
        .iter()
        .filter(|n| n.owner_document_id == req.document_id)
        .count();
    let master_gen_span = {
        let lvls: Vec<i32> = req
            .nodes
            .iter()
            .filter(|n| n.owner_document_id == req.document_id)
            .map(|n| n.level)
            .collect();
        match (lvls.iter().min(), lvls.iter().max()) {
            (Some(mn), Some(mx)) => (mx - mn + 1).max(1) as usize,
            _ => 1,
        }
    };
    let root_anchor_tok = node_token_by_real
        .get(&root_doc.root_person_id)
        .cloned()
        .unwrap_or_else(|| {
            get_or_create_token(conn, &req.document_id, "person", &root_doc.root_person_id)
                .unwrap_or_else(|_| "n0".to_string())
        });

    subtrees_out.push(AiSubtreeSpec {
        id: root_st_token.clone(),
        anchor_node_id: root_anchor_tok,
        parent_subtree_id: None,
        display_mode: "master".to_string(),
        node_count: master_node_count.max(req.nodes.len()),
        generation_span: master_gen_span,
        is_pinned: false,
        current_zone_id: None,
        current_scale: 1.0,
        current_x: 0.0,
        current_y: 0.0,
        local_box: None,
        pivot: None,
        local_name: if is_local_full {
            Some(root_doc.name.clone())
        } else {
            None
        },
    });

    for st in &req.subtrees {
        let st_tok = subtree_token_by_doc[&st.sub_document_id].clone();
        let anchor_tok = node_token_by_real[&st.anchor_person_id].clone();
        let parent_st_tok = subtree_token_by_doc.get(&st.parent_document_id).cloned();
        let zone_tok = st
            .current_zone_id
            .as_ref()
            .and_then(|zid| zone_token_by_real.get(zid))
            .cloned();
        if let Some(ref zt) = zone_tok {
            assigned_subtrees_by_zone
                .entry(zt.clone())
                .or_default()
                .push(st_tok.clone());
        }
        let local_box = if st.width > 0.0 && st.height > 0.0 {
            Some(AiBox2D {
                x: round_coord(st.local_x),
                y: round_coord(st.local_y),
                w: round_dim(st.width, grid),
                h: round_dim(st.height, grid),
            })
        } else {
            None
        };
        let pivot = if st.width > 0.0 && st.height > 0.0 {
            Some([round_coord(st.pivot_x), round_coord(st.pivot_y)])
        } else {
            None
        };
        subtrees_out.push(AiSubtreeSpec {
            id: st_tok,
            anchor_node_id: anchor_tok,
            parent_subtree_id: parent_st_tok,
            display_mode: st.display_mode.clone(),
            node_count: st.node_count,
            generation_span: st.generation_span,
            is_pinned: st.is_pinned,
            current_zone_id: zone_tok,
            current_scale: round_coord(if st.current_scale > 0.0 {
                st.current_scale
            } else {
                1.0
            }),
            current_x: round_coord(st.current_x),
            current_y: round_coord(st.current_y),
            local_box,
            pivot,
            local_name: if is_local_full {
                st.local_name.clone()
            } else {
                None
            },
        });
    }

    // Außenformen (Zielzonen) – strikt ohne Klartext-Namen im Zero-PII-Modus
    let mut sorted_zones = root_doc.target_zones.clone();
    sorted_zones.sort_by_key(|z| z.sort_order);
    let outer_shapes_out: Vec<AiOuterShape> = sorted_zones
        .into_iter()
        .map(|z| {
            let ztok = zone_token_by_real[&z.id].clone();
            let assigned = assigned_subtrees_by_zone
                .get(&ztok)
                .cloned()
                .unwrap_or_default();
            AiOuterShape {
                id: ztok,
                assigned_subtree_ids: assigned,
                target_fill_ratio: round_coord(z.target_fill_ratio),
                shape: z.shape,
                local_name: if is_local_full { Some(z.name) } else { None },
            }
        })
        .collect();

    // Gruppen
    let groups_out: Vec<AiGroupSpec> = req
        .groups
        .iter()
        .map(|g| {
            let gtok = group_token_by_real[&g.group_key].clone();
            let owner_st = subtree_token_by_doc
                .get(&g.owner_document_id)
                .cloned()
                .unwrap_or_else(|| root_st_token.clone());
            let anchor_parent_tok = g
                .anchor_parent_id
                .as_ref()
                .and_then(|pid| node_token_by_real.get(pid))
                .cloned();
            let member_toks: Vec<String> = g
                .member_ids
                .iter()
                .filter_map(|pid| node_token_by_real.get(pid).cloned())
                .collect();
            let ztok = g
                .current_zone_id
                .as_ref()
                .and_then(|zid| zone_token_by_real.get(zid))
                .cloned();
            AiGroupSpec {
                id: gtok,
                owner_subtree_id: owner_st,
                anchor_parent_node_id: anchor_parent_tok,
                level: g.level,
                member_node_ids: member_toks,
                max_columns_per_row: g.max_columns_per_row,
                is_pinned: g.is_pinned,
                current_zone_id: ztok,
                current_box: AiBox2D {
                    x: round_coord(g.x),
                    y: round_coord(g.y),
                    w: round_dim(g.width, grid),
                    h: round_dim(g.height, grid),
                },
            }
        })
        .collect();

    // Knoten (Kacheln)
    let nodes_out: Vec<AiNodeSpec> = req
        .nodes
        .iter()
        .map(|n| {
            let ntok = node_token_by_real[&n.person_id].clone();
            let gtok = group_token_by_real
                .get(&n.group_key)
                .cloned()
                .unwrap_or_else(|| "g0".to_string());
            let owner_st = subtree_token_by_doc
                .get(&n.owner_document_id)
                .cloned()
                .unwrap_or_else(|| root_st_token.clone());
            AiNodeSpec {
                id: ntok,
                group_id: gtok,
                owner_subtree_id: owner_st,
                level: n.level,
                sibling_order: n.sibling_order,
                w: round_dim(n.width, grid),
                h: round_dim(n.height, grid),
                is_capsule: n.is_capsule,
                is_pinned: n.is_pinned,
                current_pos: AiNodePos {
                    x: round_coord(n.x),
                    y: round_coord(n.y),
                    scale: round_coord(if n.scale > 0.0 { n.scale } else { 1.0 }),
                },
                local_label: if is_local_full {
                    n.local_label.clone()
                } else {
                    None
                },
            }
        })
        .collect();

    // Kanten
    let edges_out: Vec<AiEdgeSpec> = req
        .edges
        .iter()
        .filter_map(|e| {
            let etok = edge_token_by_real.get(&e.edge_key)?.clone();
            let from_tok = node_token_by_real.get(&e.parent_person_id)?.clone();
            let to_grp_tok = group_token_by_real.get(&e.target_group_key)?.clone();
            let wps: Vec<[f64; 2]> = e
                .current_waypoints
                .iter()
                .filter(|p| p[0].is_finite() && p[1].is_finite())
                .map(|p| [round_coord(p[0]), round_coord(p[1])])
                .collect();
            Some(AiEdgeSpec {
                id: etok,
                from_node_id: from_tok,
                to_group_id: to_grp_tok,
                is_pinned: e.is_pinned,
                current_waypoints: wps,
            })
        })
        .collect();

    let mut rules = req.rules.clone().unwrap_or_default();
    let harm = &root_doc.placement_settings.scale_harmonization;
    if req.rules.is_none() {
        rules.allowed_subtree_scale_range = [
            harm.min_relative_scale.clamp(0.4, 1.0),
            harm.max_relative_scale.clamp(1.0, 1.8),
        ];
    }

    Ok(LgAiEnvelopeV1 {
        format: LGAI_FORMAT_V1.to_string(),
        exported_at: Utc::now().to_rfc3339(),
        document_token: doc_token,
        privacy_mode: req.privacy_mode.clone(),
        dimension_rounding_px: grid,
        canvas: AiCanvasSpec {
            x: round_coord(req.canvas.x),
            y: round_coord(req.canvas.y),
            width: round_coord(req.canvas.width.max(100.0)),
            height: round_coord(req.canvas.height.max(100.0)),
            growth_direction: req.canvas.growth_direction.clone(),
        },
        rules,
        outer_shapes: outer_shapes_out,
        subtrees: subtrees_out,
        groups: groups_out,
        nodes: nodes_out,
        edges: edges_out,
        solution: AiLayoutSolution::default(),
    })
}

// ============================================================================
// Geometrie-Hilfsfunktionen für Validierung (AABB, Point-in-Polygon, Crossings)
// ============================================================================

fn discretize_shape_to_world_polygon(
    shape: &TargetZoneShapeDto,
    canvas: &AiCanvasSpec,
) -> Vec<[f64; 2]> {
    match shape {
        TargetZoneShapeDto::Polygon { points } => points
            .iter()
            .map(|[u, v]| [canvas.x + u * canvas.width, canvas.y + v * canvas.height])
            .collect(),
        TargetZoneShapeDto::CircleSector {
            cx,
            cy,
            inner_radius,
            outer_radius,
            start_angle_deg,
            end_angle_deg,
        } => {
            let wcx = canvas.x + cx * canvas.width;
            let wcy = canvas.y + cy * canvas.height;
            let base_dim = canvas.width.min(canvas.height);
            let r_out = (outer_radius * base_dim).max(2.0);
            let r_in = (inner_radius * base_dim).clamp(0.0, r_out - 1.0);
            let mut span = end_angle_deg - start_angle_deg;
            if !span.is_finite() {
                span = 360.0;
            }
            if span.abs() >= 359.5 {
                let steps = 48;
                return (0..steps)
                    .map(|i| {
                        let a = (i as f64 / steps as f64) * std::f64::consts::TAU;
                        [wcx + r_out * a.cos(), wcy + r_out * a.sin()]
                    })
                    .collect();
            }
            if span < 0.0 {
                span += 360.0;
            }
            let steps = 24usize;
            let mut pts = Vec::with_capacity(steps * 2 + 2);
            for i in 0..=steps {
                let deg = start_angle_deg + span * (i as f64 / steps as f64);
                let rad = deg.to_radians();
                pts.push([wcx + r_out * rad.cos(), wcy + r_out * rad.sin()]);
            }
            if r_in <= 0.5 {
                pts.push([wcx, wcy]);
            } else {
                for i in (0..=steps).rev() {
                    let deg = start_angle_deg + span * (i as f64 / steps as f64);
                    let rad = deg.to_radians();
                    pts.push([wcx + r_in * rad.cos(), wcy + r_in * rad.sin()]);
                }
            }
            pts
        }
        TargetZoneShapeDto::SvgPath { d, view_box } => {
            let raw = sample_svg_path_points(d);
            if raw.is_empty() {
                return Vec::new();
            }
            let (vx, vy, vw, vh) = match view_box {
                Some([x, y, w, h]) if *w > 0.0 && *h > 0.0 => (*x, *y, *w, *h),
                _ => (0.0, 0.0, 1.0, 1.0),
            };
            raw.into_iter()
                .map(|[px, py]| {
                    let u = (px - vx) / vw;
                    let v = (py - vy) / vh;
                    [canvas.x + u * canvas.width, canvas.y + v * canvas.height]
                })
                .collect()
        }
    }
}

fn sample_svg_path_points(d: &str) -> Vec<[f64; 2]> {
    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    for ch in d.chars() {
        if ch.is_ascii_alphabetic() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            tokens.push(ch.to_string());
        } else if ch == ',' || ch.is_whitespace() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
        } else if ch == '-' && !current.is_empty() && !current.ends_with('e') && !current.ends_with('E')
        {
            tokens.push(std::mem::take(&mut current));
            current.push(ch);
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }

    let mut pts: Vec<[f64; 2]> = Vec::new();
    let mut i = 0usize;
    let mut cmd = ' ';
    let mut cx = 0.0f64;
    let mut cy = 0.0f64;
    let mut sx = 0.0f64;
    let mut sy = 0.0f64;

    let parse_f = |toks: &[String], idx: &mut usize| -> Option<f64> {
        if *idx >= toks.len() {
            return None;
        }
        let v = toks[*idx].parse::<f64>().ok()?;
        *idx += 1;
        Some(v)
    };

    while i < tokens.len() {
        if tokens[i].len() == 1 && tokens[i].chars().next().unwrap().is_ascii_alphabetic() {
            cmd = tokens[i].chars().next().unwrap();
            i += 1;
        }
        match cmd {
            'M' | 'm' => {
                if let (Some(x), Some(y)) = (parse_f(&tokens, &mut i), parse_f(&tokens, &mut i)) {
                    if cmd == 'm' {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    sx = cx;
                    sy = cy;
                    pts.push([cx, cy]);
                    cmd = if cmd == 'm' { 'l' } else { 'L' };
                } else {
                    break;
                }
            }
            'L' | 'l' => {
                if let (Some(x), Some(y)) = (parse_f(&tokens, &mut i), parse_f(&tokens, &mut i)) {
                    if cmd == 'l' {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    pts.push([cx, cy]);
                } else {
                    break;
                }
            }
            'H' | 'h' => {
                if let Some(x) = parse_f(&tokens, &mut i) {
                    cx = if cmd == 'h' { cx + x } else { x };
                    pts.push([cx, cy]);
                } else {
                    break;
                }
            }
            'V' | 'v' => {
                if let Some(y) = parse_f(&tokens, &mut i) {
                    cy = if cmd == 'v' { cy + y } else { y };
                    pts.push([cx, cy]);
                } else {
                    break;
                }
            }
            'C' | 'c' => {
                let coords = (
                    parse_f(&tokens, &mut i),
                    parse_f(&tokens, &mut i),
                    parse_f(&tokens, &mut i),
                    parse_f(&tokens, &mut i),
                    parse_f(&tokens, &mut i),
                    parse_f(&tokens, &mut i),
                );
                if let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x3), Some(y3)) = coords {
                    let (ax1, ay1, ax2, ay2, ax3, ay3) = if cmd == 'c' {
                        (cx + x1, cy + y1, cx + x2, cy + y2, cx + x3, cy + y3)
                    } else {
                        (x1, y1, x2, y2, x3, y3)
                    };
                    let steps = 8;
                    for s in 1..=steps {
                        let t = s as f64 / steps as f64;
                        let mt = 1.0 - t;
                        let px = mt * mt * mt * cx
                            + 3.0 * mt * mt * t * ax1
                            + 3.0 * mt * t * t * ax2
                            + t * t * t * ax3;
                        let py = mt * mt * mt * cy
                            + 3.0 * mt * mt * t * ay1
                            + 3.0 * mt * t * t * ay2
                            + t * t * t * ay3;
                        pts.push([px, py]);
                    }
                    cx = ax3;
                    cy = ay3;
                } else {
                    break;
                }
            }
            'Q' | 'q' => {
                let coords = (
                    parse_f(&tokens, &mut i),
                    parse_f(&tokens, &mut i),
                    parse_f(&tokens, &mut i),
                    parse_f(&tokens, &mut i),
                );
                if let (Some(x1), Some(y1), Some(x2), Some(y2)) = coords {
                    let (ax1, ay1, ax2, ay2) = if cmd == 'q' {
                        (cx + x1, cy + y1, cx + x2, cy + y2)
                    } else {
                        (x1, y1, x2, y2)
                    };
                    let steps = 6;
                    for s in 1..=steps {
                        let t = s as f64 / steps as f64;
                        let mt = 1.0 - t;
                        let px = mt * mt * cx + 2.0 * mt * t * ax1 + t * t * ax2;
                        let py = mt * mt * cy + 2.0 * mt * t * ay1 + t * t * ay2;
                        pts.push([px, py]);
                    }
                    cx = ax2;
                    cy = ay2;
                } else {
                    break;
                }
            }
            'Z' | 'z' => {
                cx = sx;
                cy = sy;
                cmd = ' ';
            }
            _ => {
                i += 1;
            }
        }
    }
    pts
}

fn point_in_polygon(px: f64, py: f64, poly: &[[f64; 2]]) -> bool {
    if poly.len() < 3 {
        return true;
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let xi = poly[i][0];
        let yi = poly[i][1];
        let xj = poly[j][0];
        let yj = poly[j][1];
        let intersect = ((yi > py) != (yj > py))
            && (px < (xj - xi) * (py - yi) / ((yj - yi) + 1e-12) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn rect_inside_polygon(x: f64, y: f64, w: f64, h: f64, poly: &[[f64; 2]]) -> bool {
    let eps = 0.5;
    let corners = [
        [x + eps, y + eps],
        [x + w - eps, y + eps],
        [x + w - eps, y + h - eps],
        [x + eps, y + h - eps],
    ];
    corners.iter().all(|c| point_in_polygon(c[0], c[1], poly))
}

fn segments_strictly_cross(a1: [f64; 2], a2: [f64; 2], b1: [f64; 2], b2: [f64; 2]) -> bool {
    let close = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() < 1.0 && (p[1] - q[1]).abs() < 1.0;
    if close(a1, b1) || close(a1, b2) || close(a2, b1) || close(a2, b2) {
        return false;
    }
    let orient = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let o1 = orient(a1, a2, b1);
    let o2 = orient(a1, a2, b2);
    let o3 = orient(b1, b2, a1);
    let o4 = orient(b1, b2, a2);
    (o1 * o2 < -1e-6) && (o3 * o4 < -1e-6)
}

fn is_safe_image_data_url(url: &str) -> bool {
    let t = url.trim();
    t.starts_with("data:image/png;base64,")
        || t.starts_with("data:image/jpeg;base64,")
        || t.starts_with("data:image/webp;base64,")
        || t.starts_with("data:image/svg+xml;")
}

// ============================================================================
// Validierung & Re-Hydration (Preview & Apply)
// ============================================================================

struct ValidatedImportPlan {
    envelope: LgAiEnvelopeV1,
    report: AiImportValidationReport,
    reverse_tokens: HashMap<(String, String), String>,
    new_unplaced_person_ids: Vec<String>,
}

fn validate_ai_import_internal(
    conn: &Connection,
    req: &AiImportRequest,
    bundle: &DesignTreeBundleDto,
) -> Result<ValidatedImportPlan, String> {
    let envelope: LgAiEnvelopeV1 = serde_json::from_str(&req.envelope_json)
        .map_err(|e| format!("Ungültiges .lgai.json-Format: {}", e))?;

    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    if envelope.format != LGAI_FORMAT_V1 {
        errors.push(format!(
            "Unbekanntes Schema '{}' (erwartet '{}').",
            envelope.format, LGAI_FORMAT_V1
        ));
    }

    let reverse_tokens = load_reverse_token_map(conn, &req.document_id)?;
    let expected_doc_id = reverse_tokens
        .get(&("doc".to_string(), envelope.document_token.clone()))
        .cloned();
    let document_matched = expected_doc_id.as_deref() == Some(req.document_id.as_str());
    if !document_matched {
        errors.push(format!(
            "Das Paket gehört nicht zum aktiven Dokument (Token '{}'). Bitte das zugehörige Design-Dokument öffnen.",
            envelope.document_token
        ));
    }

    let root_doc = &bundle.root_document;

    // Pinned-Sets aus aktuellem Bundle sammeln
    let mut pinned_persons: HashSet<String> = HashSet::new();
    let mut pinned_groups: HashSet<String> = HashSet::new();
    let mut pinned_subtrees: HashSet<String> = HashSet::new();
    let mut pinned_edges: HashSet<String> = HashSet::new();

    let all_docs: Vec<&DesignDocumentDto> = std::iter::once(root_doc)
        .chain(bundle.sub_documents.values())
        .collect();
    for doc in &all_docs {
        for pr in &doc.person_rules {
            if pr.layout_override.is_pinned {
                pinned_persons.insert(pr.person_id.clone());
            }
        }
        for gr in &doc.group_rules {
            if gr.layout_override.is_pinned {
                pinned_groups.insert(gr.group_key.clone());
            }
        }
        for sm in &doc.subtree_mounts {
            if sm.layout_override.is_pinned {
                pinned_subtrees.insert(sm.sub_document_id.clone());
            }
        }
        for ew in &doc.edge_waypoints {
            if ew.is_pinned {
                pinned_edges.insert(ew.edge_key.clone());
            }
        }
    }

    let effective_outer_shapes = envelope
        .solution
        .outer_shapes
        .clone()
        .unwrap_or_else(|| envelope.outer_shapes.clone());

    let mut applied_subtrees = 0usize;
    let mut applied_groups = 0usize;
    let mut applied_nodes = 0usize;
    let mut applied_edges = 0usize;
    let mut skipped_pinned_count = 0usize;
    let mut skipped_rigid_subtree_items = 0usize;
    let mut unknown_token_count = 0usize;

    let rigid_subtrees = envelope.rules.treat_subtrees_as_rigid_blocks;

    // Owner-Dokument-Lookup für Rigid-Subtree-Schutz
    let mut group_owner_by_real: HashMap<String, String> = HashMap::new();
    for cg in &req.current_groups {
        group_owner_by_real.insert(cg.group_key.clone(), cg.owner_document_id.clone());
    }
    for g in &envelope.groups {
        if let (Some(real_gk), Some(real_doc)) = (
            reverse_tokens.get(&("group".to_string(), g.id.clone())),
            reverse_tokens.get(&("subtree".to_string(), g.owner_subtree_id.clone())),
        ) {
            group_owner_by_real
                .entry(real_gk.clone())
                .or_insert_with(|| real_doc.clone());
        }
    }

    let mut node_owner_by_real: HashMap<String, String> = HashMap::new();
    for cn in &req.current_nodes {
        node_owner_by_real.insert(cn.person_id.clone(), cn.owner_document_id.clone());
    }
    for n in &envelope.nodes {
        if let (Some(real_pid), Some(real_doc)) = (
            reverse_tokens.get(&("person".to_string(), n.id.clone())),
            reverse_tokens.get(&("subtree".to_string(), n.owner_subtree_id.clone())),
        ) {
            node_owner_by_real
                .entry(real_pid.clone())
                .or_insert_with(|| real_doc.clone());
        }
    }

    let mut edge_owner_by_real: HashMap<String, String> = HashMap::new();
    for ce in &req.current_edges {
        edge_owner_by_real.insert(ce.edge_key.clone(), ce.owner_document_id.clone());
    }
    for e in &envelope.edges {
        if let Some(real_ek) = reverse_tokens.get(&("edge".to_string(), e.id.clone())) {
            if !edge_owner_by_real.contains_key(real_ek) {
                if let Some(real_gk) = reverse_tokens.get(&("group".to_string(), e.to_group_id.clone())) {
                    if let Some(owner) = group_owner_by_real.get(real_gk) {
                        edge_owner_by_real.insert(real_ek.clone(), owner.clone());
                    }
                }
            }
        }
    }

    // Subtree-Platzierungen prüfen
    let mut subtree_placement_by_tok: HashMap<String, &AiSubtreePlacement> = HashMap::new();
    for sp in &envelope.solution.subtree_placements {
        if !sp.x.is_finite() || !sp.y.is_finite() || !sp.scale.is_finite() {
            errors.push(format!("Ungültige Koordinaten bei Subtree '{}'.", sp.id));
            continue;
        }
        match reverse_tokens.get(&("subtree".to_string(), sp.id.clone())) {
            Some(real_sub_id) => {
                if pinned_subtrees.contains(real_sub_id) && envelope.rules.respect_pinned_elements {
                    skipped_pinned_count += 1;
                } else {
                    applied_subtrees += 1;
                    subtree_placement_by_tok.insert(sp.id.clone(), sp);
                }
            }
            None => unknown_token_count += 1,
        }
    }

    // Gruppen-Platzierungen prüfen
    let mut placed_group_pos_by_tok: HashMap<String, (f64, f64, Option<String>)> = HashMap::new();
    for gp in &envelope.solution.group_placements {
        if !gp.x.is_finite() || !gp.y.is_finite() || !gp.scale.is_finite() {
            errors.push(format!("Ungültige Koordinaten bei Gruppe '{}'.", gp.id));
            continue;
        }
        if envelope.rules.upright_cards_only && gp.rotation_deg.abs() > 0.01 {
            warnings.push(format!(
                "Gruppe '{}': Rotation ({:.1}°) wird gemäß 0°-Aufrecht-Regel ignoriert.",
                gp.id, gp.rotation_deg
            ));
        }
        match reverse_tokens.get(&("group".to_string(), gp.id.clone())) {
            Some(real_gk) => {
                let owner_doc_id = group_owner_by_real
                    .get(real_gk)
                    .map(|s| s.as_str())
                    .unwrap_or(req.document_id.as_str());
                if rigid_subtrees && owner_doc_id != req.document_id.as_str() {
                    skipped_rigid_subtree_items += 1;
                } else if pinned_groups.contains(real_gk) && envelope.rules.respect_pinned_elements {
                    skipped_pinned_count += 1;
                } else {
                    applied_groups += 1;
                    placed_group_pos_by_tok
                        .insert(gp.id.clone(), (gp.x, gp.y, gp.target_zone_id.clone()));
                }
            }
            None => unknown_token_count += 1,
        }
    }

    // Einzelkachel-Platzierungen prüfen
    let mut placed_node_pos_by_tok: HashMap<String, (f64, f64, f64)> = HashMap::new();
    for np in &envelope.solution.node_placements {
        if !np.x.is_finite() || !np.y.is_finite() || !np.scale.is_finite() {
            errors.push(format!("Ungültige Koordinaten bei Kachel '{}'.", np.id));
            continue;
        }
        if envelope.rules.upright_cards_only && np.rotation_deg.abs() > 0.01 {
            warnings.push(format!(
                "Kachel '{}': Rotation ({:.1}°) wird gemäß 0°-Aufrecht-Regel auf 0° gesetzt.",
                np.id, np.rotation_deg
            ));
        }
        match reverse_tokens.get(&("person".to_string(), np.id.clone())) {
            Some(real_pid) => {
                let owner_doc_id = node_owner_by_real
                    .get(real_pid)
                    .map(|s| s.as_str())
                    .unwrap_or(req.document_id.as_str());
                if rigid_subtrees && owner_doc_id != req.document_id.as_str() {
                    skipped_rigid_subtree_items += 1;
                } else if pinned_persons.contains(real_pid) && envelope.rules.respect_pinned_elements {
                    skipped_pinned_count += 1;
                } else {
                    applied_nodes += 1;
                    placed_node_pos_by_tok
                        .insert(np.id.clone(), (np.x, np.y, np.scale.clamp(0.1, 10.0)));
                }
            }
            None => unknown_token_count += 1,
        }
    }

    // Kanten-Waypoints prüfen
    let mut routed_polylines: Vec<Vec<[f64; 2]>> = Vec::new();
    for ew in &envelope.solution.edge_waypoints {
        let valid_pts = ew
            .waypoints
            .iter()
            .all(|p| p[0].is_finite() && p[1].is_finite());
        if !valid_pts {
            errors.push(format!("Ungültige Waypoints bei Kante '{}'.", ew.id));
            continue;
        }
        match reverse_tokens.get(&("edge".to_string(), ew.id.clone())) {
            Some(real_ek) => {
                let owner_doc_id = edge_owner_by_real
                    .get(real_ek)
                    .map(|s| s.as_str())
                    .unwrap_or(req.document_id.as_str());
                if rigid_subtrees && owner_doc_id != req.document_id.as_str() {
                    skipped_rigid_subtree_items += 1;
                } else if pinned_edges.contains(real_ek) && envelope.rules.respect_pinned_elements {
                    skipped_pinned_count += 1;
                } else {
                    applied_edges += 1;
                    if ew.waypoints.len() >= 2 {
                        routed_polylines.push(ew.waypoints.clone());
                    }
                }
            }
            None => unknown_token_count += 1,
        }
    }

    // Hintergrundbild prüfen
    let mut has_background_image = false;
    if let Some(ref bg) = envelope.solution.background {
        if is_safe_image_data_url(&bg.data_url) {
            has_background_image = true;
        } else {
            warnings.push(
                "Das im KI-Paket enthaltene Hintergrundbild hat keine zulässige Bild-Data-URL (PNG/JPEG/WebP/SVG) und wird ignoriert."
                    .to_string(),
            );
        }
    }

    // Neue, im Paket fehlende Personen identifizieren
    let envelope_real_person_ids: HashSet<String> = envelope
        .nodes
        .iter()
        .filter_map(|n| reverse_tokens.get(&("person".to_string(), n.id.clone())).cloned())
        .collect();
    let mut new_unplaced_person_ids: Vec<String> = Vec::new();
    if !req.current_nodes.is_empty() {
        for cn in &req.current_nodes {
            if !envelope_real_person_ids.contains(&cn.person_id) {
                new_unplaced_person_ids.push(cn.person_id.clone());
            }
        }
    } else {
        for pid in &root_doc.known_person_ids {
            if !envelope_real_person_ids.contains(pid) {
                new_unplaced_person_ids.push(pid.clone());
            }
        }
    }
    if !new_unplaced_person_ids.is_empty() {
        warnings.push(format!(
            "{} Person(en) wurden seit dem Export neu hinzugefügt und werden zur manuellen Prüfung markiert.",
            new_unplaced_person_ids.len()
        ));
    }

    // Geometrische Qualitätsprüfung (Überlappungen, Außenform-Treue, Kanten-Kreuzungen)
    let eval_canvas = req.canvas.as_ref().unwrap_or(&envelope.canvas);
    let zone_polys: HashMap<String, Vec<[f64; 2]>> = effective_outer_shapes
        .iter()
        .map(|z| (z.id.clone(), discretize_shape_to_world_polygon(&z.shape, eval_canvas)))
        .collect();
    let all_polys: Vec<&Vec<[f64; 2]>> = zone_polys.values().filter(|p| p.len() >= 3).collect();

    let group_by_tok: HashMap<String, &AiGroupSpec> =
        envelope.groups.iter().map(|g| (g.id.clone(), g)).collect();
    let subtree_zone_by_tok: HashMap<String, String> = envelope
        .solution
        .subtree_placements
        .iter()
        .filter_map(|s| s.target_zone_id.clone().map(|z| (s.id.clone(), z)))
        .collect();

    let subtree_spec_by_tok: HashMap<String, &AiSubtreeSpec> =
        envelope.subtrees.iter().map(|s| (s.id.clone(), s)).collect();

    // Effektive Kachel-Boxen berechnen (inkl. Rigid-Subtree-Transformation falls aktiv)
    let mut eval_boxes: Vec<(String, f64, f64, f64, f64, Option<String>)> = Vec::new();
    for node in &envelope.nodes {
        let (mut nx, mut ny, mut nscale) = if let Some(&(px, py, sc)) = placed_node_pos_by_tok.get(&node.id) {
            (px, py, sc)
        } else if let Some(&(gx, gy, _)) = placed_group_pos_by_tok.get(&node.group_id) {
            let orig_box = group_by_tok.get(&node.group_id).map(|g| &g.current_box);
            let rel_x = orig_box
                .map(|b| node.current_pos.x - b.x)
                .unwrap_or(0.0);
            let rel_y = orig_box
                .map(|b| node.current_pos.y - b.y)
                .unwrap_or(0.0);
            (gx + rel_x, gy + rel_y, node.current_pos.scale)
        } else {
            (
                node.current_pos.x,
                node.current_pos.y,
                node.current_pos.scale,
            )
        };

        if let Some(sp) = subtree_placement_by_tok.get(&node.owner_subtree_id) {
            let st_spec = subtree_spec_by_tok.get(&node.owner_subtree_id);
            let [piv_x, piv_y] = st_spec
                .and_then(|s| s.pivot)
                .unwrap_or([nx, ny]);
            let st_sc = sp.scale.clamp(0.1, 10.0);
            nx = piv_x + sp.x + (nx - piv_x) * st_sc;
            ny = piv_y + sp.y + (ny - piv_y) * st_sc;
            nscale *= st_sc;
        }

        let eff_zone = placed_group_pos_by_tok
            .get(&node.group_id)
            .and_then(|g| g.2.clone())
            .or_else(|| subtree_zone_by_tok.get(&node.owner_subtree_id).cloned())
            .or_else(|| group_by_tok.get(&node.group_id).and_then(|g| g.current_zone_id.clone()));

        eval_boxes.push((
            node.id.clone(),
            nx,
            ny,
            node.w * nscale.max(0.1),
            node.h * nscale.max(0.1),
            eff_zone,
        ));
    }

    let mut overlap_count = 0usize;
    for i in 0..eval_boxes.len() {
        let (_, x1, y1, w1, h1, _) = eval_boxes[i];
        for j in (i + 1)..eval_boxes.len() {
            let (_, x2, y2, w2, h2, _) = eval_boxes[j];
            let ox = (x1 + w1).min(x2 + w2) - x1.max(x2);
            let oy = (y1 + h1).min(y2 + h2) - y1.max(y2);
            if ox > 0.5 && oy > 0.5 {
                overlap_count += 1;
            }
        }
    }

    let mut out_of_bounds_count = 0usize;
    if !all_polys.is_empty() {
        for (_, x, y, w, h, z_opt) in &eval_boxes {
            let inside = if let Some(ztok) = z_opt {
                zone_polys
                    .get(ztok)
                    .map(|poly| rect_inside_polygon(*x, *y, *w, *h, poly))
                    .unwrap_or_else(|| all_polys.iter().any(|p| rect_inside_polygon(*x, *y, *w, *h, p)))
            } else {
                all_polys
                    .iter()
                    .any(|p| rect_inside_polygon(*x, *y, *w, *h, p))
            };
            if !inside {
                out_of_bounds_count += 1;
            }
        }
    }

    let mut estimated_edge_crossings = 0usize;
    for i in 0..routed_polylines.len() {
        let pi = &routed_polylines[i];
        for j in (i + 1)..routed_polylines.len() {
            let pj = &routed_polylines[j];
            'pair: for si in 0..pi.len().saturating_sub(1) {
                for sj in 0..pj.len().saturating_sub(1) {
                    if segments_strictly_cross(pi[si], pi[si + 1], pj[sj], pj[sj + 1]) {
                        estimated_edge_crossings += 1;
                        break 'pair;
                    }
                }
            }
        }
    }

    if overlap_count > 0 {
        warnings.push(format!(
            "{} Kachel-Überlappung(en) erkannt.",
            overlap_count
        ));
    }
    if out_of_bounds_count > 0 {
        warnings.push(format!(
            "{} Kachel(n) liegen ganz oder teilweise außerhalb der definierten Außenform(en).",
            out_of_bounds_count
        ));
    }
    if unknown_token_count > 0 {
        warnings.push(format!(
            "{} unbekannte Token-Referenz(en) wurden sicher übersprungen.",
            unknown_token_count
        ));
    }

    if skipped_rigid_subtree_items > 0 {
        warnings.push(format!(
            "{} interne Subtree-Einträge wurden gemäß Block-Schutz (treatSubtreesAsRigidBlocks) übersprungen; eingebettete Stämme blieben innen unverändert.",
            skipped_rigid_subtree_items
        ));
    }

    let report = AiImportValidationReport {
        valid: errors.is_empty(),
        document_matched,
        privacy_mode: envelope.privacy_mode.clone(),
        outer_shapes_count: effective_outer_shapes.len(),
        applied_subtrees,
        applied_groups,
        applied_nodes,
        applied_edges,
        skipped_pinned_count,
        skipped_rigid_subtree_items,
        unknown_token_count,
        new_unplaced_person_count: new_unplaced_person_ids.len(),
        overlap_count,
        out_of_bounds_count,
        estimated_edge_crossings,
        has_background_image,
        errors,
        warnings,
    };

    Ok(ValidatedImportPlan {
        envelope,
        report,
        reverse_tokens,
        new_unplaced_person_ids,
    })
}

pub fn preview_design_ai_import(
    conn: &Connection,
    req: &AiImportRequest,
) -> Result<AiImportValidationReport, String> {
    let bundle = design_repo::load_design_tree_bundle(conn, &req.document_id)?;
    let validated = validate_ai_import_internal(conn, req, &bundle)?;
    Ok(validated.report)
}

pub fn apply_design_ai_import(
    conn: &mut Connection,
    req: &AiImportRequest,
) -> Result<AiImportApplyResult, String> {
    let mut bundle = design_repo::load_design_tree_bundle(conn, &req.document_id)?;
    let validated = validate_ai_import_internal(conn, req, &bundle)?;
    if !validated.report.valid {
        return Err(validated.report.errors.join(" "));
    }

    let envelope = &validated.envelope;
    let reverse = &validated.reverse_tokens;
    let respect_pins = envelope.rules.respect_pinned_elements;
    let rigid_subtrees = envelope.rules.treat_subtrees_as_rigid_blocks;
    let now = Utc::now().to_rfc3339();

    // 1. Zielzonen / Außenformen re-hydrieren (bestehende updaten, neue von KI ergänzen)
    let mut real_zone_id_by_tok: HashMap<String, String> = HashMap::new();
    for (k, v) in reverse {
        if k.0 == "zone" {
            real_zone_id_by_tok.insert(k.1.clone(), v.clone());
        }
    }

    if let Some(ref ai_zones) = envelope.solution.outer_shapes {
        let existing_names: HashMap<String, String> = bundle
            .root_document
            .target_zones
            .iter()
            .map(|z| (z.id.clone(), z.name.clone()))
            .collect();
        let mut next_zones: Vec<DesignTargetZoneDto> = Vec::with_capacity(ai_zones.len());
        for (idx, az) in ai_zones.iter().enumerate() {
            let real_id = match real_zone_id_by_tok.get(&az.id) {
                Some(id) => id.clone(),
                None => {
                    let new_id = format!("zone_ai_{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
                    register_explicit_token(conn, &req.document_id, "zone", &new_id, &az.id)?;
                    real_zone_id_by_tok.insert(az.id.clone(), new_id.clone());
                    new_id
                }
            };
            let z_name = existing_names
                .get(&real_id)
                .cloned()
                .or_else(|| az.local_name.clone())
                .unwrap_or_else(|| format!("KI-Form {}", idx + 1));
            next_zones.push(DesignTargetZoneDto {
                id: real_id,
                name: z_name,
                sort_order: idx as i32,
                shape: az.shape.clone(),
                guide_axis: None,
                allow_auto_rotation: false,
                target_fill_ratio: az.target_fill_ratio.clamp(0.1, 0.98),
            });
        }
        bundle.root_document.target_zones = next_zones;
    }

    // 2. Hilfsmaps für Owner-Dokument-Auflösung
    let mut group_owner_by_real: HashMap<String, String> = HashMap::new();
    for cg in &req.current_groups {
        group_owner_by_real.insert(cg.group_key.clone(), cg.owner_document_id.clone());
    }
    for g in &envelope.groups {
        if let (Some(real_gk), Some(real_doc)) = (
            reverse.get(&("group".to_string(), g.id.clone())),
            reverse.get(&("subtree".to_string(), g.owner_subtree_id.clone())),
        ) {
            group_owner_by_real
                .entry(real_gk.clone())
                .or_insert_with(|| real_doc.clone());
        }
    }

    let mut node_meta_by_real: HashMap<String, &MeasuredNodeInput> = HashMap::new();
    for cn in &req.current_nodes {
        node_meta_by_real.insert(cn.person_id.clone(), cn);
    }

    let mut edge_meta_by_real: HashMap<String, &MeasuredEdgeInput> = HashMap::new();
    for ce in &req.current_edges {
        edge_meta_by_real.insert(ce.edge_key.clone(), ce);
    }

    let env_group_by_tok: HashMap<String, &AiGroupSpec> =
        envelope.groups.iter().map(|g| (g.id.clone(), g)).collect();
    let env_node_by_tok: HashMap<String, &AiNodeSpec> =
        envelope.nodes.iter().map(|n| (n.id.clone(), n)).collect();
    let env_edge_by_tok: HashMap<String, &AiEdgeSpec> =
        envelope.edges.iter().map(|e| (e.id.clone(), e)).collect();

    // 3. Subtree-Mount-Platzierungen anwenden
    for sp in &envelope.solution.subtree_placements {
        let Some(real_sub_id) = reverse.get(&("subtree".to_string(), sp.id.clone())) else {
            continue;
        };
        let resolved_zone = sp
            .target_zone_id
            .as_ref()
            .and_then(|zt| real_zone_id_by_tok.get(zt))
            .cloned();
        let target_scale = sp.scale.clamp(0.1, 10.0);
        let rot = if envelope.rules.upright_cards_only {
            0.0
        } else {
            design_repo::normalize_angle_deg(sp.rotation_deg)
        };

        let apply_mount = |doc: &mut DesignDocumentDto| {
            for sm in &mut doc.subtree_mounts {
                if &sm.sub_document_id == real_sub_id {
                    if sm.layout_override.is_pinned && respect_pins {
                        return;
                    }
                    sm.target_zone_id = resolved_zone.clone();
                    sm.detach_from_level_bands = true;
                    sm.auto_transform = Transform2DDto {
                        x: sp.x,
                        y: sp.y,
                        rotation_deg: rot,
                        scale: target_scale,
                    };
                    sm.layout_override.offset_x = 0.0;
                    sm.layout_override.offset_y = 0.0;
                    sm.layout_override.rotation_deg = 0.0;
                    sm.layout_override.scale = 1.0;
                }
            }
        };
        apply_mount(&mut bundle.root_document);
        for sub in bundle.sub_documents.values_mut() {
            apply_mount(sub);
        }
    }

    // 4. Gruppen-Platzierungen anwenden & effektive Gruppen-Anker merken
    let mut final_group_pos_by_real: HashMap<String, (f64, f64)> = HashMap::new();
    for cg in &req.current_groups {
        final_group_pos_by_real.insert(cg.group_key.clone(), (cg.x, cg.y));
    }

    let mut dirty_doc_ids: HashSet<String> = HashSet::new();
    dirty_doc_ids.insert(bundle.root_document.id.clone());

    for gp in &envelope.solution.group_placements {
        let Some(real_gk) = reverse.get(&("group".to_string(), gp.id.clone())) else {
            continue;
        };
        let owner_doc_id = group_owner_by_real
            .get(real_gk)
            .cloned()
            .unwrap_or_else(|| bundle.root_document.id.clone());
        if rigid_subtrees && owner_doc_id != bundle.root_document.id {
            continue;
        }
        let doc = if owner_doc_id == bundle.root_document.id {
            &mut bundle.root_document
        } else if let Some(sub) = bundle.sub_documents.get_mut(&owner_doc_id) {
            sub
        } else {
            &mut bundle.root_document
        };
        dirty_doc_ids.insert(doc.id.clone());

        let resolved_zone = gp
            .target_zone_id
            .as_ref()
            .and_then(|zt| real_zone_id_by_tok.get(zt))
            .cloned();
        let rot = if envelope.rules.upright_cards_only {
            0.0
        } else {
            design_repo::normalize_angle_deg(gp.rotation_deg)
        };
        let tf = Transform2DDto {
            x: gp.x,
            y: gp.y,
            rotation_deg: rot,
            scale: gp.scale.clamp(0.1, 10.0),
        };

        let anchor_parent_real = env_group_by_tok
            .get(&gp.id)
            .and_then(|g| g.anchor_parent_node_id.as_ref())
            .and_then(|ntok| reverse.get(&("person".to_string(), ntok.clone())))
            .cloned();

        if let Some(existing) = doc.group_rules.iter_mut().find(|r| &r.group_key == real_gk) {
            if existing.layout_override.is_pinned && respect_pins {
                continue;
            }
            existing.detach_from_level_band = gp.detach_from_level_band;
            existing.target_zone_id = resolved_zone;
            existing.auto_transform = Some(tf);
            if gp.max_columns_per_row.is_some() {
                existing.max_columns_per_row = gp.max_columns_per_row;
            }
            existing.relative_delta_x = 0.0;
            existing.layout_override.offset_x = 0.0;
            existing.layout_override.offset_y = 0.0;
            existing.layout_override.rotation_deg = 0.0;
            existing.layout_override.scale = 1.0;
        } else {
            doc.group_rules.push(GroupDesignRuleDto {
                group_key: real_gk.clone(),
                anchor_parent_id: anchor_parent_real,
                max_columns_per_row: gp.max_columns_per_row,
                relative_delta_x: 0.0,
                dock_target_group_key: None,
                custom_member_ids: None,
                level_override: None,
                detach_from_level_band: gp.detach_from_level_band,
                target_zone_id: resolved_zone,
                auto_transform: Some(tf),
                layout_override: LayoutOverrideDto::default(),
            });
        }
        final_group_pos_by_real.insert(real_gk.clone(), (gp.x, gp.y));
    }

    // 5. Einzelkachel-Platzierungen anwenden (Umrechnung Weltkoordinate -> Gruppen-Slot-Offset)
    for np in &envelope.solution.node_placements {
        let Some(real_pid) = reverse.get(&("person".to_string(), np.id.clone())) else {
            continue;
        };
        let env_node = env_node_by_tok.get(&np.id);
        let real_gk = node_meta_by_real
            .get(real_pid)
            .map(|m| m.group_key.clone())
            .or_else(|| {
                env_node
                    .and_then(|n| reverse.get(&("group".to_string(), n.group_id.clone())))
                    .cloned()
            });
        let owner_doc_id = node_meta_by_real
            .get(real_pid)
            .map(|m| m.owner_document_id.clone())
            .or_else(|| {
                env_node
                    .and_then(|n| reverse.get(&("subtree".to_string(), n.owner_subtree_id.clone())))
                    .cloned()
            })
            .unwrap_or_else(|| bundle.root_document.id.clone());
        if rigid_subtrees && owner_doc_id != bundle.root_document.id {
            continue;
        }

        let (grp_x, grp_y) = real_gk
            .as_ref()
            .and_then(|gk| final_group_pos_by_real.get(gk).copied())
            .unwrap_or((0.0, 0.0));
        let (slot_lx, slot_ly) = node_meta_by_real
            .get(real_pid)
            .map(|m| (m.slot_local_x, m.slot_local_y))
            .unwrap_or_else(|| {
                if let Some(en) = env_node {
                    if let Some(eg) = env_group_by_tok.get(&en.group_id) {
                        return (
                            en.current_pos.x - eg.current_box.x,
                            en.current_pos.y - eg.current_box.y,
                        );
                    }
                }
                (0.0, 0.0)
            });

        let offset_x = np.x - (grp_x + slot_lx);
        let offset_y = np.y - (grp_y + slot_ly);
        let scale = np.scale.clamp(0.1, 10.0);
        let rot = if envelope.rules.upright_cards_only {
            0.0
        } else {
            design_repo::normalize_angle_deg(np.rotation_deg)
        };

        let doc = if owner_doc_id == bundle.root_document.id {
            &mut bundle.root_document
        } else if let Some(sub) = bundle.sub_documents.get_mut(&owner_doc_id) {
            sub
        } else {
            &mut bundle.root_document
        };
        dirty_doc_ids.insert(doc.id.clone());

        if let Some(existing) = doc.person_rules.iter_mut().find(|r| &r.person_id == real_pid) {
            if existing.layout_override.is_pinned && respect_pins {
                continue;
            }
            existing.layout_override.offset_x = offset_x;
            existing.layout_override.offset_y = offset_y;
            existing.layout_override.rotation_deg = rot;
            existing.layout_override.scale = scale;
            existing.auto_placed_at = Some(now.clone());
        } else {
            doc.person_rules.push(PersonDesignRuleDto {
                person_id: real_pid.clone(),
                is_hidden: false,
                custom_group_key: None,
                level_offset: 0,
                implex_active_parent_id: None,
                split_children_by_marriage: false,
                layout_override: LayoutOverrideDto {
                    offset_x,
                    offset_y,
                    rotation_deg: rot,
                    scale,
                    is_pinned: false,
                },
                needs_review: false,
                review_reason: None,
                auto_placed_at: Some(now.clone()),
            });
        }
    }

    // 6. Kanten-Waypoints re-hydrieren
    for ew in &envelope.solution.edge_waypoints {
        let Some(real_ek) = reverse.get(&("edge".to_string(), ew.id.clone())) else {
            continue;
        };
        let parent_pid = edge_meta_by_real
            .get(real_ek)
            .map(|e| e.parent_person_id.clone())
            .or_else(|| {
                env_edge_by_tok
                    .get(&ew.id)
                    .and_then(|e| reverse.get(&("person".to_string(), e.from_node_id.clone())))
                    .cloned()
            });
        let Some(real_parent_pid) = parent_pid else {
            continue;
        };
        let owner_doc_id = edge_meta_by_real
            .get(real_ek)
            .map(|e| e.owner_document_id.clone())
            .or_else(|| {
                env_edge_by_tok
                    .get(&ew.id)
                    .and_then(|e| reverse.get(&("group".to_string(), e.to_group_id.clone())))
                    .and_then(|gk| group_owner_by_real.get(gk))
                    .cloned()
            })
            .unwrap_or_else(|| bundle.root_document.id.clone());
        if rigid_subtrees && owner_doc_id != bundle.root_document.id {
            continue;
        }
        let doc = if owner_doc_id == bundle.root_document.id {
            &mut bundle.root_document
        } else if let Some(sub) = bundle.sub_documents.get_mut(&owner_doc_id) {
            sub
        } else {
            &mut bundle.root_document
        };
        dirty_doc_ids.insert(doc.id.clone());

        if let Some(existing) = doc.edge_waypoints.iter_mut().find(|w| &w.edge_key == real_ek) {
            if existing.is_pinned && respect_pins {
                continue;
            }
            existing.custom_waypoints = ew.waypoints.clone();
        } else {
            doc.edge_waypoints.push(EdgeWaypointRuleDto {
                edge_key: real_ek.clone(),
                parent_person_id: real_parent_pid,
                lane_offset_delta: 0.0,
                vertical_channel_delta_x: 0.0,
                bus_offset_delta: 0.0,
                custom_waypoints: ew.waypoints.clone(),
                is_pinned: false,
            });
        }
    }

    // 7. Neu hinzugekommene, im KI-Paket noch nicht platzierte Personen zur Prüfung markieren
    for new_pid in &validated.new_unplaced_person_ids {
        if let Some(existing) = bundle
            .root_document
            .person_rules
            .iter_mut()
            .find(|r| &r.person_id == new_pid)
        {
            existing.needs_review = true;
            if existing.review_reason.is_none() {
                existing.review_reason = Some("incremental_insert".to_string());
            }
        } else {
            bundle.root_document.person_rules.push(PersonDesignRuleDto {
                person_id: new_pid.clone(),
                is_hidden: false,
                custom_group_key: None,
                level_offset: 0,
                implex_active_parent_id: None,
                split_children_by_marriage: false,
                layout_override: LayoutOverrideDto::default(),
                needs_review: true,
                review_reason: Some("incremental_insert".to_string()),
                auto_placed_at: None,
            });
        }
    }

    // 8. Optionales Hintergrundbild aus KI-Paket in media_assets übernehmen
    if let Some(ref bg) = envelope.solution.background {
        if is_safe_image_data_url(&bg.data_url) {
            let w = if bg.width > 0 {
                bg.width
            } else {
                envelope.canvas.width.round() as i32
            };
            let h = if bg.height > 0 {
                bg.height
            } else {
                envelope.canvas.height.round() as i32
            };
            let meta = design_repo::store_media_asset_from_data_url(
                conn,
                "ai_background.png",
                &bg.data_url,
                w,
                h,
            )?;
            bundle.root_document.bg_asset_id = Some(meta.id.clone());
            let bg_cfg = serde_json::json!({
                "visible": true,
                "scale": bg.scale.clamp(1.0, 500.0),
                "opacity": bg.opacity.clamp(0.0, 100.0),
                "x": bg.x,
                "y": bg.y,
                "naturalWidth": w,
                "naturalHeight": h,
                "fileName": meta.file_name,
                "lockAspectRatio": true,
                "locked": true
            });
            bundle.root_document.bg_config_json = Some(bg_cfg.to_string());
        }
    }

    // 9. PlacementSettings für freie 2D-Kontur-Positionierung aktivieren (unabhängig vom internen Solver)
    bundle.root_document.placement_settings.layout_mode = "shape_packed".to_string();
    bundle.root_document.placement_settings.break_generation_levels = true;
    bundle.root_document.placement_settings.enable_force_relaxation = false;

    // 10. Änderungen persistent in SQLite speichern & aktualisiertes Bundle laden
    design_repo::save_design_document(conn, bundle.root_document.clone(), true)?;
    for doc_id in &dirty_doc_ids {
        if doc_id != &bundle.root_document.id {
            if let Some(sub) = bundle.sub_documents.get(doc_id) {
                design_repo::save_design_document(conn, sub.clone(), true)?;
            }
        }
    }

    let fresh_bundle = design_repo::load_design_tree_bundle(conn, &req.document_id)?;
    Ok(AiImportApplyResult {
        bundle: fresh_bundle,
        report: validated.report,
    })
}

// ============================================================================
// Automatisierte Tests (Zero-PII-Garantie, Token-Stabilität, Re-Hydration)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use std::fs;

    fn seed_test_db() -> (Connection, String) {
        let dir = std::env::temp_dir().join(format!("lg_ai_test_{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("test_ai.db");
        let mut conn = db::init_database(&db_path).unwrap();

        // Personen mit sprechenden XREFs und klaren PII-Canaries
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, death_date, death_place, json_data)
             VALUES (?1, ?1, 'MaximilianCanary', 'GeheimNachname', 'M', '12.03.1888', 'MusterstadtCanary', '01.01.1960', 'SterbeortCanary', '{}')",
            ["I_SecretSurname_1888"],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, json_data)
             VALUES (?1, ?1, 'ClaraCanary', 'GeheimNachname', 'F', '04.05.1915', 'GeburtsortZwei', '{}')",
            ["I_ClaraSecret_1915"],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, birth_place, json_data)
             VALUES (?1, ?1, 'LukasNeu', 'GeheimNachname', 'M', '09.09.1945', 'NeuerOrt', '{}')",
            ["I_LukasNew_1945"],
        )
        .unwrap();

        let doc_id = "doc_master_secret_family".to_string();
        let doc = DesignDocumentDto {
            id: doc_id.clone(),
            name: "Stammbaum GeheimNachname Master".to_string(),
            root_person_id: "I_SecretSurname_1888".to_string(),
            document_kind: "master".to_string(),
            growth_direction: "bottom_up".to_string(),
            lineage_policy: "patrilinear".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            enable_line_bridges: true,
            card_density_profile: "standard".to_string(),
            card_config_json: "{}".to_string(),
            card_display_config: None,
            bg_asset_id: None,
            bg_config_json: Some(r#"{"visible":true,"fileName":"Foto_GeheimNachname_Haus.png"}"#.to_string()),
            placement_settings: design_repo::PlacementSettingsDto::default(),
            known_person_ids: vec![
                "I_SecretSurname_1888".to_string(),
                "I_ClaraSecret_1915".to_string(),
                "I_LukasNew_1945".to_string(),
            ],
            show_master_root_tree: true,
            target_zones: vec![DesignTargetZoneDto {
                id: "zone_geheim_krone".to_string(),
                name: "Baumkrone GeheimNachname".to_string(),
                sort_order: 0,
                shape: TargetZoneShapeDto::Polygon {
                    points: vec![[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]],
                },
                guide_axis: None,
                allow_auto_rotation: false,
                target_fill_ratio: 0.7,
            }],
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
            person_rules: vec![PersonDesignRuleDto {
                person_id: "I_SecretSurname_1888".to_string(),
                is_hidden: false,
                custom_group_key: Some("CustomGruppe_GeheimNachname".to_string()),
                level_offset: 0,
                implex_active_parent_id: None,
                split_children_by_marriage: false,
                layout_override: LayoutOverrideDto {
                    offset_x: 15.0,
                    offset_y: 20.0,
                    rotation_deg: 0.0,
                    scale: 1.0,
                    is_pinned: true,
                },
                needs_review: false,
                review_reason: None,
                auto_placed_at: None,
            }],
            group_rules: vec![],
            subtree_mounts: vec![],
            edge_waypoints: vec![],
        };
        design_repo::save_design_document(&mut conn, doc, true).unwrap();
        (conn, doc_id)
    }

    fn sample_export_req(doc_id: &str) -> BuildAiEnvelopeRequest {
        BuildAiEnvelopeRequest {
            document_id: doc_id.to_string(),
            privacy_mode: AiPrivacyMode::ZeroPii,
            dimension_rounding_px: 4,
            canvas: AiCanvasSpec {
                x: 0.0,
                y: 0.0,
                width: 1000.0,
                height: 1000.0,
                growth_direction: "bottom_up".to_string(),
            },
            rules: None,
            subtrees: vec![],
            groups: vec![
                MeasuredGroupInput {
                    group_key: "CustomGruppe_GeheimNachname".to_string(),
                    owner_document_id: doc_id.to_string(),
                    anchor_parent_id: None,
                    level: 1,
                    member_ids: vec!["I_SecretSurname_1888".to_string()],
                    max_columns_per_row: None,
                    is_pinned: false,
                    current_zone_id: Some("zone_geheim_krone".to_string()),
                    x: 400.0,
                    y: 700.0,
                    width: 170.0,
                    height: 70.0,
                },
                MeasuredGroupInput {
                    group_key: format!("{}::grp_I_SecretSurname_1888", doc_id),
                    owner_document_id: doc_id.to_string(),
                    anchor_parent_id: Some("I_SecretSurname_1888".to_string()),
                    level: 2,
                    member_ids: vec!["I_ClaraSecret_1915".to_string()],
                    max_columns_per_row: None,
                    is_pinned: false,
                    current_zone_id: Some("zone_geheim_krone".to_string()),
                    x: 400.0,
                    y: 500.0,
                    width: 170.0,
                    height: 70.0,
                },
            ],
            nodes: vec![
                MeasuredNodeInput {
                    person_id: "I_SecretSurname_1888".to_string(),
                    group_key: "CustomGruppe_GeheimNachname".to_string(),
                    owner_document_id: doc_id.to_string(),
                    level: 1,
                    sibling_order: 0,
                    width: 170.0,
                    height: 70.0,
                    is_capsule: false,
                    is_pinned: true,
                    x: 400.0,
                    y: 700.0,
                    scale: 1.0,
                    slot_local_x: 0.0,
                    slot_local_y: 0.0,
                    local_label: Some("MaximilianCanary GeheimNachname".to_string()),
                },
                MeasuredNodeInput {
                    person_id: "I_ClaraSecret_1915".to_string(),
                    group_key: format!("{}::grp_I_SecretSurname_1888", doc_id),
                    owner_document_id: doc_id.to_string(),
                    level: 2,
                    sibling_order: 0,
                    width: 170.0,
                    height: 70.0,
                    is_capsule: false,
                    is_pinned: false,
                    x: 400.0,
                    y: 500.0,
                    scale: 1.0,
                    slot_local_x: 0.0,
                    slot_local_y: 0.0,
                    local_label: Some("ClaraCanary GeheimNachname".to_string()),
                },
            ],
            edges: vec![MeasuredEdgeInput {
                edge_key: format!("I_SecretSurname_1888-->{}::grp_I_SecretSurname_1888", doc_id),
                owner_document_id: doc_id.to_string(),
                parent_person_id: "I_SecretSurname_1888".to_string(),
                target_group_key: format!("{}::grp_I_SecretSurname_1888", doc_id),
                is_pinned: false,
                current_waypoints: vec![],
            }],
        }
    }

    #[test]
    fn test_zero_pii_export_strips_all_canaries() {
        let (conn, doc_id) = seed_test_db();
        let req = sample_export_req(&doc_id);
        let env = build_design_ai_envelope(&conn, &req).unwrap();
        let serialized = serde_json::to_string_pretty(&env).unwrap();

        let forbidden_canaries = [
            "MaximilianCanary",
            "GeheimNachname",
            "ClaraCanary",
            "MusterstadtCanary",
            "SterbeortCanary",
            "GeburtsortZwei",
            "I_SecretSurname_1888",
            "I_ClaraSecret_1915",
            "CustomGruppe_GeheimNachname",
            "zone_geheim_krone",
            "Baumkrone",
            "Foto_GeheimNachname_Haus",
            "doc_master_secret_family",
        ];
        for canary in forbidden_canaries {
            assert!(
                !serialized.contains(canary),
                "PII-Leck entdeckt! '{}' darf nicht im Zero-PII-Envelope erscheinen:\n{}",
                canary,
                serialized
            );
        }
        assert_eq!(env.nodes.len(), 2);
        assert_eq!(env.outer_shapes.len(), 1);
    }

    #[test]
    fn test_token_stability_and_lgproj_sanitization() {
        let (conn, doc_id) = seed_test_db();
        let mut req = sample_export_req(&doc_id);
        let env1 = build_design_ai_envelope(&conn, &req).unwrap();
        let env2 = build_design_ai_envelope(&conn, &req).unwrap();

        assert_eq!(env1.document_token, env2.document_token);
        assert_eq!(env1.nodes[0].id, env2.nodes[0].id);
        assert_eq!(env1.nodes[1].id, env2.nodes[1].id);

        // Neu angelegter Nachkomme erhält das nächste freie Token (n3)
        req.nodes.push(MeasuredNodeInput {
            person_id: "I_LukasNew_1945".to_string(),
            group_key: format!("{}::grp_I_SecretSurname_1888", doc_id),
            owner_document_id: doc_id.clone(),
            level: 2,
            sibling_order: 1,
            width: 170.0,
            height: 70.0,
            is_capsule: false,
            is_pinned: false,
            x: 600.0,
            y: 500.0,
            scale: 1.0,
            slot_local_x: 180.0,
            slot_local_y: 0.0,
            local_label: None,
        });
        let env3 = build_design_ai_envelope(&conn, &req).unwrap();
        assert_eq!(env3.nodes[0].id, env1.nodes[0].id);
        assert_eq!(env3.nodes[2].id, "n3");

        // .lgproj-Export darf design_ai_token_map nicht enthalten
        let lgproj_path = std::env::temp_dir().join(format!(
            "lg_ai_share_{}.lgproj",
            uuid::Uuid::new_v4().simple()
        ));
        let test_pw = format!("pw-{}", uuid::Uuid::new_v4());
        design_repo::export_encrypted_project(&conn, &lgproj_path, &test_pw).unwrap();
        let decrypted_bytes =
            design_repo::decrypt_project_to_temp_db(&lgproj_path, &test_pw).unwrap();
        let check_db_path = std::env::temp_dir().join(format!(
            "lg_ai_dec_{}.db",
            uuid::Uuid::new_v4().simple()
        ));
        fs::write(&check_db_path, decrypted_bytes).unwrap();
        {
            let dec_conn = Connection::open(&check_db_path).unwrap();
            let count: i64 = dec_conn
                .query_row("SELECT COUNT(*) FROM design_ai_token_map", [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 0, "design_ai_token_map muss im .lgproj-Snapshot leer sein");
        }
        let _ = fs::remove_file(&lgproj_path);
        let _ = fs::remove_file(&check_db_path);

        // Token-Reset vergibt neuen Dokument-Token
        let removed = reset_document_tokens(&conn, &doc_id).unwrap();
        assert!(removed >= 5);
        let env4 = build_design_ai_envelope(&conn, &req).unwrap();
        assert_ne!(env4.document_token, env1.document_token);
    }

    #[test]
    fn test_rehydration_respects_pins_and_reports_violations() {
        let (mut conn, doc_id) = seed_test_db();
        let req = sample_export_req(&doc_id);
        let mut env = build_design_ai_envelope(&conn, &req).unwrap();

        let pinned_tok = env.nodes[0].id.clone();
        let movable_tok = env.nodes[1].id.clone();
        let grp2_tok = env.groups[1].id.clone();
        let edge_tok = env.edges[0].id.clone();

        // KI versucht gepinnte Kachel zu verschieben, platziert freie Gruppe außerhalb der Kontur
        // und setzt Waypoints + valides PNG-Hintergrundbild
        env.solution.group_placements.push(AiGroupPlacement {
            id: grp2_tok,
            target_zone_id: Some(env.outer_shapes[0].id.clone()),
            x: 10.0, // Absichtlich außerhalb von [100..900] -> Out-of-Bounds!
            y: 10.0,
            max_columns_per_row: Some(2),
            detach_from_level_band: true,
            scale: 1.0,
            rotation_deg: 0.0,
        });
        env.solution.node_placements.push(AiNodePlacement {
            id: pinned_tok,
            x: 999.0,
            y: 999.0,
            scale: 1.0,
            rotation_deg: 0.0,
        });
        env.solution.node_placements.push(AiNodePlacement {
            id: movable_tok,
            x: 20.0,
            y: 20.0,
            scale: 0.95,
            rotation_deg: 0.0,
        });
        env.solution.edge_waypoints.push(AiEdgeWaypointSolution {
            id: edge_tok,
            waypoints: vec![[485.0, 700.0], [485.0, 400.0], [105.0, 400.0], [105.0, 90.0]],
        });
        env.solution.background = Some(AiBackgroundSolution {
            data_url: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==".to_string(),
            width: 1000,
            height: 1000,
            x: 0.0,
            y: 0.0,
            scale: 100.0,
            opacity: 40.0,
        });

        let import_req = AiImportRequest {
            document_id: doc_id.clone(),
            envelope_json: serde_json::to_string(&env).unwrap(),
            current_nodes: req.nodes.clone(),
            current_groups: req.groups.clone(),
            current_edges: req.edges.clone(),
            canvas: Some(req.canvas.clone()),
        };

        let result = apply_design_ai_import(&mut conn, &import_req).unwrap();
        assert!(result.report.valid);
        assert_eq!(result.report.skipped_pinned_count, 1);
        assert_eq!(result.report.applied_groups, 1);
        assert_eq!(result.report.applied_nodes, 1);
        assert_eq!(result.report.applied_edges, 1);
        assert!(result.report.out_of_bounds_count >= 1);
        assert!(result.report.has_background_image);

        // Gepinnte Person muss ihre alten Offsets (15.0 / 20.0) behalten haben!
        let pinned_rule = result
            .bundle
            .root_document
            .person_rules
            .iter()
            .find(|r| r.person_id == "I_SecretSurname_1888")
            .unwrap();
        assert!((pinned_rule.layout_override.offset_x - 15.0).abs() < 1e-6);
        assert!((pinned_rule.layout_override.offset_y - 20.0).abs() < 1e-6);

        // Freie Person wurde re-hydriert (Offset relativ zu Gruppe bei (10, 10) + slot (0, 0) => (10, 10))
        let moved_rule = result
            .bundle
            .root_document
            .person_rules
            .iter()
            .find(|r| r.person_id == "I_ClaraSecret_1915")
            .unwrap();
        assert!((moved_rule.layout_override.offset_x - 10.0).abs() < 1e-6);
        assert!((moved_rule.layout_override.scale - 0.95).abs() < 1e-6);

        // Waypoints und Hintergrundbild wurden übernommen
        assert_eq!(result.bundle.root_document.edge_waypoints.len(), 1);
        assert!(result.bundle.root_document.bg_asset_id.is_some());
    }

    #[test]
    fn test_rigid_subtree_blocks_preserve_internal_layout_and_apply_mount_transform() {
        let (mut conn, master_id) = seed_test_db();
        let sub_id = "doc_sub_branch_alpha".to_string();
        let sub_grp_key = format!("{}::grp_I_ClaraSecret_1915", sub_id);
        let sub_edge_key = format!("I_ClaraSecret_1915-->{}", sub_grp_key);

        // Einzeln voroptimierter Subtree mit eigenen Gruppen-, Kachel- und Waypoint-Regeln
        let sub_doc = DesignDocumentDto {
            id: sub_id.clone(),
            name: "Zweig Clara".to_string(),
            root_person_id: "I_ClaraSecret_1915".to_string(),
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
            placement_settings: design_repo::PlacementSettingsDto::default(),
            known_person_ids: vec![
                "I_ClaraSecret_1915".to_string(),
                "I_LukasNew_1945".to_string(),
            ],
            show_master_root_tree: true,
            target_zones: vec![],
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
            person_rules: vec![PersonDesignRuleDto {
                person_id: "I_LukasNew_1945".to_string(),
                is_hidden: false,
                custom_group_key: None,
                level_offset: 0,
                implex_active_parent_id: None,
                split_children_by_marriage: false,
                layout_override: LayoutOverrideDto {
                    offset_x: 42.0,
                    offset_y: -18.0,
                    rotation_deg: 0.0,
                    scale: 1.0,
                    is_pinned: false,
                },
                needs_review: false,
                review_reason: None,
                auto_placed_at: None,
            }],
            group_rules: vec![GroupDesignRuleDto {
                group_key: sub_grp_key.clone(),
                anchor_parent_id: Some("I_ClaraSecret_1915".to_string()),
                max_columns_per_row: Some(3),
                relative_delta_x: 0.0,
                dock_target_group_key: None,
                custom_member_ids: None,
                level_override: None,
                detach_from_level_band: true,
                target_zone_id: None,
                auto_transform: Some(Transform2DDto {
                    x: 222.0,
                    y: 333.0,
                    rotation_deg: 0.0,
                    scale: 1.0,
                }),
                layout_override: LayoutOverrideDto::default(),
            }],
            subtree_mounts: vec![],
            edge_waypoints: vec![EdgeWaypointRuleDto {
                edge_key: sub_edge_key.clone(),
                parent_person_id: "I_ClaraSecret_1915".to_string(),
                lane_offset_delta: 0.0,
                vertical_channel_delta_x: 0.0,
                bus_offset_delta: 0.0,
                custom_waypoints: vec![[250.0, 420.0], [250.0, 380.0], [310.0, 380.0]],
                is_pinned: false,
            }],
        };
        design_repo::save_design_document(&mut conn, sub_doc, true).unwrap();

        // Subtree im Master einhängen
        let mut master_doc = design_repo::load_design_document(&conn, &master_id).unwrap();
        master_doc
            .subtree_mounts
            .push(design_repo::SubtreeMountRuleDto {
                anchor_person_id: "I_ClaraSecret_1915".to_string(),
                sub_document_id: sub_id.clone(),
                display_mode: "inline".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: None,
                detach_from_level_bands: false,
                auto_transform: Transform2DDto::default(),
                layout_override: LayoutOverrideDto::default(),
            });
        design_repo::save_design_document(&mut conn, master_doc, true).unwrap();

        // Export mit aktiviertem Block-Schutz (treat_subtrees_as_rigid_blocks = true)
        let mut req = sample_export_req(&master_id);
        req.rules = Some(AiPlacementRules {
            treat_subtrees_as_rigid_blocks: true,
            ..Default::default()
        });
        req.subtrees.push(MeasuredSubtreeInput {
            sub_document_id: sub_id.clone(),
            anchor_person_id: "I_ClaraSecret_1915".to_string(),
            parent_document_id: master_id.clone(),
            display_mode: "inline".to_string(),
            node_count: 2,
            generation_span: 2,
            is_pinned: false,
            current_zone_id: None,
            current_scale: 1.0,
            current_x: 0.0,
            current_y: 0.0,
            local_x: 200.0,
            local_y: 300.0,
            width: 320.0,
            height: 240.0,
            pivot_x: 360.0,
            pivot_y: 420.0,
            local_name: Some("Zweig Clara".to_string()),
        });
        req.groups.push(MeasuredGroupInput {
            group_key: sub_grp_key.clone(),
            owner_document_id: sub_id.clone(),
            anchor_parent_id: Some("I_ClaraSecret_1915".to_string()),
            level: 3,
            member_ids: vec!["I_LukasNew_1945".to_string()],
            max_columns_per_row: Some(3),
            is_pinned: false,
            current_zone_id: None,
            x: 222.0,
            y: 333.0,
            width: 170.0,
            height: 70.0,
        });
        req.nodes.push(MeasuredNodeInput {
            person_id: "I_LukasNew_1945".to_string(),
            group_key: sub_grp_key.clone(),
            owner_document_id: sub_id.clone(),
            level: 3,
            sibling_order: 0,
            width: 170.0,
            height: 70.0,
            is_capsule: false,
            is_pinned: false,
            x: 264.0,
            y: 315.0,
            scale: 1.0,
            slot_local_x: 0.0,
            slot_local_y: 0.0,
            local_label: None,
        });
        req.edges.push(MeasuredEdgeInput {
            edge_key: sub_edge_key.clone(),
            owner_document_id: sub_id.clone(),
            parent_person_id: "I_ClaraSecret_1915".to_string(),
            target_group_key: sub_grp_key.clone(),
            is_pinned: false,
            current_waypoints: vec![[250.0, 420.0], [250.0, 380.0], [310.0, 380.0]],
        });

        let mut env = build_design_ai_envelope(&conn, &req).unwrap();
        assert!(env.rules.treat_subtrees_as_rigid_blocks);
        let sub_spec = env
            .subtrees
            .iter()
            .find(|s| s.display_mode == "inline")
            .expect("Subtree-Spec muss exportiert sein");
        assert!(sub_spec.local_box.is_some());
        assert_eq!(sub_spec.pivot, Some([360.0, 420.0]));

        let sub_tok = sub_spec.id.clone();
        let sub_grp_tok = env
            .groups
            .iter()
            .find(|g| g.owner_subtree_id == sub_tok)
            .unwrap()
            .id
            .clone();
        let sub_node_tok = env
            .nodes
            .iter()
            .find(|n| n.owner_subtree_id == sub_tok)
            .unwrap()
            .id
            .clone();
        let sub_edge_tok = env
            .edges
            .iter()
            .find(|e| e.to_group_id == sub_grp_tok)
            .unwrap()
            .id
            .clone();

        // KI liefert Subtree-Mount-Transform UND versucht fälschlicherweise innere Subtree-Elemente zu ändern
        env.solution.subtree_placements.push(AiSubtreePlacement {
            id: sub_tok,
            target_zone_id: Some(env.outer_shapes[0].id.clone()),
            x: 120.0,
            y: -45.0,
            scale: 0.9,
            rotation_deg: 0.0,
        });
        env.solution.group_placements.push(AiGroupPlacement {
            id: sub_grp_tok,
            target_zone_id: None,
            x: 999.0,
            y: 999.0,
            max_columns_per_row: Some(1),
            detach_from_level_band: true,
            scale: 1.0,
            rotation_deg: 0.0,
        });
        env.solution.node_placements.push(AiNodePlacement {
            id: sub_node_tok,
            x: 888.0,
            y: 888.0,
            scale: 0.5,
            rotation_deg: 0.0,
        });
        env.solution.edge_waypoints.push(AiEdgeWaypointSolution {
            id: sub_edge_tok,
            waypoints: vec![[1.0, 1.0], [2.0, 2.0]],
        });

        let import_req = AiImportRequest {
            document_id: master_id.clone(),
            envelope_json: serde_json::to_string(&env).unwrap(),
            current_nodes: req.nodes.clone(),
            current_groups: req.groups.clone(),
            current_edges: req.edges.clone(),
            canvas: Some(req.canvas.clone()),
        };

        let result = apply_design_ai_import(&mut conn, &import_req).unwrap();
        assert!(result.report.valid);
        assert_eq!(result.report.applied_subtrees, 1);
        assert_eq!(result.report.skipped_rigid_subtree_items, 3);

        // Master-Mount wurde sauber aktualisiert
        let mount = result
            .bundle
            .root_document
            .subtree_mounts
            .iter()
            .find(|m| m.sub_document_id == sub_id)
            .unwrap();
        assert!((mount.auto_transform.x - 120.0).abs() < 1e-6);
        assert!((mount.auto_transform.y - (-45.0)).abs() < 1e-6);
        assert!((mount.auto_transform.scale - 0.9).abs() < 1e-6);
        assert_eq!(mount.target_zone_id.as_deref(), Some("zone_geheim_krone"));

        // Innere Subtree-Regeln sind zu 100 % unverändert geblieben!
        let persisted_sub = result.bundle.sub_documents.get(&sub_id).unwrap();
        let grp_rule = persisted_sub
            .group_rules
            .iter()
            .find(|g| g.group_key == sub_grp_key)
            .unwrap();
        assert!((grp_rule.auto_transform.as_ref().unwrap().x - 222.0).abs() < 1e-6);
        assert_eq!(grp_rule.max_columns_per_row, Some(3));

        let person_rule = persisted_sub
            .person_rules
            .iter()
            .find(|p| p.person_id == "I_LukasNew_1945")
            .unwrap();
        assert!((person_rule.layout_override.offset_x - 42.0).abs() < 1e-6);
        assert!((person_rule.layout_override.offset_y - (-18.0)).abs() < 1e-6);

        let edge_rule = persisted_sub
            .edge_waypoints
            .iter()
            .find(|e| e.edge_key == sub_edge_key)
            .unwrap();
        assert_eq!(
            edge_rule.custom_waypoints,
            vec![[250.0, 420.0], [250.0, 380.0], [310.0, 380.0]]
        );
    }
}
