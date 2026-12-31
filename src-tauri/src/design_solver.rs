use petgraph::graph::{DiGraph, NodeIndex};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::time::Instant;

use crate::design_repo::{
    self, compose_transform, normalize_angle_deg, CardDisplayConfigDto,
    CardScaleHarmonizationDto, DesignDocumentDto, DesignTargetZoneDto, DesignTreeBundleDto,
    GroupDesignRuleDto, LayoutOverrideDto, PersonDesignRuleDto, TargetZoneShapeDto,
    Transform2DDto,
};
use crate::Person;

// ============================================================================
// Öffentliche Request-, Progress- & Result-DTOs
// ============================================================================

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SolveMode {
    Full,
    Incremental,
}

impl Default for SolveMode {
    fn default() -> Self {
        SolveMode::Full
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SubtreeLocalGeometryHint {
    pub anchor_person_id: String,
    pub sub_document_id: String,
    pub parent_document_id: String,
    pub local_x: f64,
    pub local_y: f64,
    pub width: f64,
    pub height: f64,
    pub pivot_x: f64,
    pub pivot_y: f64,
    #[serde(default)]
    pub person_count: usize,
    #[serde(default)]
    pub parent_in_master_id: Option<String>,
    #[serde(default)]
    pub card_density_profile: Option<String>,
    #[serde(default)]
    pub name_font_size_px: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CardLocalGeometryHint {
    pub person_id: String,
    pub owner_document_id: String,
    pub base_x: f64,
    pub base_y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub parent_person_id: Option<String>,
    #[serde(default)]
    pub children_ids: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ContourGroupHint {
    pub group_key: String,
    #[serde(default)]
    pub anchor_parent_id: Option<String>,
    pub level: usize,
    #[serde(default)]
    pub base_generation: usize,
    #[serde(default)]
    pub topo_order: usize,
    #[serde(default)]
    pub member_ids: Vec<String>,
    #[serde(default)]
    pub member_local_centers_x: Vec<f64>,
    pub block_w: f64,
    pub block_h: f64,
    #[serde(default)]
    pub is_pinned: bool,
    #[serde(default)]
    pub current_x: f64,
    #[serde(default)]
    pub current_y: f64,
    #[serde(default)]
    pub has_capsule: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct DesignSolveRequest {
    pub document_id: String,
    #[serde(default)]
    pub mode: SolveMode,
    #[serde(default)]
    pub bg_natural_width: Option<f64>,
    #[serde(default)]
    pub bg_natural_height: Option<f64>,
    #[serde(default)]
    pub bg_user_scale: Option<f64>,
    #[serde(default)]
    pub bg_origin: Option<[f64; 2]>,
    #[serde(default)]
    pub subtree_hints: Vec<SubtreeLocalGeometryHint>,
    #[serde(default)]
    pub card_hints: Vec<CardLocalGeometryHint>,
    #[serde(default)]
    pub group_hints: Vec<ContourGroupHint>,
    #[serde(default)]
    pub zone_reference_rect: Option<[f64; 4]>,
    #[serde(default)]
    pub new_person_ids: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DesignSolveProgressPayload {
    pub document_id: String,
    pub phase: String,
    pub percent: u8,
    pub processed: usize,
    pub total: usize,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SubtreePlacementReport {
    pub anchor_person_id: String,
    pub sub_document_id: String,
    pub resolved_zone_id: Option<String>,
    pub assignment_reason: String,
    pub auto_transform: Transform2DDto,
    pub applied_card_scale: f64,
    pub is_pinned: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IncrementalPlacementReport {
    pub document_id: String,
    pub person_id: String,
    pub anchor_relative_id: Option<String>,
    pub offset_x: f64,
    pub offset_y: f64,
    pub needs_review: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DesignSolveResult {
    pub bundle: DesignTreeBundleDto,
    pub computed_world_scale: f64,
    pub master_card_scale: f64,
    pub effective_layout_mode: String,
    pub overlap_count_after_relaxation: usize,
    pub edge_crossing_estimate_before: usize,
    pub edge_crossing_estimate_after: usize,
    pub subtree_reports: Vec<SubtreePlacementReport>,
    pub incremental_placements: Vec<IncrementalPlacementReport>,
    pub elapsed_ms: u64,
}

// ============================================================================
// 2D-Geometrie, OBBs & Separating Axis Theorem (SAT)
// ============================================================================

#[derive(Debug, Clone, Copy)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y
    }
    fn len_sq(self) -> f64 {
        self.x * self.x + self.y * self.y
    }
    fn len(self) -> f64 {
        self.len_sq().sqrt()
    }
    fn normalized(self) -> Self {
        let l = self.len();
        if l > 1e-9 {
            Self::new(self.x / l, self.y / l)
        } else {
            Self::new(1.0, 0.0)
        }
    }
}

#[derive(Debug, Clone)]
struct Obb2D {
    center: Vec2,
    half_extents: Vec2,
    rotation_deg: f64,
}

impl Obb2D {
    fn axes(&self) -> (Vec2, Vec2) {
        let rad = self.rotation_deg.to_radians();
        let c = rad.cos();
        let s = rad.sin();
        (Vec2::new(c, s), Vec2::new(-s, c))
    }

    fn corners(&self) -> [Vec2; 4] {
        let (ax, ay) = self.axes();
        let hx = self.half_extents.x;
        let hy = self.half_extents.y;
        [
            Vec2::new(
                self.center.x - ax.x * hx - ay.x * hy,
                self.center.y - ax.y * hx - ay.y * hy,
            ),
            Vec2::new(
                self.center.x + ax.x * hx - ay.x * hy,
                self.center.y + ax.y * hx - ay.y * hy,
            ),
            Vec2::new(
                self.center.x + ax.x * hx + ay.x * hy,
                self.center.y + ax.y * hx + ay.y * hy,
            ),
            Vec2::new(
                self.center.x - ax.x * hx + ay.x * hy,
                self.center.y - ax.y * hx + ay.y * hy,
            ),
        ]
    }
}

/// Berechnet den Minimal Translation Vector (MTV) um `a` von `b` entlang der kürzesten
/// Trennachse um mindestens `padding` zu trennen. Gibt `None` zurück, wenn bereits getrennt.
fn sat_mtv_obb(a: &Obb2D, b: &Obb2D, padding: f64) -> Option<Vec2> {
    let (ax0, ax1) = a.axes();
    let (bx0, bx1) = b.axes();
    let axes = [ax0, ax1, bx0, bx1];

    let ca = a.corners();
    let cb = b.corners();

    let mut min_overlap = f64::INFINITY;
    let mut best_axis = Vec2::new(1.0, 0.0);
    let pad_half = padding.max(0.0) * 0.5;

    for axis in axes {
        let (mut min_a, mut max_a) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in &ca {
            let proj = p.dot(axis);
            min_a = min_a.min(proj);
            max_a = max_a.max(proj);
        }
        min_a -= pad_half;
        max_a += pad_half;

        let (mut min_b, mut max_b) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in &cb {
            let proj = p.dot(axis);
            min_b = min_b.min(proj);
            max_b = max_b.max(proj);
        }
        min_b -= pad_half;
        max_b += pad_half;

        let overlap = max_a.min(max_b) - min_a.max(min_b);
        if overlap <= 0.0 {
            return None;
        }
        if overlap < min_overlap {
            min_overlap = overlap;
            let dir_ab = Vec2::new(a.center.x - b.center.x, a.center.y - b.center.y);
            best_axis = if dir_ab.dot(axis) >= 0.0 {
                axis
            } else {
                Vec2::new(-axis.x, -axis.y)
            };
        }
    }

    if min_overlap.is_finite() && min_overlap > 0.0 {
        Some(Vec2::new(
            best_axis.x * min_overlap,
            best_axis.y * min_overlap,
        ))
    } else {
        None
    }
}

fn orient_sign(p: Vec2, q: Vec2, r: Vec2) -> f64 {
    (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x)
}

fn segments_intersect(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> bool {
    // Endpunkte direkt am selben Elternknoten nicht als Kreuzung zählen
    if (a1.x - b1.x).abs() < 1e-3 && (a1.y - b1.y).abs() < 1e-3 {
        return false;
    }
    let o1 = orient_sign(a1, a2, b1);
    let o2 = orient_sign(a1, a2, b2);
    let o3 = orient_sign(b1, b2, a1);
    let o4 = orient_sign(b1, b2, a2);
    (o1 * o2 < -1e-6) && (o3 * o4 < -1e-6)
}

#[derive(Debug, Clone, Copy)]
struct Rect2D {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Rect2D {
    fn intersects_with_padding(&self, o: &Rect2D, pad: f64) -> bool {
        self.x < o.x + o.w + pad
            && self.x + self.w + pad > o.x
            && self.y < o.y + o.h + pad
            && self.y + self.h + pad > o.y
    }
}

// ============================================================================
// Zielzonen-Geometrie (Polygon, CircleSector, SVG-Pfad-Parser, Default-Zone)
// ============================================================================

#[derive(Debug, Clone)]
enum ZoneKindNorm {
    Polygon {
        points: Vec<Vec2>,
    },
    CircleSector {
        center: Vec2,
        inner_r: f64,
        outer_r: f64,
        start_deg: f64,
        end_deg: f64,
    },
}

#[derive(Debug, Clone)]
struct ZoneNormGeom {
    id: String,
    sort_order: i32,
    kind: ZoneKindNorm,
    area_norm: f64,
    centroid_norm: Vec2,
    target_fill_ratio: f64,
}

#[derive(Debug, Clone)]
struct ZoneWorldGeom {
    id: String,
    sort_order: i32,
    centroid: Vec2,
    bbox_min: Vec2,
    bbox_max: Vec2,
    capacity_area: f64,
    poly_world: Option<Vec<Vec2>>,
    sector_world: Option<(Vec2, f64, f64, f64, f64)>,
}

fn polygon_area_and_centroid(pts: &[Vec2]) -> (f64, Vec2) {
    if pts.len() < 3 {
        if pts.is_empty() {
            return (0.01, Vec2::new(0.5, 0.5));
        }
        let cx = pts.iter().map(|p| p.x).sum::<f64>() / pts.len() as f64;
        let cy = pts.iter().map(|p| p.y).sum::<f64>() / pts.len() as f64;
        return (0.01, Vec2::new(cx, cy));
    }
    let mut signed_area2 = 0.0;
    let mut cx_acc = 0.0;
    let mut cy_acc = 0.0;
    let n = pts.len();
    for i in 0..n {
        let p0 = pts[i];
        let p1 = pts[(i + 1) % n];
        let cross = p0.x * p1.y - p1.x * p0.y;
        signed_area2 += cross;
        cx_acc += (p0.x + p1.x) * cross;
        cy_acc += (p0.y + p1.y) * cross;
    }
    let area = (signed_area2 * 0.5).abs();
    if area < 1e-7 {
        let cx = pts.iter().map(|p| p.x).sum::<f64>() / n as f64;
        let cy = pts.iter().map(|p| p.y).sum::<f64>() / n as f64;
        return (0.01, Vec2::new(cx, cy));
    }
    let factor = 1.0 / (3.0 * signed_area2);
    (area, Vec2::new(cx_acc * factor, cy_acc * factor))
}

fn tokenize_svg_path(d: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut buf = String::new();
    let bytes = d.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch.is_ascii_alphabetic() {
            if !buf.is_empty() {
                tokens.push(std::mem::take(&mut buf));
            }
            tokens.push(ch.to_string());
        } else if ch == ',' || ch.is_ascii_whitespace() {
            if !buf.is_empty() {
                tokens.push(std::mem::take(&mut buf));
            }
        } else if ch == '-'
            && !buf.is_empty()
            && !buf.ends_with('e')
            && !buf.ends_with('E')
        {
            tokens.push(std::mem::take(&mut buf));
            buf.push(ch);
        } else {
            buf.push(ch);
        }
        i += 1;
    }
    if !buf.is_empty() {
        tokens.push(buf);
    }
    tokens
}

fn parse_svg_path_to_polygon_norm(d: &str, view_box: Option<[f64; 4]>) -> Vec<Vec2> {
    let tokens = tokenize_svg_path(d);
    let mut pts: Vec<Vec2> = Vec::new();
    let mut i = 0;
    let mut cmd = '\0';
    let mut cur = Vec2::new(0.0, 0.0);
    let mut start = Vec2::new(0.0, 0.0);

    let read_f = |toks: &[String], idx: &mut usize| -> Option<f64> {
        if *idx < toks.len() {
            if let Ok(v) = toks[*idx].parse::<f64>() {
                *idx += 1;
                return Some(v);
            }
        }
        None
    };

    while i < tokens.len() {
        if tokens[i].len() == 1 && tokens[i].chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        {
            cmd = tokens[i].chars().next().unwrap();
            i += 1;
            if cmd == 'Z' || cmd == 'z' {
                cur = start;
                continue;
            }
        }
        if cmd == '\0' {
            break;
        }
        match cmd {
            'M' | 'L' | 'T' => {
                let Some(x) = read_f(&tokens, &mut i) else { break };
                let Some(y) = read_f(&tokens, &mut i) else { break };
                cur = Vec2::new(x, y);
                if cmd == 'M' {
                    start = cur;
                    cmd = 'L';
                }
                pts.push(cur);
            }
            'm' | 'l' | 't' => {
                let Some(dx) = read_f(&tokens, &mut i) else { break };
                let Some(dy) = read_f(&tokens, &mut i) else { break };
                cur = Vec2::new(cur.x + dx, cur.y + dy);
                if cmd == 'm' {
                    start = cur;
                    cmd = 'l';
                }
                pts.push(cur);
            }
            'H' => {
                let Some(x) = read_f(&tokens, &mut i) else { break };
                cur.x = x;
                pts.push(cur);
            }
            'h' => {
                let Some(dx) = read_f(&tokens, &mut i) else { break };
                cur.x += dx;
                pts.push(cur);
            }
            'V' => {
                let Some(y) = read_f(&tokens, &mut i) else { break };
                cur.y = y;
                pts.push(cur);
            }
            'v' => {
                let Some(dy) = read_f(&tokens, &mut i) else { break };
                cur.y += dy;
                pts.push(cur);
            }
            'C' | 'c' => {
                let rel = cmd == 'c';
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x3), Some(y3)) = (
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                ) else {
                    break;
                };
                let p0 = cur;
                let p1 = if rel { Vec2::new(p0.x + x1, p0.y + y1) } else { Vec2::new(x1, y1) };
                let p2 = if rel { Vec2::new(p0.x + x2, p0.y + y2) } else { Vec2::new(x2, y2) };
                let p3 = if rel { Vec2::new(p0.x + x3, p0.y + y3) } else { Vec2::new(x3, y3) };
                for step in 1..=6 {
                    let t = step as f64 / 6.0;
                    let mt = 1.0 - t;
                    let x = mt * mt * mt * p0.x
                        + 3.0 * mt * mt * t * p1.x
                        + 3.0 * mt * t * t * p2.x
                        + t * t * t * p3.x;
                    let y = mt * mt * mt * p0.y
                        + 3.0 * mt * mt * t * p1.y
                        + 3.0 * mt * t * t * p2.y
                        + t * t * t * p3.y;
                    pts.push(Vec2::new(x, y));
                }
                cur = p3;
            }
            'Q' | 'q' => {
                let rel = cmd == 'q';
                let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                ) else {
                    break;
                };
                let p0 = cur;
                let p1 = if rel { Vec2::new(p0.x + x1, p0.y + y1) } else { Vec2::new(x1, y1) };
                let p2 = if rel { Vec2::new(p0.x + x2, p0.y + y2) } else { Vec2::new(x2, y2) };
                for step in 1..=5 {
                    let t = step as f64 / 5.0;
                    let mt = 1.0 - t;
                    let x = mt * mt * p0.x + 2.0 * mt * t * p1.x + t * t * p2.x;
                    let y = mt * mt * p0.y + 2.0 * mt * t * p1.y + t * t * p2.y;
                    pts.push(Vec2::new(x, y));
                }
                cur = p2;
            }
            'A' | 'a' => {
                let rel = cmd == 'a';
                let (Some(_rx), Some(_ry), Some(_rot), Some(_large), Some(_sweep), Some(x), Some(y)) = (
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                    read_f(&tokens, &mut i),
                ) else {
                    break;
                };
                let target = if rel { Vec2::new(cur.x + x, cur.y + y) } else { Vec2::new(x, y) };
                let mid = Vec2::new((cur.x + target.x) * 0.5, (cur.y + target.y) * 0.5);
                pts.push(mid);
                pts.push(target);
                cur = target;
            }
            _ => {
                i += 1;
            }
        }
    }

    if let Some([vx, vy, vw, vh]) = view_box {
        let safe_w = vw.abs().max(1e-6);
        let safe_h = vh.abs().max(1e-6);
        for p in &mut pts {
            p.x = (p.x - vx) / safe_w;
            p.y = (p.y - vy) / safe_h;
        }
    }

    if pts.len() < 3 {
        return vec![
            Vec2::new(0.15, 0.15),
            Vec2::new(0.85, 0.15),
            Vec2::new(0.85, 0.85),
            Vec2::new(0.15, 0.85),
        ];
    }
    pts
}

fn build_zone_norm_geom(z: &DesignTargetZoneDto) -> ZoneNormGeom {
    let fill = z.target_fill_ratio.clamp(0.1, 0.95);

    match &z.shape {
        TargetZoneShapeDto::Polygon { points } => {
            let poly: Vec<Vec2> = points.iter().map(|p| Vec2::new(p[0], p[1])).collect();
            let (area_norm, centroid_norm) = polygon_area_and_centroid(&poly);
            ZoneNormGeom {
                id: z.id.clone(),
                sort_order: z.sort_order,
                kind: ZoneKindNorm::Polygon { points: poly },
                area_norm: area_norm.max(0.01),
                centroid_norm,
                target_fill_ratio: fill,
            }
        }
        TargetZoneShapeDto::CircleSector {
            cx,
            cy,
            inner_radius,
            outer_radius,
            start_angle_deg,
            end_angle_deg,
        } => {
            let r_out = outer_radius.max(0.03);
            let r_in = inner_radius.clamp(0.0, r_out - 0.01);
            let mut span = end_angle_deg - start_angle_deg;
            if span.abs() >= 359.5 {
                span = 360.0;
            } else if span < 0.0 {
                span += 360.0;
            }
            let frac = (span.abs() / 360.0).clamp(0.02, 1.0);
            let area_norm = frac * std::f64::consts::PI * (r_out * r_out - r_in * r_in);
            let mid_deg = if span >= 359.5 {
                -90.0
            } else {
                start_angle_deg + span * 0.5
            };
            let mid_r = if span >= 359.5 { 0.0 } else { (r_in + r_out) * 0.5 };
            let rad = mid_deg.to_radians();
            ZoneNormGeom {
                id: z.id.clone(),
                sort_order: z.sort_order,
                kind: ZoneKindNorm::CircleSector {
                    center: Vec2::new(*cx, *cy),
                    inner_r: r_in,
                    outer_r: r_out,
                    start_deg: *start_angle_deg,
                    end_deg: if span >= 359.5 { *start_angle_deg + 360.0 } else { *start_angle_deg + span },
                },
                area_norm: area_norm.max(0.01),
                centroid_norm: Vec2::new(cx + mid_r * rad.cos(), cy + mid_r * rad.sin()),
                target_fill_ratio: fill,
            }
        }
        TargetZoneShapeDto::SvgPath { d, view_box } => {
            let poly = parse_svg_path_to_polygon_norm(d, *view_box);
            let (area_norm, centroid_norm) = polygon_area_and_centroid(&poly);
            ZoneNormGeom {
                id: z.id.clone(),
                sort_order: z.sort_order,
                kind: ZoneKindNorm::Polygon { points: poly },
                area_norm: area_norm.max(0.01),
                centroid_norm,
                target_fill_ratio: fill,
            }
        }
    }
}

fn default_virtual_zone_norm() -> ZoneNormGeom {
    let pts = vec![
        Vec2::new(0.04, 0.04),
        Vec2::new(0.96, 0.04),
        Vec2::new(0.96, 0.96),
        Vec2::new(0.04, 0.96),
    ];
    let (area_norm, centroid_norm) = polygon_area_and_centroid(&pts);
    ZoneNormGeom {
        id: "__virtual_canvas_zone__".to_string(),
        sort_order: 0,
        kind: ZoneKindNorm::Polygon { points: pts },
        area_norm,
        centroid_norm,
        target_fill_ratio: 0.72,
    }
}

impl ZoneNormGeom {
    fn project_to_world(
        &self,
        ref_origin: Vec2,
        world_w: f64,
        world_h: f64,
        _growth_direction: &str,
    ) -> ZoneWorldGeom {
        let map_pt = |p: Vec2| Vec2::new(ref_origin.x + p.x * world_w, ref_origin.y + p.y * world_h);
        let centroid = map_pt(self.centroid_norm);
        let base_dim = world_w.min(world_h);
        let world_zone_area = self.area_norm * world_w * world_h * self.target_fill_ratio;

        match &self.kind {
            ZoneKindNorm::Polygon { points } => {
                let poly: Vec<Vec2> = points.iter().map(|&p| map_pt(p)).collect();
                let (mut min_x, mut min_y, mut max_x, mut max_y) =
                    (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                for p in &poly {
                    min_x = min_x.min(p.x);
                    min_y = min_y.min(p.y);
                    max_x = max_x.max(p.x);
                    max_y = max_y.max(p.y);
                }
                ZoneWorldGeom {
                    id: self.id.clone(),
                    sort_order: self.sort_order,
                    centroid,
                    bbox_min: Vec2::new(min_x, min_y),
                    bbox_max: Vec2::new(max_x, max_y),
                    capacity_area: world_zone_area.max(10_000.0),
                    poly_world: Some(poly),
                    sector_world: None,
                }
            }
            ZoneKindNorm::CircleSector {
                center,
                inner_r,
                outer_r,
                start_deg,
                end_deg,
            } => {
                let cw = map_pt(*center);
                let r_in = *inner_r * base_dim;
                let r_out = *outer_r * base_dim;
                // Konservative Welt-BBox für schnelle Scanline-Rasterung
                ZoneWorldGeom {
                    id: self.id.clone(),
                    sort_order: self.sort_order,
                    centroid,
                    bbox_min: Vec2::new(cw.x - r_out, cw.y - r_out),
                    bbox_max: Vec2::new(cw.x + r_out, cw.y + r_out),
                    capacity_area: world_zone_area.max(10_000.0),
                    poly_world: None,
                    sector_world: Some((cw, r_in, r_out, *start_deg, *end_deg)),
                }
            }
        }
    }
}

fn closest_point_on_segment(p: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let ab_x = b.x - a.x;
    let ab_y = b.y - a.y;
    let len_sq = ab_x * ab_x + ab_y * ab_y;
    if len_sq < 1e-12 {
        return a;
    }
    let t = (((p.x - a.x) * ab_x + (p.y - a.y) * ab_y) / len_sq).clamp(0.0, 1.0);
    Vec2::new(a.x + t * ab_x, a.y + t * ab_y)
}

fn point_in_polygon(pt: Vec2, poly: &[Vec2]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let pi = poly[i];
        let pj = poly[j];
        let intersect = ((pi.y > pt.y) != (pj.y > pt.y))
            && (pt.x < (pj.x - pi.x) * (pt.y - pi.y) / (pj.y - pi.y + 1e-12) + pi.x);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn angle_in_arc(deg: f64, start_deg: f64, span_deg: f64) -> bool {
    if span_deg.abs() >= 359.5 {
        return true;
    }
    let mut rel = (deg - start_deg) % 360.0;
    if rel < 0.0 {
        rel += 360.0;
    }
    let mut s = span_deg % 360.0;
    if s < 0.0 {
        s += 360.0;
    }
    rel <= s + 1e-6
}

impl ZoneWorldGeom {
    fn contains_point(&self, pt: Vec2) -> bool {
        if let Some(ref poly) = self.poly_world {
            return point_in_polygon(pt, poly);
        }
        if let Some((cw, r_in, r_out, start_deg, end_deg)) = self.sector_world {
            let dx = pt.x - cw.x;
            let dy = pt.y - cw.y;
            let r = dx.hypot(dy);
            if r < r_in - 1e-4 || r > r_out + 1e-4 {
                return false;
            }
            let deg = dy.atan2(dx).to_degrees();
            return angle_in_arc(deg, start_deg, end_deg - start_deg);
        }
        true
    }

    /// Liefert den nächsten Punkt auf bzw. leicht innerhalb der Zonengrenze (für Containment-Kräfte).
    fn closest_boundary_point(&self, pt: Vec2) -> Vec2 {
        if let Some(ref poly) = self.poly_world {
            let n = poly.len();
            if n < 2 {
                return self.centroid;
            }
            let mut best = poly[0];
            let mut best_d2 = f64::INFINITY;
            for i in 0..n {
                let cand = closest_point_on_segment(pt, poly[i], poly[(i + 1) % n]);
                let d2 = (cand.x - pt.x).powi(2) + (cand.y - pt.y).powi(2);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best = cand;
                }
            }
            // Minimal nach innen zum Schwerpunkt ziehen, damit OBB-Ecken sicher im Polygon landen
            let to_center = Vec2::new(self.centroid.x - best.x, self.centroid.y - best.y).normalized();
            return Vec2::new(best.x + to_center.x * 4.0, best.y + to_center.y * 4.0);
        }
        if let Some((cw, r_in, r_out, start_deg, end_deg)) = self.sector_world {
            let dx = pt.x - cw.x;
            let dy = pt.y - cw.y;
            let r = dx.hypot(dy);
            let span = end_deg - start_deg;
            let mut deg = dy.atan2(dx).to_degrees();
            if !angle_in_arc(deg, start_deg, span) && span.abs() < 359.5 {
                let d_start = normalize_angle_deg(deg - start_deg).abs();
                let d_end = normalize_angle_deg(deg - end_deg).abs();
                deg = if d_start < d_end {
                    start_deg + 1.5
                } else {
                    end_deg - 1.5
                };
            }
            let clamped_r = r.clamp(r_in + 4.0, (r_out - 4.0).max(r_in + 4.0));
            let rad = deg.to_radians();
            return Vec2::new(cw.x + clamped_r * rad.cos(), cw.y + clamped_r * rad.sin());
        }
        self.centroid
    }

    /// Berechnet Schnitt-Intervalle [x_start, x_end] einer horizontalen Scanline bei `y`.
    fn horizontal_chords_at_y(&self, y: f64) -> Vec<(f64, f64)> {
        if let Some(ref poly) = self.poly_world {
            let mut xs = Vec::new();
            let n = poly.len();
            for i in 0..n {
                let p0 = poly[i];
                let p1 = poly[(i + 1) % n];
                if (p0.y <= y && p1.y > y) || (p1.y <= y && p0.y > y) {
                    let t = (y - p0.y) / (p1.y - p0.y);
                    xs.push(p0.x + t * (p1.x - p0.x));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mut spans = Vec::new();
            for pair in xs.chunks_exact(2) {
                if pair[1] > pair[0] + 1.0 {
                    spans.push((pair[0], pair[1]));
                }
            }
            return spans;
        }
        if let Some((cw, r_in, r_out, start_deg, end_deg)) = self.sector_world {
            let dy = y - cw.y;
            if dy.abs() >= r_out {
                return Vec::new();
            }
            let x_out = (r_out * r_out - dy * dy).sqrt();
            let raw_spans = if dy.abs() < r_in {
                let x_in = (r_in * r_in - dy * dy).sqrt();
                vec![(cw.x - x_out, cw.x - x_in), (cw.x + x_in, cw.x + x_out)]
            } else {
                vec![(cw.x - x_out, cw.x + x_out)]
            };
            if (end_deg - start_deg).abs() >= 359.5 {
                return raw_spans;
            }
            // Sektor-Winkelfilter per feinem Sampling
            let mut filtered = Vec::new();
            for (x0, x1) in raw_spans {
                let steps = ((x1 - x0) / 16.0).ceil().clamp(8.0, 64.0) as usize;
                let mut cur_start: Option<f64> = None;
                for s in 0..=steps {
                    let x = x0 + (x1 - x0) * (s as f64 / steps as f64);
                    let inside = self.contains_point(Vec2::new(x, y));
                    match (inside, cur_start) {
                        (true, None) => cur_start = Some(x),
                        (false, Some(st)) => {
                            if x - st > 2.0 {
                                filtered.push((st, x));
                            }
                            cur_start = None;
                        }
                        _ => {}
                    }
                }
                if let Some(st) = cur_start {
                    if x1 - st > 2.0 {
                        filtered.push((st, x1));
                    }
                }
            }
            return filtered;
        }
        Vec::new()
    }
}

// ============================================================================
// Kachelmetrik-Schätzung (gespiegelt zu cardMetrics.ts) & Genealogie-Graph
// ============================================================================

#[derive(Debug, Clone, Copy)]
struct ProfileSpec {
    card_width: f64,
    h_pad: f64,
    v_pad: f64,
    name_font_px: f64,
    meta_font_px: f64,
    line_h_name: f64,
    line_h_meta: f64,
}

fn profile_spec(profile: &str) -> ProfileSpec {
    match profile {
        "detail" => ProfileSpec {
            card_width: 184.0,
            h_pad: 9.0,
            v_pad: 12.0,
            name_font_px: 12.0,
            meta_font_px: 10.0,
            line_h_name: 15.0,
            line_h_meta: 13.0,
        },
        "compact_years" => ProfileSpec {
            card_width: 136.0,
            h_pad: 6.0,
            v_pad: 10.0,
            name_font_px: 11.0,
            meta_font_px: 9.0,
            line_h_name: 13.0,
            line_h_meta: 11.5,
        },
        "narrow" => ProfileSpec {
            card_width: 112.0,
            h_pad: 5.0,
            v_pad: 8.0,
            name_font_px: 10.0,
            meta_font_px: 8.5,
            line_h_name: 12.0,
            line_h_meta: 11.0,
        },
        _ => ProfileSpec {
            card_width: 170.0,
            h_pad: 8.0,
            v_pad: 12.0,
            name_font_px: 11.5,
            meta_font_px: 9.5,
            line_h_name: 14.0,
            line_h_meta: 12.5,
        },
    }
}

fn effective_card_config(doc: &DesignDocumentDto) -> CardDisplayConfigDto {
    if let Some(ref cfg) = doc.card_display_config {
        return cfg.clone();
    }
    serde_json::from_str::<CardDisplayConfigDto>(&doc.card_config_json).unwrap_or_default()
}

fn approx_wrapped_line_count(text: &str, max_width: f64, font_px: f64, bold: bool) -> usize {
    let clean = text.trim();
    if clean.is_empty() {
        return 0;
    }
    let avg_char_w = font_px * if bold { 0.56 } else { 0.52 };
    let max_chars = (max_width / avg_char_w).floor().max(4.0) as usize;
    let mut lines = 1usize;
    let mut col = 0usize;
    for word in clean.split_whitespace() {
        let wl = word.chars().count();
        if col == 0 {
            if wl > max_chars {
                let extra = wl.div_ceil(max_chars);
                lines += extra.saturating_sub(1);
                col = wl % max_chars;
                if col == 0 {
                    col = max_chars;
                }
            } else {
                col = wl;
            }
        } else if col + 1 + wl <= max_chars {
            col += 1 + wl;
        } else {
            lines += 1;
            col = wl.min(max_chars);
        }
    }
    lines
}

pub fn estimate_card_dimensions(
    person: &Person,
    person_by_id: &HashMap<&str, &Person>,
    profile: &str,
    cfg: &CardDisplayConfigDto,
    stammahn_id: &str,
) -> (f64, f64) {
    let spec = profile_spec(profile);
    let inner_w = (spec.card_width - spec.h_pad * 2.0 - 5.0).max(40.0);
    let compact = cfg.dynamic_compact_height;
    let mut h = spec.v_pad + 5.0;

    let henry_code = person
        .proband_data
        .get(stammahn_id)
        .map(|d| d.henry_code.as_str())
        .unwrap_or("");
    let generation = person
        .proband_data
        .get(stammahn_id)
        .map(|d| d.generation)
        .unwrap_or(0);

    if (cfg.show_henry_id && !henry_code.is_empty())
        || (cfg.show_generation && generation > 0)
        || !compact
    {
        h += 18.0;
    }

    if cfg.show_person_name {
        let name = format!(
            "{} {}",
            person.given_name.as_deref().unwrap_or(""),
            person.surname.as_deref().unwrap_or("")
        );
        let name_str = if name.trim().is_empty() { "N.N." } else { name.trim() };
        let lines = approx_wrapped_line_count(name_str, inner_w, spec.name_font_px, cfg.line2_bold)
            .max(1);
        let lh = spec.line_h_name.max((spec.name_font_px * 1.25).ceil());
        h += lines as f64 * lh + 2.0;
    }

    let mut life_chunks: Vec<String> = Vec::new();
    let b_date = if cfg.show_birth_date {
        person.birth_date.as_deref().unwrap_or("").trim()
    } else {
        ""
    };
    let b_place = if cfg.show_birth_place {
        person.birth_place.as_deref().unwrap_or("").trim()
    } else {
        ""
    };
    if !b_date.is_empty() || !b_place.is_empty() {
        life_chunks.push(format!("* {} ({})", b_date, b_place));
    }

    let d_date = if cfg.show_death_date {
        person.death_date.as_deref().unwrap_or("").trim()
    } else {
        ""
    };
    let d_place = if cfg.show_death_place {
        person.death_place.as_deref().unwrap_or("").trim()
    } else {
        ""
    };
    if !d_date.is_empty() || !d_place.is_empty() {
        life_chunks.push(format!("† {} ({})", d_date, d_place));
    }

    if cfg.show_chr_date || cfg.show_chr_place {
        if person.gedcom_extra.get("CHR").is_some() || person.gedcom_extra.get("BAPM").is_some() {
            life_chunks.push("~ Taufe".to_string());
        }
    }

    let mut life_lines = 0usize;
    if !life_chunks.is_empty() {
        if cfg.life_dates_layout == "single" {
            life_lines = approx_wrapped_line_count(
                &life_chunks.join(", "),
                inner_w,
                spec.meta_font_px,
                cfg.line3_bold,
            );
        } else {
            for ch in &life_chunks {
                life_lines += approx_wrapped_line_count(ch, inner_w, spec.meta_font_px, cfg.line3_bold);
            }
        }
    }
    if cfg.show_occupation && person.gedcom_extra.get("OCCU").is_some() {
        life_lines += 1;
    }

    let meta_lh = spec.line_h_meta.max((spec.meta_font_px * 1.28).ceil());
    if life_lines > 0 {
        h += life_lines as f64 * meta_lh + (life_lines.saturating_sub(1)) as f64 + 2.0;
    } else if !compact {
        h += meta_lh + 2.0;
    }

    let show_any_marriage = cfg.show_spouse_name
        || cfg.show_marriage_counter
        || cfg.show_marriage_date
        || cfg.show_marriage_place
        || cfg.show_divorce
        || cfg.show_spouse_birth_date
        || cfg.show_spouse_birth_place
        || cfg.show_spouse_death_date
        || cfg.show_spouse_death_place
        || cfg.show_spouse_henry_id;

    if show_any_marriage && !person.spouses.is_empty() {
        h += 5.0 + (person.spouses.len().saturating_sub(1)) as f64 * 2.0;
        let sp_hdr_lh = spec.line_h_meta.max((spec.meta_font_px * 1.25).ceil());
        let sp_dt_lh = (spec.line_h_meta - 1.0).max(((spec.meta_font_px - 0.5) * 1.25).ceil());

        for sp in &person.spouses {
            let mut sp_h = 0.0;
            let partner = person_by_id.get(sp.id.as_str()).copied();
            let mut header_txt = String::new();
            if cfg.show_marriage_counter {
                header_txt.push_str("1. ");
            }
            if cfg.show_spouse_henry_id {
                if let Some(pt) = partner {
                    if let Some(pd) = pt.proband_data.get(stammahn_id) {
                        if !pd.henry_code.is_empty() {
                            header_txt.push_str(&format!("[{}] ", pd.henry_code));
                        }
                    }
                }
            }
            if cfg.show_spouse_name {
                if let Some(pt) = partner {
                    header_txt.push_str(&format!(
                        "{} {}",
                        pt.given_name.as_deref().unwrap_or(""),
                        pt.surname.as_deref().unwrap_or("")
                    ));
                }
            }
            let has_header = !header_txt.trim().is_empty();
            if has_header {
                let n_lines = approx_wrapped_line_count(
                    &header_txt,
                    inner_w,
                    spec.meta_font_px,
                    cfg.line4_bold,
                )
                .max(1);
                sp_h += n_lines as f64 * sp_hdr_lh;
            }

            let mut date_chunks = Vec::new();
            if cfg.show_marriage_date && sp.date.as_deref().is_some_and(|s| !s.is_empty()) {
                date_chunks.push(sp.date.clone().unwrap_or_default());
            }
            if cfg.show_marriage_place && sp.place.as_deref().is_some_and(|s| !s.is_empty()) {
                date_chunks.push(sp.place.clone().unwrap_or_default());
            }
            if cfg.show_divorce && (sp.is_divorced || sp.divorce_date.as_deref().is_some_and(|s| !s.is_empty())) {
                date_chunks.push(sp.divorce_date.clone().unwrap_or_else(|| "o|o".to_string()));
            }
            if let Some(pt) = partner {
                if (cfg.show_spouse_birth_date && pt.birth_date.is_some())
                    || (cfg.show_spouse_birth_place && pt.birth_place.is_some())
                {
                    date_chunks.push(format!(
                        "* {} {}",
                        pt.birth_date.as_deref().unwrap_or(""),
                        pt.birth_place.as_deref().unwrap_or("")
                    ));
                }
                if (cfg.show_spouse_death_date && pt.death_date.is_some())
                    || (cfg.show_spouse_death_place && pt.death_place.is_some())
                {
                    date_chunks.push(format!(
                        "† {} {}",
                        pt.death_date.as_deref().unwrap_or(""),
                        pt.death_place.as_deref().unwrap_or("")
                    ));
                }
            }

            if !date_chunks.is_empty() {
                if has_header {
                    sp_h += 1.0;
                }
                if cfg.life_dates_layout == "single" {
                    let l = approx_wrapped_line_count(
                        &date_chunks.join(", "),
                        inner_w,
                        spec.meta_font_px - 0.5,
                        cfg.line5_bold,
                    )
                    .max(1);
                    sp_h += l as f64 * sp_dt_lh;
                } else {
                    let mut cnt = 0usize;
                    for d in &date_chunks {
                        cnt += approx_wrapped_line_count(
                            d,
                            inner_w,
                            spec.meta_font_px - 0.5,
                            cfg.line5_bold,
                        )
                        .max(1);
                    }
                    sp_h += cnt as f64 * sp_dt_lh + date_chunks.len().saturating_sub(1) as f64;
                }
            }
            h += sp_h.max(14.0) + 2.0;
        }
    }

    let min_h = if profile == "narrow" { 40.0 } else { 46.0 };
    (spec.card_width, h.max(min_h).ceil())
}

struct DocGraphData {
    visible_ids: Vec<String>,
    parent_of: HashMap<String, Option<String>>,
    children_of: HashMap<String, Vec<String>>,
    card_dims: HashMap<String, (f64, f64)>,
    local_card_pos: HashMap<String, (f64, f64)>,
    local_frame: (f64, f64, f64, f64), // (min_x, min_y, width, height)
    pivot: (f64, f64),
}

/// Erzeugt über `petgraph::DiGraph` die hierarchische Struktur & lokale Geometrie eines Dokuments
/// (wird genutzt für Headless-Tests sowie als Fallback, wenn der Frontend-Canvas keine Hints übergibt).
fn build_doc_graph_and_local_layout(
    doc: &DesignDocumentDto,
    person_by_id: &HashMap<&str, &Person>,
    stammahn_id: &str,
    sub_documents: &HashMap<String, DesignDocumentDto>,
    stop_at_mounted_subtrees: bool,
) -> DocGraphData {
    let mut graph: DiGraph<String, ()> = DiGraph::new();
    let mut node_by_id: HashMap<String, NodeIndex> = HashMap::new();
    let mut hidden_ids: HashSet<String> = HashSet::new();
    for pr in &doc.person_rules {
        if pr.is_hidden && pr.person_id != doc.root_person_id {
            hidden_ids.insert(pr.person_id.clone());
        }
    }

    let mut mounted_caps: HashSet<String> = HashSet::new();
    let mut mounted_inline: HashSet<String> = HashSet::new();
    if stop_at_mounted_subtrees {
        for sm in &doc.subtree_mounts {
            if sub_documents.contains_key(&sm.sub_document_id) {
                if sm.display_mode == "capsule" {
                    mounted_caps.insert(sm.anchor_person_id.clone());
                } else {
                    mounted_inline.insert(sm.anchor_person_id.clone());
                }
            }
        }
    }

    let mut level_of: HashMap<String, usize> = HashMap::new();
    let mut parent_of: HashMap<String, Option<String>> = HashMap::new();
    let mut children_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut visible_ids: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    if person_by_id.contains_key(doc.root_person_id.as_str()) {
        let mut q = VecDeque::new();
        q.push_back((doc.root_person_id.clone(), 1usize, None::<String>));
        while let Some((pid, lvl, par_id)) = q.pop_front() {
            if !seen.insert(pid.clone()) {
                continue;
            }
            visible_ids.push(pid.clone());
            level_of.insert(pid.clone(), lvl);
            parent_of.insert(pid.clone(), par_id.clone());

            let idx = *node_by_id
                .entry(pid.clone())
                .or_insert_with(|| graph.add_node(pid.clone()));
            if let Some(ref par) = par_id {
                let pidx = *node_by_id
                    .entry(par.clone())
                    .or_insert_with(|| graph.add_node(par.clone()));
                graph.add_edge(pidx, idx, ());
                children_of.entry(par.clone()).or_default().push(pid.clone());
            }

            if stop_at_mounted_subtrees
                && pid != doc.root_person_id
                && (mounted_caps.contains(&pid) || mounted_inline.contains(&pid))
            {
                // Unterbäume werden durch ihr Subbaum-Dokument bzw. ihre Kapsel repräsentiert
                continue;
            }

            if let Some(&p) = person_by_id.get(pid.as_str()) {
                let mut kids = p.children_ids.clone();
                if kids.is_empty() {
                    for cand in person_by_id.values() {
                        if cand.parent_ids.iter().any(|x| x == &pid) {
                            kids.push(cand.id.clone());
                        }
                    }
                }
                kids.sort();
                kids.dedup();
                for cid in kids {
                    if !hidden_ids.contains(&cid) && person_by_id.contains_key(cid.as_str()) {
                        q.push_back((cid, lvl + 1, Some(pid.clone())));
                    }
                }
            }
        }
    }

    let cfg = effective_card_config(doc);
    let mut card_dims: HashMap<String, (f64, f64)> = HashMap::new();
    for pid in &visible_ids {
        if let Some(&p) = person_by_id.get(pid.as_str()) {
            card_dims.insert(
                pid.clone(),
                estimate_card_dimensions(
                    p,
                    person_by_id,
                    &doc.card_density_profile,
                    &cfg,
                    stammahn_id,
                ),
            );
        } else {
            card_dims.insert(pid.clone(), (170.0, 68.0));
        }
    }

    // Kompakte Post-Order X-Anordnung nach Generationsebenen entlang petgraph-Struktur
    let mut by_level: HashMap<usize, Vec<String>> = HashMap::new();
    let mut max_lvl = 1usize;
    let mut row_h: HashMap<usize, f64> = HashMap::new();
    for pid in &visible_ids {
        let lvl = *level_of.get(pid).unwrap_or(&1);
        max_lvl = max_lvl.max(lvl);
        by_level.entry(lvl).or_default().push(pid.clone());
        let h = card_dims.get(pid).map(|d| d.1).unwrap_or(68.0);
        let entry = row_h.entry(lvl).or_insert(64.0);
        *entry = entry.max(h);
    }

    // Y-Positionen (bottom_up vs top_down)
    let mut level_y: HashMap<usize, f64> = HashMap::new();
    let mut cursor_y = 60.0;
    let level_order: Vec<usize> = if doc.growth_direction == "top_down" {
        (1..=max_lvl).collect()
    } else {
        (1..=max_lvl).rev().collect()
    };
    for lvl in level_order {
        level_y.insert(lvl, cursor_y);
        cursor_y += row_h.get(&lvl).copied().unwrap_or(68.0) + 64.0;
    }

    // BFS-Order pro Ebene halten und sauber nebeneinander ohne Überlappung platzieren
    let mut local_card_pos: HashMap<String, (f64, f64)> = HashMap::new();
    let mut max_row_width = 180.0f64;
    let gap_x = 18.0;
    for (&_lvl, ids) in &by_level {
        let mut total_w = 0.0;
        for (idx, pid) in ids.iter().enumerate() {
            total_w += card_dims.get(pid).map(|d| d.0).unwrap_or(170.0);
            if idx + 1 < ids.len() {
                total_w += gap_x;
            }
        }
        max_row_width = max_row_width.max(total_w);
    }

    for (lvl, ids) in &by_level {
        let mut total_w = 0.0;
        for (idx, pid) in ids.iter().enumerate() {
            total_w += card_dims.get(pid).map(|d| d.0).unwrap_or(170.0);
            if idx + 1 < ids.len() {
                total_w += gap_x;
            }
        }
        let mut cx = 100.0 + (max_row_width - total_w) * 0.5;
        let cy = *level_y.get(lvl).unwrap_or(&60.0);
        for pid in ids {
            let (w, _h) = card_dims.get(pid).copied().unwrap_or((170.0, 68.0));
            local_card_pos.insert(pid.clone(), (cx, cy));
            cx += w + gap_x;
        }
    }

    let (mut min_x, mut min_y, mut max_x, mut max_y) =
        (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for pid in &visible_ids {
        if let (Some(&(x, y)), Some(&(w, h))) = (local_card_pos.get(pid), card_dims.get(pid)) {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x + w);
            max_y = max_y.max(y + h);
        }
    }
    if !min_x.is_finite() {
        min_x = 100.0;
        min_y = 60.0;
        max_x = 280.0;
        max_y = 140.0;
    }

    let frame_x = min_x - 22.0;
    let frame_y = min_y - 18.0;
    let frame_w = (max_x - min_x + 44.0).max(120.0);
    let frame_h = (max_y - min_y + 36.0).max(80.0);

    let pivot = if let (Some(&(ax, ay)), Some(&(aw, ah))) = (
        local_card_pos.get(&doc.root_person_id),
        card_dims.get(&doc.root_person_id),
    ) {
        (ax + aw * 0.5, ay + ah * 0.5)
    } else {
        (frame_x + frame_w * 0.5, frame_y + frame_h * 0.5)
    };

    // Entfernt ungenutzte `level_of` Abfrage-Strukturfelder und prüft petgraph
    let _edge_cnt = graph.edge_count();

    DocGraphData {
        visible_ids,
        parent_of,
        children_of,
        card_dims,
        local_card_pos,
        local_frame: (frame_x, frame_y, frame_w, frame_h),
        pivot,
    }
}

// ============================================================================
// Subbaum-Container Solver (Skalierung, FFD-Packing, OBB Force-Relaxation)
// ============================================================================

#[derive(Debug, Clone)]
struct SubtreeSolverItem {
    anchor_person_id: String,
    parent_in_master_id: Option<String>,
    parent_subtree_anchor: Option<String>,
    base_frame: (f64, f64, f64, f64), // (local_x, local_y, w, h) inkl. Padded Frame (+20, +36 wie Canvas)
    base_pivot: Vec2,
    name_font_px: f64,
    is_pinned: bool,
    explicit_zone_id: Option<String>,
    assigned_zone_idx: usize,
    assignment_reason: String,
    // Aktuelle Solver-Transformations-Variablen:
    scale: f64,
    rotation_deg: f64,
    world_center: Vec2,
    initial_parent_order: usize,
}

impl SubtreeSolverItem {
    /// Offset zwischen Rahmen-Mittelpunkt und Pivot in lokal skalierten/rotierten Koordinaten,
    /// abgeleitet aus `frame.x - 10 .. frame.x + frame.width + 10` (Canvas & Export identisch).
    fn pivot_to_box_center_local(&self) -> Vec2 {
        let bx = self.base_frame.0 - 10.0 + (self.base_frame.2 + 20.0) * 0.5;
        let by = self.base_frame.1 - 26.0 + (self.base_frame.3 + 36.0) * 0.5;
        Vec2::new(bx - self.base_pivot.x, by - self.base_pivot.y)
    }

    fn current_obb(&self) -> Obb2D {
        let half_w = (self.base_frame.2 + 20.0) * 0.5 * self.scale;
        let half_h = (self.base_frame.3 + 36.0) * 0.5 * self.scale;
        Obb2D {
            center: self.world_center,
            half_extents: Vec2::new(half_w, half_h),
            rotation_deg: self.rotation_deg,
        }
    }

    fn world_pivot_from_box_center(&self) -> Vec2 {
        let delta = self.pivot_to_box_center_local();
        let rad = self.rotation_deg.to_radians();
        let c = rad.cos();
        let s = rad.sin();
        let rx = (delta.x * c - delta.y * s) * self.scale;
        let ry = (delta.x * s + delta.y * c) * self.scale;
        Vec2::new(self.world_center.x - rx, self.world_center.y - ry)
    }

    fn box_center_from_world_pivot(&self, world_pivot: Vec2) -> Vec2 {
        let delta = self.pivot_to_box_center_local();
        let rad = self.rotation_deg.to_radians();
        let c = rad.cos();
        let s = rad.sin();
        let rx = (delta.x * c - delta.y * s) * self.scale;
        let ry = (delta.x * s + delta.y * c) * self.scale;
        Vec2::new(world_pivot.x + rx, world_pivot.y + ry)
    }
}

fn harmonize_subtree_scales(
    items: &mut [SubtreeSolverItem],
    master_font_px: f64,
    harmonization: &CardScaleHarmonizationDto,
    zones_world_at_unit_scale: &[ZoneWorldGeom],
    avg_area_per_item_hint: f64,
) -> (f64, f64) {
    let min_font = harmonization.min_name_font_size_px.clamp(5.0, 32.0);
    let min_rel = harmonization.min_relative_scale.clamp(0.25, 2.0);
    let max_rel = harmonization.max_relative_scale.max(min_rel).clamp(0.25, 4.0);

    let legibility_floor_master = (min_font / master_font_px.max(4.0)).max(0.25);
    let mut legibility_floor_all = legibility_floor_master;

    let mut desired_scales: Vec<f64> = Vec::with_capacity(items.len());
    let mut base_areas: Vec<f64> = Vec::with_capacity(items.len());
    for item in items.iter() {
        let floor_i = (min_font / item.name_font_px.max(4.0)).max(0.25);
        legibility_floor_all = legibility_floor_all.max(floor_i);

        let w = (item.base_frame.2 + 20.0).max(80.0);
        let h = (item.base_frame.3 + 36.0).max(60.0);
        let area_i = w * h;
        base_areas.push(area_i);

        let zone_cap = zones_world_at_unit_scale
            .get(item.assigned_zone_idx)
            .map(|z| z.capacity_area)
            .unwrap_or(avg_area_per_item_hint.max(area_i));
        let fit = (zone_cap / area_i.max(1.0)).sqrt().clamp(0.4, 2.2);
        desired_scales.push(fit);
    }

    let master_scale = match harmonization.mode.as_str() {
        "locked_uniform" => {
            let uniform = if items.is_empty() {
                1.0_f64.max(legibility_floor_master)
            } else {
                1.0_f64.max(legibility_floor_all)
            };
            for item in items.iter_mut() {
                if !item.is_pinned {
                    item.scale = uniform;
                }
            }
            uniform
        }
        "bounded_ratio" => {
            for (idx, item) in items.iter_mut().enumerate() {
                if item.is_pinned {
                    continue;
                }
                let floor_i = (min_font / item.name_font_px.max(4.0)).max(0.25);
                let low = min_rel.max(floor_i);
                let high = max_rel.max(low);
                item.scale = desired_scales[idx].clamp(low, high);
            }
            let min_assigned = items
                .iter()
                .filter(|x| !x.is_pinned)
                .map(|x| x.scale)
                .fold(f64::INFINITY, f64::min);
            let allowed_ratio = (max_rel / min_rel.max(0.1)).max(1.0);
            if min_assigned.is_finite() {
                let cap_max = min_assigned * allowed_ratio;
                for item in items.iter_mut() {
                    if !item.is_pinned {
                        let floor_i = (min_font / item.name_font_px.max(4.0)).max(0.25);
                        item.scale = item.scale.min(cap_max).max(floor_i);
                    }
                }
            }
            1.0_f64.clamp(min_rel.max(legibility_floor_master), max_rel.max(legibility_floor_master))
        }
        _ => {
            // "independent_fit"
            for (idx, item) in items.iter_mut().enumerate() {
                if item.is_pinned {
                    continue;
                }
                let floor_i = (min_font / item.name_font_px.max(4.0)).max(0.25);
                item.scale = desired_scales[idx].clamp(floor_i, 2.5_f64.max(floor_i));
            }
            1.0_f64.max(legibility_floor_master)
        }
    };

    // Recompute scaled container area & required world scale
    let total_scaled_area: f64 = items
        .iter()
        .enumerate()
        .map(|(i, it)| base_areas[i] * it.scale * it.scale)
        .sum();
    (master_scale, total_scaled_area)
}

fn assign_subtrees_to_zones(
    items: &mut [SubtreeSolverItem],
    zones: &[ZoneWorldGeom],
    parent_anchor_pos: &HashMap<String, Vec2>,
    fallback_root_pos: Vec2,
) {
    if zones.is_empty() {
        return;
    }
    let zone_idx_by_id: HashMap<&str, usize> = zones
        .iter()
        .enumerate()
        .map(|(idx, z)| (z.id.as_str(), idx))
        .collect();
    let mut used_area: Vec<f64> = vec![0.0; zones.len()];

    let item_area = |it: &SubtreeSolverItem| -> f64 {
        (it.base_frame.2 + 28.0) * (it.base_frame.3 + 44.0) * it.scale * it.scale
    };

    // 1. Explizite Zonen-Bindungen & gepinnte Container verbuchen
    let mut by_anchor_idx: HashMap<String, usize> = HashMap::new();
    for (idx, item) in items.iter().enumerate() {
        by_anchor_idx.insert(item.anchor_person_id.clone(), idx);
    }

    for item in items.iter_mut() {
        if let Some(ref zid) = item.explicit_zone_id {
            if let Some(&z_idx) = zone_idx_by_id.get(zid.as_str()) {
                item.assigned_zone_idx = z_idx;
                item.assignment_reason = if item.is_pinned {
                    "pinned".to_string()
                } else {
                    "explicit".to_string()
                };
                used_area[z_idx] += item_area(item);
                continue;
            }
        }
        if item.is_pinned {
            // Finde nächstliegende Zielzone zum gepinnten Zentrum
            let mut best_z = 0usize;
            let mut best_d2 = f64::INFINITY;
            for (z_idx, z) in zones.iter().enumerate() {
                if z.contains_point(item.world_center) {
                    best_z = z_idx;
                    break;
                }
                let d2 = (z.centroid.x - item.world_center.x).powi(2)
                    + (z.centroid.y - item.world_center.y).powi(2);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best_z = z_idx;
                }
            }
            item.assigned_zone_idx = best_z;
            item.assignment_reason = "pinned".to_string();
            used_area[best_z] += item_area(item);
        }
    }

    // 2. Vererbung entlang nächstem zugeordnetem Eltern-Subbaum
    let mut unresolved: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, it)| it.assignment_reason.is_empty())
        .map(|(i, _)| i)
        .collect();

    let mut inherited_indices = Vec::new();
    for &idx in &unresolved {
        let mut cursor = items[idx].parent_subtree_anchor.clone();
        let mut hops = 0usize;
        let mut found_zone: Option<usize> = None;
        while let Some(par_anchor) = cursor {
            hops += 1;
            if hops > 32 {
                break;
            }
            if let Some(&p_idx) = by_anchor_idx.get(&par_anchor) {
                if !items[p_idx].assignment_reason.is_empty() {
                    found_zone = Some(items[p_idx].assigned_zone_idx);
                    break;
                }
                cursor = items[p_idx].parent_subtree_anchor.clone();
            } else {
                break;
            }
        }
        if let Some(z_idx) = found_zone {
            let area = item_area(&items[idx]);
            if used_area[z_idx] + area <= zones[z_idx].capacity_area * 1.12 {
                items[idx].assigned_zone_idx = z_idx;
                items[idx].assignment_reason = "inherited".to_string();
                used_area[z_idx] += area;
                inherited_indices.push(idx);
            }
        }
    }
    unresolved.retain(|idx| !inherited_indices.contains(idx));

    // 3. First-Fit Decreasing (absteigend nach OBB-Fläche) nach Priorität, Restkapazität & Eltern-Distanz
    unresolved.sort_by(|&a, &b| {
        item_area(&items[b])
            .partial_cmp(&item_area(&items[a]))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for idx in unresolved {
        let area = item_area(&items[idx]);
        let parent_pos = items[idx]
            .parent_in_master_id
            .as_ref()
            .and_then(|pid| parent_anchor_pos.get(pid).copied())
            .unwrap_or(fallback_root_pos);

        let mut best_capacity_z: Option<(usize, f64)> = None;
        for (z_idx, z) in zones.iter().enumerate() {
            if used_area[z_idx] + area <= z.capacity_area {
                let dist = ((z.centroid.x - parent_pos.x).powi(2)
                    + (z.centroid.y - parent_pos.y).powi(2))
                .sqrt();
                let score = dist + z.sort_order.max(0) as f64 * 120.0;
                if best_capacity_z.is_none_or(|(_, s)| score < s) {
                    best_capacity_z = Some((z_idx, score));
                }
            }
        }

        if let Some((z_idx, _)) = best_capacity_z {
            items[idx].assigned_zone_idx = z_idx;
            items[idx].assignment_reason = "ffd_capacity".to_string();
            used_area[z_idx] += area;
        } else {
            // 4. Overflow-Fallback auf Zone mit dem geringsten Füllstand
            let mut best_overflow = 0usize;
            let mut best_fill = f64::INFINITY;
            for (z_idx, z) in zones.iter().enumerate() {
                let fill = used_area[z_idx] / z.capacity_area.max(1.0);
                let dist_tie = ((z.centroid.x - parent_pos.x).powi(2)
                    + (z.centroid.y - parent_pos.y).powi(2))
                .sqrt()
                    * 1e-5;
                let metric = fill + dist_tie;
                if metric < best_fill {
                    best_fill = metric;
                    best_overflow = z_idx;
                }
            }
            items[idx].assigned_zone_idx = best_overflow;
            items[idx].assignment_reason = "fallback_overflow".to_string();
            used_area[best_overflow] += area;
        }
    }
}

fn pack_subtrees_inside_zones(
    items: &mut [SubtreeSolverItem],
    zones: &[ZoneWorldGeom],
    padding_px: f64,
    growth_direction: &str,
) {
    let pinned_obbs: Vec<Obb2D> = items
        .iter()
        .filter(|it| it.is_pinned)
        .map(|it| it.current_obb())
        .collect();

    for (z_idx, zone) in zones.iter().enumerate() {
        let mut zone_indices: Vec<usize> = items
            .iter()
            .enumerate()
            .filter(|(_, it)| !it.is_pinned && it.assigned_zone_idx == z_idx)
            .map(|(i, _)| i)
            .collect();
        if zone_indices.is_empty() {
            continue;
        }

        // Topologische Sortierung bewahrt Geschwister-/Zweigreihenfolge gegen Linienkreuzungen
        zone_indices.sort_by_key(|&i| items[i].initial_parent_order);

        let mut placed_in_zone: Vec<Obb2D> = pinned_obbs.clone();
        let row_step = ((zone.bbox_max.y - zone.bbox_min.y) / 28.0).clamp(18.0, 48.0);
        let y_min = zone.bbox_min.y + 12.0;
        let y_max = zone.bbox_max.y - 12.0;

        for idx in zone_indices {
            let mut obb = items[idx].current_obb();
            let req_w = obb.half_extents.x * 2.0 + padding_px;
            let _req_h = obb.half_extents.y * 2.0 + padding_px;

            let mut best_pos: Option<Vec2> = None;
            let mut best_score = f64::INFINITY;

            // Scanline-Suche über gültige Zonen-Sehnen
            let mut y = y_min;
            let mut row_i = 0usize;
            while y <= y_max && row_i < 64 {
                let chords = zone.horizontal_chords_at_y(y);
                for (x0, x1) in chords {
                    if x1 - x0 < (req_w * 0.45).max(32.0) {
                        continue;
                    }
                    let step_x = (req_w * 0.35).clamp(24.0, 72.0);
                    let mut x = x0 + obb.half_extents.x.min((x1 - x0) * 0.45);
                    let end_x = (x1 - obb.half_extents.x).max(x);
                    while x <= end_x {
                        let cand = Vec2::new(x, y);
                        if zone.contains_point(cand) {
                            obb.center = cand;
                            // Strikt aufrechtes 0°-Layout (keine Container-Rotation für saubere 90°-Linien)
                            obb.rotation_deg = 0.0;
                            let hits = placed_in_zone
                                .iter()
                                .filter(|o| sat_mtv_obb(&obb, o, padding_px).is_some())
                                .count();
                            let d_cent = ((cand.x - zone.centroid.x).powi(2)
                                + (cand.y - zone.centroid.y).powi(2))
                            .sqrt();
                            let score = hits as f64 * 10_000.0 + d_cent;
                            if score < best_score {
                                best_score = score;
                                best_pos = Some(cand);
                            }
                            if hits == 0 && d_cent < req_w * 0.5 {
                                break;
                            }
                        }
                        x += step_x;
                    }
                }
                y += row_step;
                row_i += 1;
            }

            let chosen = best_pos.unwrap_or(zone.centroid);
            items[idx].world_center = chosen;
            items[idx].rotation_deg = 0.0;
            let _ = growth_direction;
            placed_in_zone.push(items[idx].current_obb());
        }
    }
}

fn count_subtree_edge_crossings(
    items: &[SubtreeSolverItem],
    parent_anchor_pos: &HashMap<String, Vec2>,
    fallback_root_pos: Vec2,
) -> usize {
    let segs: Vec<(Vec2, Vec2)> = items
        .iter()
        .map(|it| {
            let p = it
                .parent_in_master_id
                .as_ref()
                .and_then(|pid| parent_anchor_pos.get(pid).copied())
                .unwrap_or(fallback_root_pos);
            (p, it.world_pivot_from_box_center())
        })
        .collect();
    let mut crossings = 0usize;
    for i in 0..segs.len() {
        for j in (i + 1)..segs.len() {
            if segments_intersect(segs[i].0, segs[i].1, segs[j].0, segs[j].1) {
                crossings += 1;
            }
        }
    }
    crossings
}

fn relax_subtree_obbs<F>(
    items: &mut [SubtreeSolverItem],
    zones: &[ZoneWorldGeom],
    parent_anchor_pos: &HashMap<String, Vec2>,
    fallback_root_pos: Vec2,
    padding_px: f64,
    iterations: u32,
    crossing_weight: f64,
    doc_id: &str,
    on_progress: &F,
) -> usize
where
    F: Fn(DesignSolveProgressPayload),
{
    let n = items.len();
    if n == 0 {
        return 0;
    }

    let iters = iterations.clamp(15, 300);
    for iter in 0..iters {
        let cooling = 0.72 * (1.0 - (iter as f64 / (iters as f64 + 8.0)));
        let mut forces: Vec<Vec2> = vec![Vec2::new(0.0, 0.0); n];

        // 1. OBB-gegen-OBB SAT-Abstoßung (Gepinnte bleiben 100% statische Anker)
        let obbs: Vec<Obb2D> = items.iter().map(|it| it.current_obb()).collect();
        for i in 0..n {
            for j in (i + 1)..n {
                if items[i].is_pinned && items[j].is_pinned {
                    continue;
                }
                if let Some(mtv) = sat_mtv_obb(&obbs[i], &obbs[j], padding_px) {
                    if items[i].is_pinned {
                        forces[j].x -= mtv.x * 1.05;
                        forces[j].y -= mtv.y * 1.05;
                    } else if items[j].is_pinned {
                        forces[i].x += mtv.x * 1.05;
                        forces[i].y += mtv.y * 1.05;
                    } else {
                        forces[i].x += mtv.x * 0.55;
                        forces[i].y += mtv.y * 0.55;
                        forces[j].x -= mtv.x * 0.55;
                        forces[j].y -= mtv.y * 0.55;
                    }
                }
            }
        }

        // 2. Zielzonen-Ecken-Containment & leichte Eltern-Zugkraft
        for i in 0..n {
            if items[i].is_pinned {
                continue;
            }
            let z = &zones[items[i].assigned_zone_idx];
            let corners = obbs[i].corners();
            for c in corners {
                if !z.contains_point(c) {
                    let bnd = z.closest_boundary_point(c);
                    forces[i].x += (bnd.x - c.x) * 0.35;
                    forces[i].y += (bnd.y - c.y) * 0.35;
                }
            }
            if !z.contains_point(items[i].world_center) {
                let bnd = z.closest_boundary_point(items[i].world_center);
                forces[i].x += (bnd.x - items[i].world_center.x) * 0.5;
                forces[i].y += (bnd.y - items[i].world_center.y) * 0.5;
            }

            let p_pos = items[i]
                .parent_in_master_id
                .as_ref()
                .and_then(|pid| parent_anchor_pos.get(pid).copied())
                .unwrap_or(fallback_root_pos);
            let dist_p = ((p_pos.x - items[i].world_center.x).powi(2)
                + (p_pos.y - items[i].world_center.y).powi(2))
            .sqrt();
            if dist_p > 120.0 {
                let spring = 0.015 * (1.0 + (crossing_weight * 0.05).min(1.5));
                forces[i].x += (p_pos.x - items[i].world_center.x) * spring;
                forces[i].y += (p_pos.y - items[i].world_center.y) * spring;
            }
        }

        // Kräfte anwenden (max. Schritt begrenzen für Stabilität)
        for i in 0..n {
            if items[i].is_pinned {
                continue;
            }
            let step_x = (forces[i].x * cooling).clamp(-80.0, 80.0);
            let step_y = (forces[i].y * cooling).clamp(-80.0, 80.0);
            items[i].world_center.x += step_x;
            items[i].world_center.y += step_y;
        }

        // 3. Periodische Entwirrung kreuzender Eltern->Kind-Linien innerhalb derselben Zone
        if crossing_weight > 0.0 && iter % 10 == 4 {
            for i in 0..n {
                if items[i].is_pinned {
                    continue;
                }
                for j in (i + 1)..n {
                    if items[j].is_pinned
                        || items[i].assigned_zone_idx != items[j].assigned_zone_idx
                    {
                        continue;
                    }
                    let pi = items[i]
                        .parent_in_master_id
                        .as_ref()
                        .and_then(|pid| parent_anchor_pos.get(pid).copied())
                        .unwrap_or(fallback_root_pos);
                    let pj = items[j]
                        .parent_in_master_id
                        .as_ref()
                        .and_then(|pid| parent_anchor_pos.get(pid).copied())
                        .unwrap_or(fallback_root_pos);
                    let ci = items[i].world_pivot_from_box_center();
                    let cj = items[j].world_pivot_from_box_center();
                    if segments_intersect(pi, ci, pj, cj) {
                        let tmp = items[i].world_center;
                        items[i].world_center = items[j].world_center;
                        items[j].world_center = tmp;
                    }
                }
            }
        }

        if iter % 20 == 0 {
            let pct = 55 + ((iter as f64 / iters as f64) * 32.0).round() as u8;
            on_progress(DesignSolveProgressPayload {
                document_id: doc_id.to_string(),
                phase: "relaxing".to_string(),
                percent: pct.min(89),
                processed: iter as usize,
                total: iters as usize,
                message: format!("OBB-Force-Relaxation ({}/{})", iter + 1, iters),
            });
        }
    }

    // Finale reine Separations-Pässe (garantierte Überlappungsfreiheit auch gegen gepinnte Container)
    for _ in 0..18 {
        let mut any_hit = false;
        let obbs: Vec<Obb2D> = items.iter().map(|it| it.current_obb()).collect();
        let mut pushes: Vec<Vec2> = vec![Vec2::new(0.0, 0.0); n];
        for i in 0..n {
            for j in (i + 1)..n {
                if items[i].is_pinned && items[j].is_pinned {
                    continue;
                }
                if let Some(mtv) = sat_mtv_obb(&obbs[i], &obbs[j], padding_px * 0.5) {
                    any_hit = true;
                    if items[i].is_pinned {
                        pushes[j].x -= mtv.x;
                        pushes[j].y -= mtv.y;
                    } else if items[j].is_pinned {
                        pushes[i].x += mtv.x;
                        pushes[i].y += mtv.y;
                    } else {
                        pushes[i].x += mtv.x * 0.5;
                        pushes[i].y += mtv.y * 0.5;
                        pushes[j].x -= mtv.x * 0.5;
                        pushes[j].y -= mtv.y * 0.5;
                    }
                }
            }
        }
        for i in 0..n {
            if !items[i].is_pinned {
                items[i].world_center.x += pushes[i].x;
                items[i].world_center.y += pushes[i].y;
            }
        }
        if !any_hit {
            break;
        }
    }

    let final_obbs: Vec<Obb2D> = items.iter().map(|it| it.current_obb()).collect();
    let mut overlaps = 0usize;
    for i in 0..n {
        for j in (i + 1)..n {
            if sat_mtv_obb(&final_obbs[i], &final_obbs[j], 0.0).is_some() {
                overlaps += 1;
            }
        }
    }
    overlaps
}

// ============================================================================
// Subbaum-Kontur-Solver (Intra-Dokument Zonen-Packing mit Sub-Zeilen)
// ============================================================================

#[derive(Debug, Clone)]
struct ContourGroupItem {
    group_key: String,
    anchor_parent_id: Option<String>,
    level: usize,
    topo_order: usize,
    member_ids: Vec<String>,
    block_w: f64,
    block_h: f64,
    is_pinned: bool,
    placed_x: f64,
    placed_y: f64,
}

fn build_contour_sibling_groups(
    doc: &DesignDocumentDto,
    graph: &DocGraphData,
    person_by_id: &HashMap<&str, &Person>,
    sub_documents: &HashMap<String, DesignDocumentDto>,
) -> Vec<ContourGroupItem> {
    let person_rules_by_id: HashMap<&str, &PersonDesignRuleDto> = doc
        .person_rules
        .iter()
        .map(|r| (r.person_id.as_str(), r))
        .collect();
    let group_rules_by_key: HashMap<&str, &GroupDesignRuleDto> = doc
        .group_rules
        .iter()
        .map(|r| (r.group_key.as_str(), r))
        .collect();
    let capsule_ids: HashSet<&str> = doc
        .subtree_mounts
        .iter()
        .filter(|sm| {
            sm.display_mode == "capsule" && sub_documents.contains_key(&sm.sub_document_id)
        })
        .map(|sm| sm.anchor_person_id.as_str())
        .collect();

    let card_gap_x = 14.0f64;
    let wrap_channel_gap_x = 18.0f64;
    let wrap_row_gap_y = 20.0f64;

    let mut out: Vec<ContourGroupItem> = Vec::new();
    let mut visited_persons: HashSet<String> = HashSet::new();

    #[allow(clippy::too_many_arguments)]
    fn collect_recursive(
        doc: &DesignDocumentDto,
        graph: &DocGraphData,
        person_by_id: &HashMap<&str, &Person>,
        person_rules_by_id: &HashMap<&str, &PersonDesignRuleDto>,
        group_rules_by_key: &HashMap<&str, &GroupDesignRuleDto>,
        capsule_ids: &HashSet<&str>,
        parent_id: Option<&str>,
        members: &[String],
        base_gen: usize,
        card_gap_x: f64,
        wrap_channel_gap_x: f64,
        wrap_row_gap_y: f64,
        visited_persons: &mut HashSet<String>,
        out: &mut Vec<ContourGroupItem>,
    ) {
        if members.is_empty() {
            return;
        }
        let filtered_members: Vec<String> = members
            .iter()
            .filter(|m| visited_persons.insert((*m).clone()))
            .cloned()
            .collect();
        if filtered_members.is_empty() {
            return;
        }

        // 1. Roh-Buckets (analog lineageResolver.ts: optional nach Ehepartnern getrennt)
        let mut raw_buckets: Vec<(String, Vec<String>)> = Vec::new();
        let split_by_marriage = parent_id
            .and_then(|pid| person_rules_by_id.get(pid))
            .map(|r| r.split_children_by_marriage)
            .unwrap_or(false);

        if split_by_marriage {
            if let Some(pid) = parent_id {
                let mut by_partner: Vec<(String, Vec<String>)> = Vec::new();
                for mid in &filtered_members {
                    let other_parent = person_by_id
                        .get(mid.as_str())
                        .and_then(|p| p.parent_ids.iter().find(|x| x.as_str() != pid).cloned())
                        .unwrap_or_else(|| "__unknown__".to_string());
                    if let Some((_, list)) =
                        by_partner.iter_mut().find(|(k, _)| k == &other_parent)
                    {
                        list.push(mid.clone());
                    } else {
                        by_partner.push((other_parent, vec![mid.clone()]));
                    }
                }
                for (idx, (_, m_ids)) in by_partner.into_iter().enumerate() {
                    raw_buckets.push((format!("{}::grp_{}::m{}", doc.id, pid, idx + 1), m_ids));
                }
            }
        } else {
            let base_key = match parent_id {
                Some(pid) => format!("{}::grp_{}", doc.id, pid),
                None => format!("{}::grp_root", doc.id),
            };
            raw_buckets.push((base_key, filtered_members));
        }

        // 2. Manuelle Gruppen-Splits über person_rules[m].custom_group_key auflösen:
        //    Manuell herausgelöste Einzelkacheln (`detached_*`) und aufgetrennte Teilgruppen
        //    (`split_*`) werden als eigene, unabhängig platzierbare Einheiten behandelt.
        //    Nur Geschwister im bestehenden Verband (gleicher group_key) bleiben untrennbar.
        let mut final_buckets: Vec<(String, Vec<String>)> = Vec::new();
        for (raw_key, m_ids) in raw_buckets {
            let mut sub_buckets: Vec<(String, Vec<String>)> = Vec::new();
            for mid in m_ids {
                let eff_key = person_rules_by_id
                    .get(mid.as_str())
                    .and_then(|r| r.custom_group_key.as_deref())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&raw_key)
                    .to_string();
                if let Some((_, list)) = sub_buckets.iter_mut().find(|(k, _)| k == &eff_key) {
                    list.push(mid);
                } else {
                    sub_buckets.push((eff_key, vec![mid]));
                }
            }
            final_buckets.extend(sub_buckets);
        }

        for (group_key, member_ids) in final_buckets {
            let grp_rule = group_rules_by_key.get(group_key.as_str()).copied();
            let max_member_offset = member_ids
                .iter()
                .filter_map(|mid| person_rules_by_id.get(mid.as_str()).map(|r| r.level_offset))
                .max()
                .unwrap_or(0);
            let computed_level = grp_rule
                .and_then(|r| r.level_override)
                .map(|v| v.max(1) as usize)
                .unwrap_or_else(|| (base_gen as i32 + max_member_offset).max(1) as usize);

            // Geschachtelte Kapseln werden niemals umgebrochen
            let has_capsule = member_ids
                .iter()
                .any(|mid| capsule_ids.contains(mid.as_str()));
            let existing_manual_cols = if has_capsule {
                None
            } else {
                grp_rule
                    .and_then(|r| r.max_columns_per_row)
                    .filter(|&c| c > 0 && (c as usize) < member_ids.len())
                    .map(|c| c as usize)
            };

            let dims: Vec<(f64, f64)> = member_ids
                .iter()
                .map(|mid| {
                    if capsule_ids.contains(mid.as_str()) {
                        (168.0, 96.0)
                    } else {
                        graph.card_dims.get(mid).copied().unwrap_or((170.0, 68.0))
                    }
                })
                .collect();

            let (block_w, block_h) = if let Some(cols) = existing_manual_cols {
                let col_w = dims.iter().map(|d| d.0).fold(112.0f64, f64::max);
                let step_x = col_w + card_gap_x + wrap_channel_gap_x;
                let w = cols as f64 * col_w + (cols.saturating_sub(1) as f64) * (card_gap_x + wrap_channel_gap_x);
                let mut total_h = 0.0;
                let row_cnt = (dims.len() + cols - 1) / cols;
                for r in 0..row_cnt {
                    let slice_end = ((r + 1) * cols).min(dims.len());
                    let rh = dims[(r * cols)..slice_end]
                        .iter()
                        .map(|d| d.1)
                        .fold(52.0f64, f64::max);
                    total_h += rh;
                    if r + 1 < row_cnt {
                        total_h += wrap_row_gap_y;
                    }
                }
                let _ = step_x;
                (w, total_h)
            } else {
                let w = dims.iter().map(|d| d.0).sum::<f64>()
                    + (dims.len().saturating_sub(1) as f64) * card_gap_x;
                let h = dims.iter().map(|d| d.1).fold(52.0f64, f64::max);
                (w, h)
            };

            let is_pinned = grp_rule.map(|r| r.layout_override.is_pinned).unwrap_or(false);
            let (init_x, init_y) = if let Some(r) = grp_rule {
                if let Some(ref tf) = r.auto_transform {
                    (
                        tf.x + r.relative_delta_x + r.layout_override.offset_x,
                        tf.y + r.layout_override.offset_y,
                    )
                } else {
                    let first_pos = member_ids
                        .first()
                        .and_then(|mid| graph.local_card_pos.get(mid).copied())
                        .unwrap_or((100.0, 100.0));
                    (
                        first_pos.0 + r.relative_delta_x + r.layout_override.offset_x,
                        first_pos.1 + r.layout_override.offset_y,
                    )
                }
            } else {
                member_ids
                    .first()
                    .and_then(|mid| graph.local_card_pos.get(mid).copied())
                    .unwrap_or((100.0, 100.0))
            };

            let topo_order = out.len();
            out.push(ContourGroupItem {
                group_key,
                anchor_parent_id: parent_id.map(|s| s.to_string()),
                level: computed_level,
                topo_order,
                member_ids: member_ids.clone(),
                block_w,
                block_h,
                is_pinned,
                placed_x: init_x,
                placed_y: init_y,
            });

            // Rekursiv Kinder in DFS-Reihenfolge (garantiert kreuzungsarme Links-Rechts-Order)
            for mid in &member_ids {
                if let Some(kids) = graph.children_of.get(mid) {
                    collect_recursive(
                        doc,
                        graph,
                        person_by_id,
                        person_rules_by_id,
                        group_rules_by_key,
                        capsule_ids,
                        Some(mid.as_str()),
                        kids,
                        computed_level + 1,
                        card_gap_x,
                        wrap_channel_gap_x,
                        wrap_row_gap_y,
                        visited_persons,
                        out,
                    );
                }
            }
        }
    }

    if graph.visible_ids.contains(&doc.root_person_id) {
        collect_recursive(
            doc,
            graph,
            person_by_id,
            &person_rules_by_id,
            &group_rules_by_key,
            &capsule_ids,
            None,
            &[doc.root_person_id.clone()],
            1,
            card_gap_x,
            wrap_channel_gap_x,
            wrap_row_gap_y,
            &mut visited_persons,
            &mut out,
        );
    }

    out
}

/// Horizontales Kontur-Profil eines Teilbaums über alle globalen Ebenen (relativ zum lokalen Ursprung X = 0)
#[derive(Debug, Clone)]
struct SubtreeContourProfile {
    /// Echte Kachel-Belegung je Ebene
    spans_by_level: BTreeMap<usize, (f64, f64)>,
    /// Virtuelle Riser-Korridore auf übersprungenen Ebenen (exakte Netto-Breite inkl. Padding)
    risers_by_level: BTreeMap<usize, (f64, f64, usize)>,
    max_level: usize,
    anchor_center_rel: f64,
}

impl SubtreeContourProfile {
    fn merge_from(&mut self, other: &SubtreeContourProfile, shift_x: f64) {
        for (&lvl, &(smin, smax)) in &other.spans_by_level {
            let a = smin + shift_x;
            let b = smax + shift_x;
            self.spans_by_level
                .entry(lvl)
                .and_modify(|cur| {
                    cur.0 = cur.0.min(a);
                    cur.1 = cur.1.max(b);
                })
                .or_insert((a, b));
        }
        for (&lvl, &(rmin, rmax, cnt)) in &other.risers_by_level {
            let a = rmin + shift_x;
            let b = rmax + shift_x;
            self.risers_by_level
                .entry(lvl)
                .and_modify(|cur| {
                    cur.0 = cur.0.min(a);
                    cur.1 = cur.1.max(b);
                    cur.2 += cnt;
                })
                .or_insert((a, b, cnt));
        }
        self.max_level = self.max_level.max(other.max_level);
    }

    fn required_right_shift_after(
        acc_cards: &BTreeMap<usize, (f64, f64)>,
        acc_risers: &BTreeMap<usize, (f64, f64, usize)>,
        cand: &SubtreeContourProfile,
        gap_x: f64,
    ) -> Option<f64> {
        let mut req = f64::NEG_INFINITY;
        let mut shared = false;
        // Kachel gegen Kachel: Standard-Gruppenabstand gap_x
        for (&lvl, &(cmin, _)) in &cand.spans_by_level {
            if let Some(&(_, amax)) = acc_cards.get(&lvl) {
                shared = true;
                req = req.max(amax + gap_x - cmin);
            }
            // Kachel rechts eines bestehenden Riser-Korridors: Riser-Band enthält bereits obs_pad!
            if let Some(&(_, rmax, _)) = acc_risers.get(&lvl) {
                shared = true;
                req = req.max(rmax - cmin);
            }
        }
        // Riser des Kandidaten rechts eines bestehenden Kachel-Blocks
        for (&lvl, &(rmin, _, _)) in &cand.risers_by_level {
            if let Some(&(_, amax)) = acc_cards.get(&lvl) {
                shared = true;
                req = req.max(amax - rmin);
            }
            if let Some(&(_, armx, _)) = acc_risers.get(&lvl) {
                shared = true;
                req = req.max(armx - rmin);
            }
        }
        if shared && req.is_finite() {
            Some(req)
        } else {
            None
        }
    }

    fn required_left_shift_before(
        acc_cards: &BTreeMap<usize, (f64, f64)>,
        acc_risers: &BTreeMap<usize, (f64, f64, usize)>,
        cand: &SubtreeContourProfile,
        gap_x: f64,
    ) -> Option<f64> {
        let mut req = f64::INFINITY;
        let mut shared = false;
        for (&lvl, &(_, cmax)) in &cand.spans_by_level {
            if let Some(&(amin, _)) = acc_cards.get(&lvl) {
                shared = true;
                req = req.min(amin - gap_x - cmax);
            }
            if let Some(&(rmin, _, _)) = acc_risers.get(&lvl) {
                shared = true;
                req = req.min(rmin - cmax);
            }
        }
        for (&lvl, &(_, rmax, _)) in &cand.risers_by_level {
            if let Some(&(amin, _)) = acc_cards.get(&lvl) {
                shared = true;
                req = req.min(amin - rmax);
            }
            if let Some(&(armin, _, _)) = acc_risers.get(&lvl) {
                shared = true;
                req = req.min(armin - rmax);
            }
        }
        if shared && req.is_finite() {
            Some(req)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
struct SolverGroupNode {
    group_idx: usize,
    group_key: String,
    anchor_parent_id: Option<String>,
    parent_group_idx: Option<usize>,
    parent_member_slot_dx: f64,
    base_generation: usize,
    pinned_level: usize,
    member_ids: Vec<String>,
    member_local_centers_x: Vec<f64>,
    block_w: f64,
    block_h: f64,
    is_pinned: bool,
    pinned_rect: Option<Rect2D>,
    child_group_indices: Vec<usize>,
    descendant_group_count: usize,
    max_subtree_crown_w: f64,
    placed_x: f64,
    placed_y: f64,
}

#[derive(Debug, Clone)]
struct BandLevelMetric {
    level: usize,
    avail_w: f64,
    overflow_px: f64,
}

#[derive(Debug, Clone)]
struct EvalPassResult {
    zone: ZoneWorldGeom,
    bands: BTreeMap<usize, BandLevelMetric>,
    placed_xs: Vec<f64>,
    placed_ys: Vec<f64>,
    effective_levels: Vec<usize>,
    total_overflow: f64,
    total_used_h: f64,
    usable_h: f64,
    start_top_y: f64,
}

/// 3-stufiger, brückenfreier Teilbaum-Kontur-Solver für Dokumente mit Zielzonen:
/// - **Stufe 1:** Bottom-Up Reingold-Tilford / Buchheim Kontur-Compaction über *alle* Folgegenerationen.
/// - **Stufe 2:** Teilbaum-Teleskopierung (Bogen-/Kronen-Prinzip) + Sugiyama-Dummy-Gassen um vertikale Stämme.
/// - **Stufe 3:** Blatt-Terrassen-Fallback bei knapper Zielform-Höhe.
/// - **Band- & `level_offset`-Treue:** Nutzt reguläre `SceneLevelBand`s + `person_rules[].level_offset` statt pauschalem `detach_from_level_band = true`.
#[allow(clippy::too_many_arguments)]
fn solve_document_contour_groups<F>(
    doc: &mut DesignDocumentDto,
    graph: &DocGraphData,
    person_by_id: &HashMap<&str, &Person>,
    sub_documents: &HashMap<String, DesignDocumentDto>,
    primary_zone_norm: &ZoneNormGeom,
    bg_origin: Vec2,
    bg_base_w: f64,
    bg_base_h: f64,
    initial_world_scale: f64,
    group_hints: &[ContourGroupHint],
    fixed_zone_ref: Option<[f64; 4]>,
    on_progress: &F,
) -> (f64, usize)
where
    F: Fn(DesignSolveProgressPayload),
{
    let raw_items: Vec<(ContourGroupHint, Option<&GroupDesignRuleDto>)> = if !group_hints.is_empty() {
        group_hints
            .iter()
            .enumerate()
            .map(|(idx, h)| {
                let mut cloned = h.clone();
                if cloned.topo_order == 0 && idx > 0 {
                    cloned.topo_order = idx;
                }
                let rule = doc.group_rules.iter().find(|r| r.group_key == cloned.group_key);
                (cloned, rule)
            })
            .collect()
    } else {
        let built = build_contour_sibling_groups(doc, graph, person_by_id, sub_documents);
        built
            .into_iter()
            .map(|g| {
                let rule = doc.group_rules.iter().find(|r| r.group_key == g.group_key);
                let hint = ContourGroupHint {
                    group_key: g.group_key,
                    anchor_parent_id: g.anchor_parent_id,
                    level: g.level,
                    base_generation: g.level,
                    topo_order: g.topo_order,
                    member_ids: g.member_ids,
                    member_local_centers_x: Vec::new(),
                    block_w: g.block_w,
                    block_h: g.block_h,
                    is_pinned: g.is_pinned,
                    current_x: g.placed_x,
                    current_y: g.placed_y,
                    has_capsule: false,
                };
                (hint, rule)
            })
            .collect()
    };

    if raw_items.is_empty() {
        return (initial_world_scale, 0);
    }

    let pinned_person_ids: HashSet<String> = doc
        .person_rules
        .iter()
        .filter(|pr| pr.layout_override.is_pinned)
        .map(|pr| pr.person_id.clone())
        .collect();

    // Person -> Gruppenindex aufbauen
    let mut person_to_group_idx: HashMap<String, usize> = HashMap::new();
    for (idx, (h, _)) in raw_items.iter().enumerate() {
        for mid in &h.member_ids {
            person_to_group_idx.entry(mid.clone()).or_insert(idx);
        }
    }

    let n = raw_items.len();
    let mut nodes: Vec<SolverGroupNode> = Vec::with_capacity(n);
    for (idx, (h, rule)) in raw_items.iter().enumerate() {
        let n_members = h.member_ids.len().max(1);
        let block_w = h.block_w.max(80.0);
        let block_h = h.block_h.max(48.0);
        let local_centers: Vec<f64> = if h.member_local_centers_x.len() == h.member_ids.len()
            && !h.member_local_centers_x.is_empty()
        {
            h.member_local_centers_x.clone()
        } else {
            let step = block_w / n_members as f64;
            (0..n_members).map(|mi| (mi as f64 + 0.5) * step).collect()
        };

        let grp_rule_pinned = rule.map(|r| r.layout_override.is_pinned).unwrap_or(false);
        let any_member_pinned = h.member_ids.iter().any(|m| pinned_person_ids.contains(m));
        let is_pinned = h.is_pinned || grp_rule_pinned || any_member_pinned;

        let parent_group_idx = h
            .anchor_parent_id
            .as_ref()
            .and_then(|pid| person_to_group_idx.get(pid).copied())
            .filter(|&p_idx| p_idx != idx);

        nodes.push(SolverGroupNode {
            group_idx: idx,
            group_key: h.group_key.clone(),
            anchor_parent_id: h.anchor_parent_id.clone(),
            parent_group_idx,
            parent_member_slot_dx: 0.0,
            base_generation: if h.base_generation > 0 {
                h.base_generation
            } else {
                h.level.max(1)
            },
            pinned_level: h.level.max(1),
            member_ids: h.member_ids.clone(),
            member_local_centers_x: local_centers,
            block_w,
            block_h,
            is_pinned,
            pinned_rect: if is_pinned {
                Some(Rect2D {
                    x: h.current_x,
                    y: h.current_y,
                    w: block_w,
                    h: block_h,
                })
            } else {
                None
            },
            child_group_indices: Vec::new(),
            descendant_group_count: 0,
            max_subtree_crown_w: block_w,
            placed_x: h.current_x,
            placed_y: h.current_y,
        });
    }

    // Eltern-Slots & Kindlisten füllen + chronologisch nach Eltern-X sortieren
    for i in 0..n {
        if let Some(p_idx) = nodes[i].parent_group_idx {
            let pid_opt = nodes[i].anchor_parent_id.as_deref();
            let slot_dx = if let Some(pid) = pid_opt {
                if let Some(pos) = nodes[p_idx].member_ids.iter().position(|m| m == pid) {
                    nodes[p_idx]
                        .member_local_centers_x
                        .get(pos)
                        .copied()
                        .unwrap_or(nodes[p_idx].block_w * 0.5)
                } else {
                    nodes[p_idx].block_w * 0.5
                }
            } else {
                nodes[p_idx].block_w * 0.5
            };
            nodes[i].parent_member_slot_dx = slot_dx;
            nodes[p_idx].child_group_indices.push(i);
        }
    }

    let slot_dxs: Vec<f64> = nodes.iter().map(|g| g.parent_member_slot_dx).collect();
    let topos: Vec<usize> = raw_items.iter().map(|(h, _)| h.topo_order).collect();
    for g in &mut nodes {
        g.child_group_indices.sort_by(|&a, &b| {
            slot_dxs[a]
                .partial_cmp(&slot_dxs[b])
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| topos[a].cmp(&topos[b]))
        });
    }

    // Wurzel-Knoten einsammeln (ohne Zyklus)
    let root_indices: Vec<usize> = nodes
        .iter()
        .filter(|g| g.parent_group_idx.is_none())
        .map(|g| g.group_idx)
        .collect();

    // Topologische base_generation + Nachkommen-Statistiken bottom-up berechnen
    fn compute_tree_stats(
        u: usize,
        parent_base_gen: usize,
        nodes: &mut [SolverGroupNode],
    ) -> (usize, f64) {
        nodes[u].base_generation = parent_base_gen;
        let children = nodes[u].child_group_indices.clone();
        let mut desc_cnt = 0usize;
        let mut children_crown_sum = 0.0f64;
        let mut max_desc_crown = 0.0f64;
        for (ci, &c) in children.iter().enumerate() {
            let (cd, cw) = compute_tree_stats(c, parent_base_gen + 1, nodes);
            desc_cnt += 1 + cd;
            children_crown_sum += cw + if ci > 0 { 28.0 } else { 0.0 };
            max_desc_crown = max_desc_crown.max(cw);
        }
        nodes[u].descendant_group_count = desc_cnt;
        nodes[u].max_subtree_crown_w = nodes[u].block_w.max(children_crown_sum).max(max_desc_crown);
        (desc_cnt, nodes[u].max_subtree_crown_w)
    }
    for &r in &root_indices {
        compute_tree_stats(r, 1, &mut nodes);
    }

    // Invariante 2 & 3: Unfixierte Andockungen & temporäre Offsets vorab bereinigen (Gepinnte bleiben 100% unberührt!)
    for gr in &mut doc.group_rules {
        if gr.group_key.starts_with("__level_gap__::") {
            if !gr.layout_override.is_pinned {
                gr.relative_delta_x = 0.0;
            }
            continue;
        }
        if !gr.layout_override.is_pinned {
            gr.dock_target_group_key = None;
            gr.detach_from_level_band = false;
            gr.auto_transform = None;
            gr.level_override = None;
            gr.relative_delta_x = 0.0;
            gr.layout_override.offset_x = 0.0;
            gr.layout_override.offset_y = 0.0;
        }
    }

    let line_spacing = doc.placement_settings.edge_line_spacing_px.clamp(4.0, 24.0);
    let obs_pad = doc.placement_settings.edge_obstacle_padding_px.clamp(4.0, 40.0);
    let group_gap_x = (24.0 + line_spacing * 0.75).max(28.0);
    let riser_half_pad = obs_pad.max(14.0) + line_spacing * 0.5;
    let zone_pad_x = 12.0f64;
    let zone_pad_y = 14.0f64;
    let is_top_down = doc.growth_direction == "top_down";
    let growth_dir = doc.growth_direction.clone();

    let current_doc_scale = doc.placement_settings.computed_world_scale.clamp(0.35, 24.0);
    let (eff_origin, eff_base_w, eff_base_h, mut world_scale) = if let Some([rx, ry, rw, rh]) = fixed_zone_ref {
        let safe_s = current_doc_scale.max(0.35);
        (
            Vec2::new(rx, ry),
            (rw / safe_s).max(160.0),
            (rh / safe_s).max(160.0),
            safe_s,
        )
    } else {
        let total_groups_area: f64 = nodes
            .iter()
            .map(|g| (g.block_w + group_gap_x) * (g.block_h + 44.0 + line_spacing * 2.0))
            .sum();
        let zone_cap_norm =
            (primary_zone_norm.area_norm * primary_zone_norm.target_fill_ratio).max(0.05);
        let init_s = ((1.14 * total_groups_area) / (bg_base_w * bg_base_h * zone_cap_norm))
            .sqrt()
            .max(initial_world_scale * 0.55)
            .clamp(0.35, 24.0);
        (bg_origin, bg_base_w, bg_base_h, init_s)
    };

    // Stufe 1 Kernfunktion: Wertet gegebene `delta_levels` vollständig aus:
    // 1. Effektive Ebenen (mit Vererbung auf Folgegenerationen!)
    // 2. Bottom-Up Reingold-Tilford Kontur-Compaction + Bidirektionale Riser-Verankerung (mit Dummy-Gassen)
    // 3. Dichte SceneLevelBands (100% synchron zu `contourLayoutEngine.ts`)
    // 4. Zielform-Sehnen-Zentrierung & -Clamping + Messung des Sehnen-Überlaufs je Ebene
    let evaluate_deltas = |scale: f64, deltas: &[usize]| -> EvalPassResult {
        let zone = primary_zone_norm.project_to_world(
            eff_origin,
            eff_base_w * scale,
            eff_base_h * scale,
            &growth_dir,
        );
        let usable_top = zone.bbox_min.y + zone_pad_y;
        let usable_bottom = (zone.bbox_max.y - zone_pad_y).max(usable_top + 60.0);
        let usable_h = (usable_bottom - usable_top).max(60.0);

        // 1. Effektive Ebenen top-down mit Vererbung auflösen
        let mut eff_levels = vec![1usize; n];
        fn resolve_eff_lvl(
            u: usize,
            parent_lvl: Option<usize>,
            nodes: &[SolverGroupNode],
            deltas: &[usize],
            eff_levels: &mut [usize],
        ) {
            let my_lvl = if nodes[u].is_pinned {
                nodes[u].pinned_level
            } else if let Some(pl) = parent_lvl {
                pl + 1 + deltas[u]
            } else {
                1 + deltas[u]
            };
            eff_levels[u] = my_lvl;
            for &c in &nodes[u].child_group_indices {
                resolve_eff_lvl(c, Some(my_lvl), nodes, deltas, eff_levels);
            }
        }
        for &r in &root_indices {
            resolve_eff_lvl(r, None, &nodes, deltas, &mut eff_levels);
        }

        // 2. Exakte Band-Höhen (100% synchron zu contourLayoutEngine.ts Schritt 2!)
        let max_level = eff_levels.iter().copied().max().unwrap_or(1).max(1);
        let mut max_h_by_lvl: BTreeMap<usize, f64> = BTreeMap::new();
        let mut edge_cnt_by_gap: BTreeMap<usize, usize> = BTreeMap::new();
        for u in 0..n {
            let lvl = eff_levels[u];
            max_h_by_lvl
                .entry(lvl)
                .and_modify(|h| *h = h.max(nodes[u].block_h))
                .or_insert(nodes[u].block_h);
            if nodes[u].parent_group_idx.is_some() {
                let gl = lvl.saturating_sub(1).max(1);
                *edge_cnt_by_gap.entry(gl).or_insert(0) += 1;
            }
        }

        const LEVEL_PAD_TOP: f64 = 8.0;
        const LEVEL_PAD_BOTTOM: f64 = 8.0;
        const BASE_CHANNEL_GAP_Y: f64 = 56.0;
        const LEVEL_LANE_STEP_Y: f64 = 11.0;

        let ordered_lvls: Vec<usize> = if is_top_down {
            (1..=max_level).collect()
        } else {
            (1..=max_level).rev().collect()
        };

        let mut band_rel_top: BTreeMap<usize, f64> = BTreeMap::new();
        let mut band_content_h: BTreeMap<usize, f64> = BTreeMap::new();
        let mut cursor_y = 0.0f64;
        for (li, &lvl) in ordered_lvls.iter().enumerate() {
            let ch = max_h_by_lvl.get(&lvl).copied().unwrap_or(64.0).max(64.0);
            let total_band_h = ch + LEVEL_PAD_TOP + LEVEL_PAD_BOTTOM;
            band_rel_top.insert(lvl, cursor_y);
            band_content_h.insert(lvl, ch);
            if li + 1 < ordered_lvls.len() {
                let lower_lvl = lvl.min(ordered_lvls[li + 1]);
                let ec = edge_cnt_by_gap.get(&lower_lvl).copied().unwrap_or(1);
                let dyn_gap =
                    BASE_CHANNEL_GAP_Y + (ec.saturating_sub(1).min(18) as f64) * LEVEL_LANE_STEP_Y;
                cursor_y += total_band_h + dyn_gap;
            } else {
                cursor_y += total_band_h;
            }
        }

        let total_used_h = cursor_y.max(1.0);
        let start_top_y = if total_used_h < usable_h {
            usable_top + (usable_h - total_used_h) * 0.5
        } else {
            usable_top
        };

        let pinned_rects: Vec<Rect2D> = nodes
            .iter()
            .filter_map(|g| g.pinned_rect)
            .collect();

        let pick_chord = |y_sample: f64| -> (f64, f64) {
            let clamped_y = y_sample.clamp(zone.bbox_min.y + 3.0, zone.bbox_max.y - 3.0);
            let chords = zone.horizontal_chords_at_y(clamped_y);
            if let Some(&(x0, x1)) = chords.iter().max_by(|a, b| {
                (a.1 - a.0)
                    .partial_cmp(&(b.1 - b.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            }) {
                return (x0, x1);
            }
            let mid_y = (clamped_y + zone.centroid.y) * 0.5;
            let mid_chords = zone.horizontal_chords_at_y(mid_y);
            if let Some(&(x0, x1)) = mid_chords.iter().max_by(|a, b| {
                (a.1 - a.0)
                    .partial_cmp(&(b.1 - b.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            }) {
                return (x0, x1);
            }
            (zone.bbox_min.x, zone.bbox_max.x)
        };

        let free_span_at = |y_top: f64, row_h: f64| -> (f64, f64) {
            let (raw_x0, raw_x1) = pick_chord(y_top + row_h * 0.5);
            let mut seg_x0 = raw_x0 + zone_pad_x;
            let mut seg_x1 = raw_x1 - zone_pad_x;
            if seg_x1 < seg_x0 {
                let c = (raw_x0 + raw_x1) * 0.5;
                seg_x0 = c;
                seg_x1 = c;
            }
            let mut free_intervals: Vec<(f64, f64)> = vec![(seg_x0, seg_x1)];
            for pr in &pinned_rects {
                if pr.y < y_top + row_h + 12.0 && pr.y + pr.h > y_top - 12.0 {
                    let px0 = pr.x - group_gap_x;
                    let px1 = pr.x + pr.w + group_gap_x;
                    let mut next_free = Vec::new();
                    for &(a, b) in &free_intervals {
                        if px1 <= a || px0 >= b {
                            next_free.push((a, b));
                        } else {
                            if px0 > a + 20.0 {
                                next_free.push((a, px0));
                            }
                            if px1 < b - 20.0 {
                                next_free.push((px1, b));
                            }
                        }
                    }
                    if !next_free.is_empty() {
                        free_intervals = next_free;
                    }
                }
            }
            free_intervals
                .into_iter()
                .max_by(|a, b| {
                    (a.1 - a.0)
                        .partial_cmp(&(b.1 - b.0))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or((seg_x0, seg_x1))
        };

        // 3. Bottom-Up Kontur-Compaction + Bidirektionale Riser-Verankerung (Reingold-Tilford / Buchheim)
        // rel_shift_to_parent[u]: Linke Blockkante von u relativ zur linken Blockkante von u's Parent
        let mut rel_shift_to_parent = vec![0.0f64; n];

        fn compact_bottom_up(
            u: usize,
            nodes: &[SolverGroupNode],
            eff_levels: &[usize],
            deltas: &[usize],
            group_gap_x: f64,
            line_spacing: f64,
            riser_half_pad: f64,
            rel_shift_to_parent: &mut [f64],
        ) -> SubtreeContourProfile {
            let my_lvl = eff_levels[u];
            let my_w = nodes[u].block_w;
            let mut spans = BTreeMap::new();
            spans.insert(my_lvl, (0.0, my_w));

            let mut my_profile = SubtreeContourProfile {
                spans_by_level: spans,
                risers_by_level: BTreeMap::new(),
                max_level: my_lvl,
                anchor_center_rel: my_w * 0.5,
            };

            let unpinned_children: Vec<usize> = nodes[u]
                .child_group_indices
                .iter()
                .copied()
                .filter(|&c| !nodes[c].is_pinned)
                .collect();

            if unpinned_children.is_empty() {
                return my_profile;
            }

            let mut child_profiles: Vec<SubtreeContourProfile> =
                Vec::with_capacity(unpinned_children.len());
            for &c in &unpinned_children {
                let cp = compact_bottom_up(
                    c,
                    nodes,
                    eff_levels,
                    deltas,
                    group_gap_x,
                    line_spacing,
                    riser_half_pad,
                    rel_shift_to_parent,
                );
                child_profiles.push(cp);
            }

            let m = unpinned_children.len();
            let mut placed_dx = vec![0.0f64; m];

            // Prüfen, ob mittlere Kinder teleskopiert wurden (Bogen-/Kronen-Kern + Sugiyama-Dummy-Gassen)
            let lifted_flags: Vec<bool> = unpinned_children
                .iter()
                .map(|&c| deltas[c] > 0 || eff_levels[c] > my_lvl + 1)
                .collect();
            let first_lifted = lifted_flags.iter().position(|&f| f);
            let last_lifted = lifted_flags.iter().rposition(|&f| f);

            let has_inner_telescoped_core = match (first_lifted, last_lifted) {
                (Some(lo), Some(hi)) => lo > 0 || hi + 1 < m,
                _ => false,
            };

            if let (Some(core_lo), Some(core_hi)) = (first_lifted, last_lifted) {
                if has_inner_telescoped_core {
                    // 1) Teleskopierte Kerngruppe [core_lo ..= core_hi] auf höherer Ebene symmetrisch über ihren Ports zentrieren
                    let mut core_acc_cards = BTreeMap::new();
                    let mut core_acc_risers = BTreeMap::new();
                    for k in core_lo..=core_hi {
                        let kc = unpinned_children[k];
                        let desired =
                            nodes[kc].parent_member_slot_dx - child_profiles[k].anchor_center_rel;
                        let dx = if k == core_lo {
                            desired
                        } else {
                            match SubtreeContourProfile::required_right_shift_after(
                                &core_acc_cards,
                                &core_acc_risers,
                                &child_profiles[k],
                                group_gap_x,
                            ) {
                                Some(lim) => desired.max(lim),
                                None => desired,
                            }
                        };
                        placed_dx[k] = dx;
                        for (&lvl, &(s0, s1)) in &child_profiles[k].spans_by_level {
                            let a = s0 + dx;
                            let b = s1 + dx;
                            core_acc_cards
                                .entry(lvl)
                                .and_modify(|cur: &mut (f64, f64)| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                })
                                .or_insert((a, b));
                        }
                        for (&lvl, &(r0, r1, cnt)) in &child_profiles[k].risers_by_level {
                            let a = r0 + dx;
                            let b = r1 + dx;
                            core_acc_risers
                                .entry(lvl)
                                .and_modify(|cur: &mut (f64, f64, usize)| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                    cur.2 += cnt;
                                })
                                .or_insert((a, b, cnt));
                        }
                    }

                    // Kern exakt über dem Mittelwert seiner Eltern-Ports zentrieren
                    let core_slots_mid = (core_lo..=core_hi)
                        .map(|k| nodes[unpinned_children[k]].parent_member_slot_dx)
                        .sum::<f64>()
                        / ((core_hi - core_lo + 1) as f64);
                    let core_first_cx = placed_dx[core_lo] + child_profiles[core_lo].anchor_center_rel;
                    let core_last_cx = placed_dx[core_hi] + child_profiles[core_hi].anchor_center_rel;
                    let core_recenter = core_slots_mid - (core_first_cx + core_last_cx) * 0.5;
                    for k in core_lo..=core_hi {
                        placed_dx[k] += core_recenter;
                    }

                    // 2) Riser-Korridore auf übersprungenen Ebenen kompakt um die Kern-Eltern-Ports bündeln!
                    // (Nur k * line_spacing + 2 * obs_pad Breite pro shared gap, statt für jeden Riser doppeltes group_gap_x)
                    let mut riser_by_lvl: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
                    for k in core_lo..=core_hi {
                        let kc = unpinned_children[k];
                        let c_lvl = eff_levels[kc];
                        if c_lvl > my_lvl + 1 {
                            for skip_l in (my_lvl + 1)..c_lvl {
                                riser_by_lvl.entry(skip_l).or_default().push(k);
                            }
                        }
                    }

                    let mut acc_cards = BTreeMap::new();
                    let mut acc_risers = BTreeMap::new();
                    for k in core_lo..=core_hi {
                        let dx = placed_dx[k];
                        for (&lvl, &(s0, s1)) in &child_profiles[k].spans_by_level {
                            let a = s0 + dx;
                            let b = s1 + dx;
                            acc_cards
                                .entry(lvl)
                                .and_modify(|cur: &mut (f64, f64)| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                })
                                .or_insert((a, b));
                        }
                        for (&lvl, &(r0, r1, cnt)) in &child_profiles[k].risers_by_level {
                            let a = r0 + dx;
                            let b = r1 + dx;
                            acc_risers
                                .entry(lvl)
                                .and_modify(|cur: &mut (f64, f64, usize)| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                    cur.2 += cnt;
                                })
                                .or_insert((a, b, cnt));
                        }
                    }
                    for (skip_l, ks) in &riser_by_lvl {
                        let cnt = ks.len();
                        let mid_slot = ks
                            .iter()
                            .map(|&k| nodes[unpinned_children[k]].parent_member_slot_dx)
                            .sum::<f64>()
                            / cnt as f64;
                        let half_w = riser_half_pad + (cnt.saturating_sub(1) as f64) * line_spacing * 0.5;
                        let ra = mid_slot - half_w;
                        let rb = mid_slot + half_w;
                        acc_risers
                            .entry(*skip_l)
                            .and_modify(|cur: &mut (f64, f64, usize)| {
                                cur.0 = cur.0.min(ra);
                                cur.1 = cur.1.max(rb);
                                cur.2 += cnt;
                            })
                            .or_insert((ra, rb, cnt));
                    }

                    // Eigene Riser an Eltern nach oben weitergeben
                    for (&skip_l, &(ra, rb, cnt)) in &acc_risers {
                        my_profile
                            .risers_by_level
                            .entry(skip_l)
                            .and_modify(|cur| {
                                cur.0 = cur.0.min(ra);
                                cur.1 = cur.1.max(rb);
                                cur.2 += cnt;
                            })
                            .or_insert((ra, rb, cnt));
                    }

                    // 3) Linker Flügel (abwärts) packt konturgetreu bis an Riser/Kronen heran
                    for k in (0..core_lo).rev() {
                        let kc = unpinned_children[k];
                        let desired =
                            nodes[kc].parent_member_slot_dx - child_profiles[k].anchor_center_rel;
                        // Riser-Slot für dieses Kind auf seinen übersprungenen Ebenen
                        let mut cp_with_riser = child_profiles[k].clone();
                        let c_lvl = eff_levels[kc];
                        if c_lvl > my_lvl + 1 {
                            let rcx = nodes[kc].parent_member_slot_dx - desired;
                            for skip_l in (my_lvl + 1)..c_lvl {
                                cp_with_riser
                                    .risers_by_level
                                    .insert(skip_l, (rcx - riser_half_pad, rcx + riser_half_pad, 1));
                            }
                        }
                        let limit = SubtreeContourProfile::required_left_shift_before(
                            &acc_cards,
                            &acc_risers,
                            &cp_with_riser,
                            group_gap_x,
                        );
                        let dx = match limit {
                            Some(lim) => desired.min(lim),
                            None => desired,
                        };
                        placed_dx[k] = dx;
                        for (&lvl, &(s0, s1)) in &cp_with_riser.spans_by_level {
                            let a = s0 + dx;
                            let b = s1 + dx;
                            acc_cards
                                .entry(lvl)
                                .and_modify(|cur| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                })
                                .or_insert((a, b));
                        }
                        for (&lvl, &(r0, r1, cnt)) in &cp_with_riser.risers_by_level {
                            let a = r0 + dx;
                            let b = r1 + dx;
                            acc_risers
                                .entry(lvl)
                                .and_modify(|cur| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                    cur.2 += cnt;
                                })
                                .or_insert((a, b, cnt));
                        }
                    }

                    // 4) Rechter Flügel (aufwärts) packt konturgetreu ab Riser/Kronen nach rechts
                    for k in (core_hi + 1)..m {
                        let kc = unpinned_children[k];
                        let desired =
                            nodes[kc].parent_member_slot_dx - child_profiles[k].anchor_center_rel;
                        let mut cp_with_riser = child_profiles[k].clone();
                        let c_lvl = eff_levels[kc];
                        if c_lvl > my_lvl + 1 {
                            let rcx = nodes[kc].parent_member_slot_dx - desired;
                            for skip_l in (my_lvl + 1)..c_lvl {
                                cp_with_riser
                                    .risers_by_level
                                    .insert(skip_l, (rcx - riser_half_pad, rcx + riser_half_pad, 1));
                            }
                        }
                        let limit = SubtreeContourProfile::required_right_shift_after(
                            &acc_cards,
                            &acc_risers,
                            &cp_with_riser,
                            group_gap_x,
                        );
                        let dx = match limit {
                            Some(lim) => desired.max(lim),
                            None => desired,
                        };
                        placed_dx[k] = dx;
                        for (&lvl, &(s0, s1)) in &cp_with_riser.spans_by_level {
                            let a = s0 + dx;
                            let b = s1 + dx;
                            acc_cards
                                .entry(lvl)
                                .and_modify(|cur| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                })
                                .or_insert((a, b));
                        }
                        for (&lvl, &(r0, r1, cnt)) in &cp_with_riser.risers_by_level {
                            let a = r0 + dx;
                            let b = r1 + dx;
                            acc_risers
                                .entry(lvl)
                                .and_modify(|cur| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                    cur.2 += cnt;
                                })
                                .or_insert((a, b, cnt));
                        }
                    }

                    // Riser der Kinder in eigenes Profil übernehmen
                    for k in 0..m {
                        let kc = unpinned_children[k];
                        let c_lvl = eff_levels[kc];
                        if c_lvl > my_lvl + 1 {
                            let r_x = nodes[kc].parent_member_slot_dx;
                            for skip_l in (my_lvl + 1)..c_lvl {
                                my_profile
                                    .risers_by_level
                                    .entry(skip_l)
                                    .and_modify(|cur| {
                                        cur.0 = cur.0.min(r_x - riser_half_pad);
                                        cur.1 = cur.1.max(r_x + riser_half_pad);
                                        cur.2 += 1;
                                    })
                                    .or_insert((r_x - riser_half_pad, r_x + riser_half_pad, 1));
                            }
                        }
                    }
                } else {
                    // Alle Kinder bzw. ein einzelner Flügel teleskopiert: Standard L->R + Eltern-Zentrierung
                    let mut acc_cards = BTreeMap::new();
                    let mut acc_risers = BTreeMap::new();
                    for k in 0..m {
                        let kc = unpinned_children[k];
                        let desired =
                            nodes[kc].parent_member_slot_dx - child_profiles[k].anchor_center_rel;
                        let c_lvl = eff_levels[kc];
                        if c_lvl > my_lvl + 1 {
                            let rcx = child_profiles[k].anchor_center_rel;
                            for skip_l in (my_lvl + 1)..c_lvl {
                                child_profiles[k]
                                    .risers_by_level
                                    .entry(skip_l)
                                    .and_modify(|cur| {
                                        cur.0 = cur.0.min(rcx - riser_half_pad);
                                        cur.1 = cur.1.max(rcx + riser_half_pad);
                                        cur.2 += 1;
                                    })
                                    .or_insert((rcx - riser_half_pad, rcx + riser_half_pad, 1));
                            }
                        }
                        let dx = if k == 0 {
                            desired
                        } else {
                            match SubtreeContourProfile::required_right_shift_after(
                                &acc_cards,
                                &acc_risers,
                                &child_profiles[k],
                                group_gap_x,
                            ) {
                                Some(lim) => desired.max(lim),
                                None => desired,
                            }
                        };
                        placed_dx[k] = dx;
                        for (&lvl, &(s0, s1)) in &child_profiles[k].spans_by_level {
                            let a = s0 + dx;
                            let b = s1 + dx;
                            acc_cards
                                .entry(lvl)
                                .and_modify(|cur| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                })
                                .or_insert((a, b));
                        }
                        for (&lvl, &(r0, r1, cnt)) in &child_profiles[k].risers_by_level {
                            let a = r0 + dx;
                            let b = r1 + dx;
                            acc_risers
                                .entry(lvl)
                                .and_modify(|cur| {
                                    cur.0 = cur.0.min(a);
                                    cur.1 = cur.1.max(b);
                                    cur.2 += cnt;
                                })
                                .or_insert((a, b, cnt));
                        }
                    }

                    let desired_center = unpinned_children
                        .iter()
                        .map(|&c| nodes[c].parent_member_slot_dx)
                        .sum::<f64>()
                        / m as f64;
                    let first_cx = placed_dx[0] + child_profiles[0].anchor_center_rel;
                    let last_cx = placed_dx[m - 1] + child_profiles[m - 1].anchor_center_rel;
                    let recenter = desired_center - (first_cx + last_cx) * 0.5;
                    for dx in &mut placed_dx {
                        *dx += recenter;
                    }
                }
            } else {
                // Standard Reingold-Tilford Bottom-Up Packing (L->R Sweep + zentriertes Eltern-Ausrichten)
                let mut acc_cards = BTreeMap::new();
                let mut acc_risers = BTreeMap::new();
                for k in 0..m {
                    let kc = unpinned_children[k];
                    let desired =
                        nodes[kc].parent_member_slot_dx - child_profiles[k].anchor_center_rel;
                    let dx = if k == 0 {
                        desired
                    } else {
                        match SubtreeContourProfile::required_right_shift_after(
                            &acc_cards,
                            &acc_risers,
                            &child_profiles[k],
                            group_gap_x,
                        ) {
                            Some(lim) => desired.max(lim),
                            None => desired,
                        }
                    };
                    placed_dx[k] = dx;
                    for (&lvl, &(s0, s1)) in &child_profiles[k].spans_by_level {
                        let a = s0 + dx;
                        let b = s1 + dx;
                        acc_cards
                            .entry(lvl)
                            .and_modify(|cur| {
                                cur.0 = cur.0.min(a);
                                cur.1 = cur.1.max(b);
                            })
                            .or_insert((a, b));
                    }
                    for (&lvl, &(r0, r1, cnt)) in &child_profiles[k].risers_by_level {
                        let a = r0 + dx;
                        let b = r1 + dx;
                        acc_risers
                            .entry(lvl)
                            .and_modify(|cur| {
                                cur.0 = cur.0.min(a);
                                cur.1 = cur.1.max(b);
                                cur.2 += cnt;
                            })
                            .or_insert((a, b, cnt));
                    }
                }

                // Schar-Mitte über dem Mittel der Eltern-Ports zentrieren
                let desired_center = unpinned_children
                    .iter()
                    .map(|&c| nodes[c].parent_member_slot_dx)
                    .sum::<f64>()
                    / m as f64;
                let first_cx = placed_dx[0] + child_profiles[0].anchor_center_rel;
                let last_cx = placed_dx[m - 1] + child_profiles[m - 1].anchor_center_rel;
                let actual_center = (first_cx + last_cx) * 0.5;
                let recenter = desired_center - actual_center;
                for dx in &mut placed_dx {
                    *dx += recenter;
                }
            }

            for k in 0..m {
                let kc = unpinned_children[k];
                rel_shift_to_parent[kc] = placed_dx[k];
                my_profile.merge_from(&child_profiles[k], placed_dx[k]);
            }

            my_profile
        }

        // Mehrere Wurzel-Komponenten (sofern vorhanden) ebenfalls über Kontur zusammenführen
        let mut world_xs = vec![0.0f64; n];
        let mut world_ys = vec![0.0f64; n];

        let mut root_profiles: Vec<SubtreeContourProfile> = Vec::with_capacity(root_indices.len());
        for &r in &root_indices {
            if nodes[r].is_pinned {
                root_profiles.push(SubtreeContourProfile {
                    spans_by_level: BTreeMap::from([(
                        eff_levels[r],
                        (nodes[r].placed_x, nodes[r].placed_x + nodes[r].block_w),
                    )]),
                    risers_by_level: BTreeMap::new(),
                    max_level: eff_levels[r],
                    anchor_center_rel: nodes[r].block_w * 0.5,
                });
            } else {
                let cp = compact_bottom_up(
                    r,
                    &nodes,
                    &eff_levels,
                    deltas,
                    group_gap_x,
                    line_spacing,
                    riser_half_pad,
                    &mut rel_shift_to_parent,
                );
                root_profiles.push(cp);
            }
        }

        // Globales Zentrieren in der Zielform über alle Ebenen-Sehnen
        let mut root_world_xs = vec![0.0f64; root_indices.len()];
        let mut acc_global_cards = BTreeMap::new();
        let mut acc_global_risers = BTreeMap::new();
        for (ri, &r) in root_indices.iter().enumerate() {
            if nodes[r].is_pinned {
                root_world_xs[ri] = nodes[r].placed_x;
                continue;
            }
            let r_lvl = eff_levels[r];
            let r_top = start_top_y + band_rel_top.get(&r_lvl).copied().unwrap_or(0.0) + LEVEL_PAD_TOP;
            let r_h = band_content_h.get(&r_lvl).copied().unwrap_or(nodes[r].block_h);
            let (ax0, ax1) = free_span_at(r_top, r_h);
            let desired = (ax0 + ax1) * 0.5 - root_profiles[ri].anchor_center_rel;
            let rx = if ri == 0 {
                desired
            } else {
                match SubtreeContourProfile::required_right_shift_after(
                    &acc_global_cards,
                    &acc_global_risers,
                    &root_profiles[ri],
                    group_gap_x,
                ) {
                    Some(lim) => desired.max(lim),
                    None => desired,
                }
            };
            root_world_xs[ri] = rx;
            for (&lvl, &(s0, s1)) in &root_profiles[ri].spans_by_level {
                let a = s0 + rx;
                let b = s1 + rx;
                acc_global_cards
                    .entry(lvl)
                    .and_modify(|cur: &mut (f64, f64)| {
                        cur.0 = cur.0.min(a);
                        cur.1 = cur.1.max(b);
                    })
                    .or_insert((a, b));
            }
            for (&lvl, &(r0, r1, cnt)) in &root_profiles[ri].risers_by_level {
                let a = r0 + rx;
                let b = r1 + rx;
                acc_global_risers
                    .entry(lvl)
                    .and_modify(|cur: &mut (f64, f64, usize)| {
                        cur.0 = cur.0.min(a);
                        cur.1 = cur.1.max(b);
                        cur.2 += cnt;
                    })
                    .or_insert((a, b, cnt));
            }
        }

        // Top-Down-Koordinaten ausrollen (Welt-X & Band-Y)
        fn roll_out_coords(
            u: usize,
            base_x: f64,
            nodes: &[SolverGroupNode],
            eff_levels: &[usize],
            start_top_y: f64,
            band_rel_top: &BTreeMap<usize, f64>,
            rel_shift_to_parent: &[f64],
            world_xs: &mut [f64],
            world_ys: &mut [f64],
        ) {
            if nodes[u].is_pinned {
                world_xs[u] = nodes[u].placed_x;
                world_ys[u] = nodes[u].placed_y;
            } else {
                world_xs[u] = base_x;
                let lvl = eff_levels[u];
                world_ys[u] =
                    start_top_y + band_rel_top.get(&lvl).copied().unwrap_or(0.0) + LEVEL_PAD_TOP;
            }
            for &c in &nodes[u].child_group_indices {
                let next_x = world_xs[u] + rel_shift_to_parent[c];
                roll_out_coords(
                    c,
                    next_x,
                    nodes,
                    eff_levels,
                    start_top_y,
                    band_rel_top,
                    rel_shift_to_parent,
                    world_xs,
                    world_ys,
                );
            }
        }
        for (ri, &r) in root_indices.iter().enumerate() {
            roll_out_coords(
                r,
                root_world_xs[ri],
                &nodes,
                &eff_levels,
                start_top_y,
                &band_rel_top,
                &rel_shift_to_parent,
                &mut world_xs,
                &mut world_ys,
            );
        }

        // Globale Sehnen-Mitten-Ausrichtung: Passt die reale min..max Spannweite in die mittlere Zonen-Sehne?
        // Zentriere den gesamten unfixierten Baum in die BBox der engsten benutzten Sehnen (optimal bei Dreieck/Kreis/Fächer)
        if !root_indices.is_empty() && nodes.iter().any(|g| !g.is_pinned) {
            let mut min_chord_center = f64::INFINITY;
            let mut max_chord_center = f64::NEG_INFINITY;
            let mut span_sum = 0.0f64;
            let mut weight_sum = 0.0f64;
            let mut tree_min_x = f64::INFINITY;
            let mut tree_max_x = f64::NEG_INFINITY;
            for u in 0..n {
                if !nodes[u].is_pinned {
                    tree_min_x = tree_min_x.min(world_xs[u]);
                    tree_max_x = tree_max_x.max(world_xs[u] + nodes[u].block_w);
                }
            }
            for &lvl in band_rel_top.keys() {
                if !eff_levels.contains(&lvl) {
                    continue;
                }
                let y_top = start_top_y + band_rel_top[&lvl] + LEVEL_PAD_TOP;
                let rh = band_content_h[&lvl];
                let (ax0, ax1) = free_span_at(y_top, rh);
                let mid = (ax0 + ax1) * 0.5;
                min_chord_center = min_chord_center.min(mid);
                max_chord_center = max_chord_center.max(mid);
                span_sum += mid;
                weight_sum += 1.0;
            }
            if weight_sum > 0.0 && tree_min_x.is_finite() {
                let target_center = span_sum / weight_sum;
                let tree_center = (tree_min_x + tree_max_x) * 0.5;
                let dx_center = target_center - tree_center;
                // Überprüfe, ob dieser Shift die Root-Sehne einhält
                if dx_center.abs() > 0.5 {
                    let mut safe = true;
                    for pr in &pinned_rects {
                        for u in 0..n {
                            if !nodes[u].is_pinned {
                                let cand = Rect2D {
                                    x: world_xs[u] + dx_center,
                                    y: world_ys[u],
                                    w: nodes[u].block_w,
                                    h: nodes[u].block_h,
                                };
                                if cand.intersects_with_padding(pr, group_gap_x * 0.5) {
                                    safe = false;
                                    break;
                                }
                            }
                        }
                        if !safe {
                            break;
                        }
                    }
                    if safe {
                        for u in 0..n {
                            if !nodes[u].is_pinned {
                                world_xs[u] += dx_center;
                            }
                        }
                    }
                }
            }
        }

        // 4. Riser-Korridore auf übersprungenen Ebenen prüfen & Sehnen-Metrik pro Ebene berechnen
        let mut riser_bounds_by_lvl: BTreeMap<usize, Vec<(f64, f64)>> = BTreeMap::new();
        for u in 0..n {
            if nodes[u].is_pinned {
                continue;
            }
            if let Some(p_idx) = nodes[u].parent_group_idx {
                let p_lvl = eff_levels[p_idx];
                let c_lvl = eff_levels[u];
                if c_lvl > p_lvl + 1 {
                    let slot_world_x = world_xs[p_idx] + nodes[u].parent_member_slot_dx;
                    for skip_l in (p_lvl + 1)..c_lvl {
                        riser_bounds_by_lvl
                            .entry(skip_l)
                            .or_default()
                            .push((slot_world_x - riser_half_pad, slot_world_x + riser_half_pad));
                    }
                }
            }
        }

        let mut bands: BTreeMap<usize, BandLevelMetric> = BTreeMap::new();
        for (&lvl, &rel_top) in &band_rel_top {
            let content_h = band_content_h[&lvl];
            let abs_top = start_top_y + rel_top;
            let content_top_y = abs_top + LEVEL_PAD_TOP;
            let (ax0, ax1) = free_span_at(content_top_y, content_h);
            let avail_w = (ax1 - ax0).max(0.0);

            let mut occ_min = f64::INFINITY;
            let mut occ_max = f64::NEG_INFINITY;
            let mut unpinned_cnt = 0usize;
            let mut max_single_irred = 0.0f64;

            for u in 0..n {
                if eff_levels[u] == lvl && !nodes[u].is_pinned {
                    unpinned_cnt += 1;
                    occ_min = occ_min.min(world_xs[u]);
                    occ_max = occ_max.max(world_xs[u] + nodes[u].block_w);
                    max_single_irred = max_single_irred.max((nodes[u].block_w - avail_w).max(0.0));
                }
            }
            let level_has_risers = riser_bounds_by_lvl.contains_key(&lvl);
            if let Some(rs) = riser_bounds_by_lvl.get(&lvl) {
                for &(ra, rb) in rs {
                    occ_min = occ_min.min(ra);
                    occ_max = occ_max.max(rb);
                }
            }

            let span_w = if occ_min.is_finite() {
                (occ_max - occ_min).max(0.0)
            } else {
                0.0
            };

            // Überschuss relativ zu Sehnenbreite UND tatsächlicher Clip-Überschreitung bei >=2 Elementen
            let overflow_span = if unpinned_cnt == 0 {
                0.0
            } else if unpinned_cnt == 1 && !level_has_risers {
                // Eine einzelne unpinned Geschwistergruppe ohne konkurrierende Riser darf kontrolliert überragen (Invariante 1!)
                0.0
            } else {
                let over_width = (span_w - avail_w - max_single_irred).max(0.0);
                let out_left = if occ_min.is_finite() {
                    (ax0 - occ_min - max_single_irred * 0.5).max(0.0)
                } else {
                    0.0
                };
                let out_right = if occ_max.is_finite() {
                    (occ_max - ax1 - max_single_irred * 0.5).max(0.0)
                } else {
                    0.0
                };
                over_width.max(out_left + out_right)
            };

            bands.insert(
                lvl,
                BandLevelMetric {
                    level: lvl,
                    avail_w,
                    overflow_px: overflow_span,
                },
            );
        }

        let total_overflow: f64 = bands.values().map(|b| b.overflow_px).sum();

        EvalPassResult {
            zone,
            bands,
            placed_xs: world_xs,
            placed_ys: world_ys,
            effective_levels: eff_levels,
            total_overflow,
            total_used_h,
            usable_h,
            start_top_y,
        }
    };

    // Stufe 2 & 3 Iterativer Solver (max. 3 Re-Scales bei echtem Höhen-/Flächenmangel)
    let mut final_deltas = vec![0usize; n];
    let mut final_eval = evaluate_deltas(world_scale, &final_deltas);

    for scale_pass in 0..3usize {
        let mut deltas = vec![0usize; n];
        let mut cur_eval = evaluate_deltas(world_scale, &deltas);

        on_progress(DesignSolveProgressPayload {
            document_id: doc.id.clone(),
            phase: "packing".to_string(),
            percent: 50 + (scale_pass as u8) * 14,
            processed: scale_pass + 1,
            total: 3,
            message: format!("Teilbaum-Kontur & Teleskopierung (Durchgang {}/3)…", scale_pass + 1),
        });

        // Optimierungs-Schleife: Behebe Sehnen-Überläufe durch Stufe 2 (Teleskopieren) & Stufe 3 (Blatt-Terrassen)
        for _step in 0..32usize {
            if cur_eval.total_overflow <= 1.0 {
                break;
            }

            // Primäre Engpass-Ebene: wurzelnächste Ebene mit overflow > 1.0 und >= 2 konkurrierenden Elementen
            let bottleneck_lvl = cur_eval
                .bands
                .values()
                .filter(|b| b.overflow_px > 1.0)
                .min_by_key(|b| b.level)
                .map(|b| b.level);
            let Some(b_lvl) = bottleneck_lvl else {
                break;
            };

            // Kandidaten sammeln:
            // - alle unpinned Gruppen auf b_lvl
            // - deren Elterngruppen, falls mehrere Zweige auf b_lvl konkurrieren
            let mut cand_indices: Vec<usize> = (0..n)
                .filter(|&u| {
                    !nodes[u].is_pinned
                        && nodes[u].parent_group_idx.is_some()
                        && cur_eval.effective_levels[u] == b_lvl
                })
                .collect();
            if cand_indices.len() < 2 {
                // Prüfe Vorfahren eine Ebene darunter, die breite Nachkommen auf b_lvl werfen
                let mut parent_cands: HashSet<usize> = HashSet::new();
                for u in 0..n {
                    if !nodes[u].is_pinned && cur_eval.effective_levels[u] == b_lvl {
                        let mut cur = nodes[u].parent_group_idx;
                        while let Some(p) = cur {
                            if !nodes[p].is_pinned && nodes[p].parent_group_idx.is_some() {
                                parent_cands.insert(p);
                            }
                            cur = nodes[p].parent_group_idx;
                        }
                    }
                }
                for pc in parent_cands {
                    if !cand_indices.contains(&pc) {
                        cand_indices.push(pc);
                    }
                }
            }

            if cand_indices.is_empty() {
                break;
            }

            // Sortiere Kandidaten nach aktuellem placed_x (Bestimmung der inneren Mitte für das Bogen-/Kronen-Prinzip)
            cand_indices.sort_by(|&a, &b| {
                cur_eval.placed_xs[a]
                    .partial_cmp(&cur_eval.placed_xs[b])
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

            let height_budget_tight = cur_eval.total_used_h >= cur_eval.usable_h * 0.96;
            let k_cands = cand_indices.len();
            let center_rank = (k_cands.saturating_sub(1)) as f64 * 0.5;
            let avg_block_w = cand_indices.iter().map(|&u| nodes[u].block_w).sum::<f64>()
                / k_cands.max(1) as f64;

            // Maximale Teilbaum-Tiefe unter den Nachbarn auf b_lvl (für klare Kronen-Freihöhe ΔL_clear)
            let max_desc_depth_among_cands = cand_indices
                .iter()
                .map(|&u| {
                    fn max_lvl_in_sub(idx: usize, nodes: &[SolverGroupNode], lvls: &[usize]) -> usize {
                        let mut m = lvls[idx];
                        for &c in &nodes[idx].child_group_indices {
                            m = m.max(max_lvl_in_sub(c, nodes, lvls));
                        }
                        m
                    }
                    max_lvl_in_sub(u, &nodes, &cur_eval.effective_levels)
                        .saturating_sub(cur_eval.effective_levels[u])
                })
                .max()
                .unwrap_or(0);

            let all_leaves_on_bottleneck = cand_indices
                .iter()
                .all(|&u| nodes[u].descendant_group_count == 0);

            let mut best_choice: Option<(usize, usize, f64, EvalPassResult)> = None;

            for (rank, &u) in cand_indices.iter().enumerate() {
                // Schrittweiten festlegen:
                // - Stufe 2 (Teleskopieren): add_dl in {1, 2, ΔL_clear}
                // - Stufe 3 (Blatt-Terrassen / knappes Höhenbudget): bevorzugt +1
                let mut steps: Vec<usize> = vec![1];
                if !height_budget_tight && !all_leaves_on_bottleneck {
                    if max_desc_depth_among_cands >= 1 {
                        let clear_dl = (max_desc_depth_among_cands + 1).clamp(2, 4);
                        if !steps.contains(&2) {
                            steps.push(2);
                        }
                        if !steps.contains(&clear_dl) {
                            steps.push(clear_dl);
                        }
                    }
                }

                // Schütze vor extrem tiefer einseitiger Schachtelung (> 8 Stufen gesamt)
                if deltas[u] >= 6 {
                    continue;
                }

                for add_dl in steps {
                    let mut sim_deltas = deltas.clone();
                    sim_deltas[u] += add_dl;
                    let sim_eval = evaluate_deltas(world_scale, &sim_deltas);
                    let gain = cur_eval.total_overflow - sim_eval.total_overflow;
                    if gain <= 4.0 {
                        continue;
                    }

                    let norm_dist_from_mid = if k_cands <= 1 {
                        0.0
                    } else {
                        (rank as f64 - center_rank).abs() / (k_cands as f64 * 0.5).max(1.0)
                    };
                    let crown_bonus = if nodes[u].descendant_group_count > 0 && !height_budget_tight {
                        (nodes[u].max_subtree_crown_w / avg_block_w.max(80.0)).min(2.5) * 18.0
                    } else {
                        0.0
                    };
                    let leaf_terrace_bonus =
                        if (height_budget_tight || all_leaves_on_bottleneck)
                            && nodes[u].descendant_group_count == 0
                            && add_dl == 1
                        {
                            24.0
                        } else {
                            0.0
                        };
                    let prev_over_h = (cur_eval.total_used_h - cur_eval.usable_h).max(0.0);
                    let new_over_h = (sim_eval.total_used_h - sim_eval.usable_h).max(0.0);
                    let extra_height = (new_over_h - prev_over_h).max(0.0);
                    let height_penalty = if sim_eval.total_used_h > cur_eval.usable_h * 1.03 {
                        extra_height * 4.0
                    } else {
                        extra_height * 0.35
                    };

                    let score = gain / (add_dl as f64).powf(0.65)
                        + crown_bonus
                        + leaf_terrace_bonus
                        - 0.25 * norm_dist_from_mid * avg_block_w
                        - height_penalty;

                    if best_choice
                        .as_ref()
                        .is_none_or(|(_, _, best_sc, _)| score > *best_sc)
                    {
                        best_choice = Some((u, add_dl, score, sim_eval));
                    }
                }
            }

            if let Some((best_u, add_dl, _, next_eval)) = best_choice {
                deltas[best_u] += add_dl;
                cur_eval = next_eval;
            } else {
                break;
            }
        }

        final_deltas = deltas;
        final_eval = cur_eval;

        // Feste Form nur sanft hochskalieren, falls selbst nach Stufe 1-3 die Höhe oder Residuen nicht passen
        let needs_scale_boost = final_eval.total_used_h > final_eval.usable_h * 1.04
            || final_eval.total_overflow > 24.0;
        if needs_scale_boost && scale_pass < 2 {
            let h_ratio = if final_eval.total_used_h > final_eval.usable_h * 1.04 {
                final_eval.total_used_h / (final_eval.usable_h * 0.94)
            } else {
                1.0
            };
            let w_ratio = if final_eval.total_overflow > 24.0 {
                let worst_need = final_eval
                    .bands
                    .values()
                    .filter(|b| b.overflow_px > 1.0)
                    .map(|b| (b.avail_w + b.overflow_px) / b.avail_w.max(120.0))
                    .fold(1.0f64, f64::max);
                worst_need
            } else {
                1.0
            };
            let boost = h_ratio.max(w_ratio).clamp(1.04, 1.85);
            world_scale = (world_scale * boost).clamp(0.35, 24.0);
        } else {
            break;
        }
    }

    // Ergebnisse zurück ins Dokument schreiben (100% Band- & level_offset-basiert!)
    for (u, g) in nodes.iter().enumerate() {
        let dl = final_deltas[u] as i32;
        if !g.is_pinned {
            for mid in &g.member_ids {
                if pinned_person_ids.contains(mid) {
                    continue;
                }
                if let Some(pr) = doc.person_rules.iter_mut().find(|r| r.person_id == *mid) {
                    if !pr.layout_override.is_pinned {
                        pr.level_offset = dl;
                    }
                } else if dl > 0 {
                    doc.person_rules.push(PersonDesignRuleDto {
                        person_id: mid.clone(),
                        is_hidden: false,
                        custom_group_key: None,
                        level_offset: dl,
                        implex_active_parent_id: None,
                        split_children_by_marriage: false,
                        layout_override: LayoutOverrideDto::default(),
                        needs_review: false,
                        review_reason: None,
                        auto_placed_at: None,
                    });
                }
            }
        }
    }

    let final_zone_id = if final_eval.zone.id == "__virtual_canvas_zone__" {
        None
    } else {
        Some(final_eval.zone.id.clone())
    };
    let any_telescoped = final_deltas.iter().any(|&d| d > 0);

    let mut placed_count = 0usize;
    for (u, g) in nodes.iter().enumerate() {
        if g.is_pinned {
            continue;
        }
        let px = (final_eval.placed_xs[u] * 10.0).round() / 10.0;
        let py = (final_eval.placed_ys[u] * 10.0).round() / 10.0;
        let auto_tf = Transform2DDto {
            x: px,
            y: py,
            rotation_deg: 0.0,
            scale: 1.0,
        };
        if let Some(existing) = doc.group_rules.iter_mut().find(|r| r.group_key == g.group_key) {
            if existing.layout_override.is_pinned {
                continue;
            }
            existing.anchor_parent_id = g.anchor_parent_id.clone();
            existing.dock_target_group_key = None;
            existing.level_override = None;
            existing.detach_from_level_band = false;
            existing.target_zone_id = final_zone_id.clone();
            existing.auto_transform = Some(auto_tf);
            existing.relative_delta_x = 0.0;
            existing.layout_override.offset_x = 0.0;
            existing.layout_override.offset_y = 0.0;
        } else {
            doc.group_rules.push(GroupDesignRuleDto {
                group_key: g.group_key.clone(),
                anchor_parent_id: g.anchor_parent_id.clone(),
                max_columns_per_row: None,
                relative_delta_x: 0.0,
                dock_target_group_key: None,
                custom_member_ids: None,
                level_override: None,
                detach_from_level_band: false,
                target_zone_id: final_zone_id.clone(),
                auto_transform: Some(auto_tf),
                layout_override: LayoutOverrideDto::default(),
            });
        }
        placed_count += 1;
    }

    doc.placement_settings.break_generation_levels = any_telescoped;
    doc.placement_settings.solved_origin_x = Some(0.0);
    doc.placement_settings.solved_top_y =
        Some((final_eval.start_top_y * 10.0).round() / 10.0);

    (world_scale, placed_count)
}

// ============================================================================
// Inkrementeller Modus (Lebende Dokumente: needs_review, is_pinned-Treue)
// ============================================================================

fn run_incremental_doc_placement(
    doc: &mut DesignDocumentDto,
    person_by_id: &HashMap<&str, &Person>,
    stammahn_id: &str,
    sub_documents: &HashMap<String, DesignDocumentDto>,
    card_hints: &[CardLocalGeometryHint],
    explicit_new_ids: Option<&[String]>,
    reports: &mut Vec<IncrementalPlacementReport>,
) {
    let graph_data = build_doc_graph_and_local_layout(doc, person_by_id, stammahn_id, sub_documents, true);
    if graph_data.visible_ids.is_empty() {
        return;
    }

    let hint_by_pid: HashMap<&str, &CardLocalGeometryHint> = card_hints
        .iter()
        .filter(|h| h.owner_document_id == doc.id)
        .map(|h| (h.person_id.as_str(), h))
        .collect();

    let mut rule_idx_by_pid: HashMap<String, usize> = doc
        .person_rules
        .iter()
        .enumerate()
        .map(|(idx, pr)| (pr.person_id.clone(), idx))
        .collect();

    let known_set: HashSet<String> = doc.known_person_ids.iter().cloned().collect();
    let explicit_set: HashSet<String> = explicit_new_ids
        .map(|s| s.iter().cloned().collect())
        .unwrap_or_default();
    let now_iso = chrono::Utc::now().to_rfc3339();

    // Baseline setzen falls known_person_ids noch initial leer war und keine expliziten Neuzugänge übergeben wurden
    let has_existing_reviews = doc.person_rules.iter().any(|r| r.needs_review);
    if known_set.is_empty() && !has_existing_reviews && explicit_set.is_empty() {
        doc.known_person_ids = graph_data.visible_ids.clone();
        return;
    }

    let mut to_place: Vec<String> = Vec::new();
    for pid in &graph_data.visible_ids {
        let is_explicit_new = explicit_set.contains(pid);
        let is_unseen = (!known_set.is_empty() || has_existing_reviews) && !known_set.contains(pid);

        if is_explicit_new || is_unseen {
            if !doc.known_person_ids.contains(pid) {
                doc.known_person_ids.push(pid.clone());
            }
            if pid != &doc.root_person_id {
                let r_idx = if let Some(&idx) = rule_idx_by_pid.get(pid) {
                    idx
                } else {
                    doc.person_rules.push(PersonDesignRuleDto {
                        person_id: pid.clone(),
                        is_hidden: false,
                        custom_group_key: None,
                        level_offset: 0,
                        implex_active_parent_id: None,
                        split_children_by_marriage: false,
                        layout_override: LayoutOverrideDto::default(),
                        needs_review: true,
                        review_reason: Some("incremental_insert".to_string()),
                        auto_placed_at: Some(now_iso.clone()),
                    });
                    let idx = doc.person_rules.len() - 1;
                    rule_idx_by_pid.insert(pid.clone(), idx);
                    idx
                };
                doc.person_rules[r_idx].needs_review = true;
                if doc.person_rules[r_idx].review_reason.is_none() {
                    doc.person_rules[r_idx].review_reason = Some("incremental_insert".to_string());
                }
                if doc.person_rules[r_idx].auto_placed_at.is_none() {
                    doc.person_rules[r_idx].auto_placed_at = Some(now_iso.clone());
                }
                if !doc.person_rules[r_idx].layout_override.is_pinned {
                    to_place.push(pid.clone());
                }
            }
        } else if let Some(&r_idx) = rule_idx_by_pid.get(pid) {
            let pr = &doc.person_rules[r_idx];
            if pr.needs_review && !pr.layout_override.is_pinned && pid != &doc.root_person_id {
                to_place.push(pid.clone());
            }
        }
    }

    if to_place.is_empty() {
        return;
    }
    let to_place_set: HashSet<String> = to_place.iter().cloned().collect();

    // Bestehende (gepinnte & bereits platzierte) Kacheln als feste Hindernis-Rechtecke einsammeln
    let mut occupied: HashMap<String, Rect2D> = HashMap::new();
    for pid in &graph_data.visible_ids {
        if to_place_set.contains(pid) {
            continue;
        }
        let ovr = rule_idx_by_pid
            .get(pid)
            .map(|&idx| &doc.person_rules[idx].layout_override);
        let rect = if let Some(hint) = hint_by_pid.get(pid.as_str()) {
            Rect2D {
                x: hint.base_x + ovr.map(|o| o.offset_x).unwrap_or(0.0),
                y: hint.base_y + ovr.map(|o| o.offset_y).unwrap_or(0.0),
                w: hint.width,
                h: hint.height,
            }
        } else {
            let (bx, by) = graph_data.local_card_pos.get(pid).copied().unwrap_or((100.0, 60.0));
            let (w, h) = graph_data.card_dims.get(pid).copied().unwrap_or((170.0, 68.0));
            Rect2D {
                x: bx + ovr.map(|o| o.offset_x).unwrap_or(0.0),
                y: by + ovr.map(|o| o.offset_y).unwrap_or(0.0),
                w,
                h,
            }
        };
        occupied.insert(pid.clone(), rect);
    }

    let step_y_dir = if doc.growth_direction == "top_down" {
        1.0
    } else {
        -1.0
    };
    let card_pad = 16.0;

    for pid in to_place {
        let (base_x, base_y, cw, ch) = if let Some(hint) = hint_by_pid.get(pid.as_str()) {
            (hint.base_x, hint.base_y, hint.width, hint.height)
        } else {
            let (bx, by) = graph_data.local_card_pos.get(&pid).copied().unwrap_or((100.0, 60.0));
            let (w, h) = graph_data.card_dims.get(&pid).copied().unwrap_or((170.0, 68.0));
            (bx, by, w, h)
        };

        // Nächsten bereits platzierten Verwandten als lokalen Anker bestimmen (Elter -> Kind -> Partner)
        let parent_id = hint_by_pid
            .get(pid.as_str())
            .and_then(|h| h.parent_person_id.clone())
            .or_else(|| graph_data.parent_of.get(&pid).and_then(|o| o.clone()));
        let child_id = graph_data
            .children_of
            .get(&pid)
            .and_then(|kids| kids.iter().find(|k| occupied.contains_key(*k)).cloned());
        let spouse_id = person_by_id
            .get(pid.as_str())
            .and_then(|p| p.spouses.iter().find(|s| occupied.contains_key(&s.id)).map(|s| s.id.clone()));

        let anchor_rel_id = parent_id
            .filter(|id| occupied.contains_key(id))
            .or(child_id)
            .or(spouse_id);

        let anchor_target = if let Some(ref rel_id) = anchor_rel_id {
            let ar = occupied[rel_id];
            if Some(rel_id) == graph_data.children_of.get(&pid).and_then(|v| v.first()) {
                Vec2::new(ar.x, ar.y - step_y_dir * (ch + 56.0))
            } else {
                Vec2::new(ar.x + ar.w + 22.0, ar.y + step_y_dir * (ar.h + 44.0) * 0.4)
            }
        } else {
            Vec2::new(base_x, base_y)
        };

        // Spiralsuche nach der nächsten kollisionsfreien Stelle rund um den Verwandten-Anker
        let mut chosen = Rect2D {
            x: anchor_target.x,
            y: anchor_target.y,
            w: cw,
            h: ch,
        };
        let mut best_dist = f64::INFINITY;
        let step_x = (cw * 0.55).max(80.0);
        let step_y = (ch * 0.6).max(52.0);
        'ring_search: for ring in 0..=20i32 {
            for dx_i in -ring..=ring {
                for dy_i in -ring..=ring {
                    if ring > 0 && dx_i.abs() != ring && dy_i.abs() != ring {
                        continue;
                    }
                    let cand = Rect2D {
                        x: anchor_target.x + dx_i as f64 * step_x,
                        y: anchor_target.y + dy_i as f64 * step_y,
                        w: cw,
                        h: ch,
                    };
                    let collides = occupied
                        .values()
                        .any(|r| cand.intersects_with_padding(r, card_pad));
                    if !collides {
                        let d = (cand.x - anchor_target.x).hypot(cand.y - anchor_target.y);
                        if d < best_dist {
                            best_dist = d;
                            chosen = cand;
                            if ring == 0 {
                                break 'ring_search;
                            }
                        }
                    }
                }
            }
            if best_dist.is_finite() {
                break;
            }
        }

        let off_x = ((chosen.x - base_x) * 10.0).round() / 10.0;
        let off_y = ((chosen.y - base_y) * 10.0).round() / 10.0;
        if let Some(&r_idx) = rule_idx_by_pid.get(&pid) {
            let pr = &mut doc.person_rules[r_idx];
            pr.layout_override.offset_x = off_x;
            pr.layout_override.offset_y = off_y;
            pr.layout_override.is_pinned = false;
            pr.needs_review = true;
        }
        occupied.insert(pid.clone(), chosen);
        reports.push(IncrementalPlacementReport {
            document_id: doc.id.clone(),
            person_id: pid,
            anchor_relative_id: anchor_rel_id,
            offset_x: off_x,
            offset_y: off_y,
            needs_review: true,
        });
    }
}

// ============================================================================
// Haupt-Pipeline: `solve_design_bundle_in_memory` & SQLite-Persistenz
// ============================================================================

pub fn solve_design_bundle_in_memory<F>(
    mut bundle: DesignTreeBundleDto,
    persons: &[Person],
    request: &DesignSolveRequest,
    on_progress: F,
) -> Result<DesignSolveResult, String>
where
    F: Fn(DesignSolveProgressPayload),
{
    let t_start = Instant::now();
    let doc_id = request.document_id.clone();
    on_progress(DesignSolveProgressPayload {
        document_id: doc_id.clone(),
        phase: "loading".to_string(),
        percent: 5,
        processed: 0,
        total: persons.len(),
        message: "Bereite Baum-Topologie und Kachelmetriken vor…".to_string(),
    });

    let person_by_id: HashMap<&str, &Person> =
        persons.iter().map(|p| (p.id.as_str(), p)).collect();
    let stammahn_id = bundle.root_document.root_person_id.clone();

    let mut incremental_placements: Vec<IncrementalPlacementReport> = Vec::new();
    let mut subtree_reports: Vec<SubtreePlacementReport> = Vec::new();

    if request.mode == SolveMode::Incremental {
        on_progress(DesignSolveProgressPayload {
            document_id: doc_id.clone(),
            phase: "incremental".to_string(),
            percent: 35,
            processed: 0,
            total: bundle.sub_documents.len() + 1,
            message: "Suche kollisionsfreie Positionen für neue Personen…".to_string(),
        });

        let sub_docs_snapshot = bundle.sub_documents.clone();
        run_incremental_doc_placement(
            &mut bundle.root_document,
            &person_by_id,
            &stammahn_id,
            &sub_docs_snapshot,
            &request.card_hints,
            request.new_person_ids.as_deref(),
            &mut incremental_placements,
        );

        let sub_keys: Vec<String> = bundle.sub_documents.keys().cloned().collect();
        for sid in sub_keys {
            if let Some(mut sub_doc) = bundle.sub_documents.remove(&sid) {
                run_incremental_doc_placement(
                    &mut sub_doc,
                    &person_by_id,
                    &stammahn_id,
                    &bundle.sub_documents,
                    &request.card_hints,
                    request.new_person_ids.as_deref(),
                    &mut incremental_placements,
                );
                bundle.sub_documents.insert(sid, sub_doc);
            }
        }

        on_progress(DesignSolveProgressPayload {
            document_id: doc_id,
            phase: "done".to_string(),
            percent: 100,
            processed: incremental_placements.len(),
            total: incremental_placements.len(),
            message: format!(
                "{} neue/ungeprüfte Person(en) nachplatziert.",
                incremental_placements.len()
            ),
        });

        let world_scale = bundle.root_document.placement_settings.computed_world_scale;
        return Ok(DesignSolveResult {
            computed_world_scale: world_scale,
            master_card_scale: 1.0,
            effective_layout_mode: bundle.root_document.placement_settings.layout_mode.clone(),
            overlap_count_after_relaxation: 0,
            edge_crossing_estimate_before: 0,
            edge_crossing_estimate_after: 0,
            subtree_reports,
            incremental_placements,
            elapsed_ms: t_start.elapsed().as_millis() as u64,
            bundle,
        });
    }

    // ========================================================================
    // SolveMode::Full — Skalierung, Harmonisierung, Zonen-Packing & Relaxation
    // ========================================================================
    let master_graph = build_doc_graph_and_local_layout(
        &bundle.root_document,
        &person_by_id,
        &stammahn_id,
        &bundle.sub_documents,
        true,
    );
    let hint_by_anchor: HashMap<&str, &SubtreeLocalGeometryHint> = request
        .subtree_hints
        .iter()
        .map(|h| (h.anchor_person_id.as_str(), h))
        .collect();

    let (mut bg_nat_w, mut bg_nat_h) = (
        request.bg_natural_width.unwrap_or(1200.0).max(120.0),
        request.bg_natural_height.unwrap_or(900.0).max(120.0),
    );
    if let Some(ref bg_id) = bundle.root_document.bg_asset_id {
        if let Some(meta) = bundle.media_metas.get(bg_id) {
            if request.bg_natural_width.is_none() && meta.width > 0 {
                bg_nat_w = meta.width as f64;
            }
            if request.bg_natural_height.is_none() && meta.height > 0 {
                bg_nat_h = meta.height as f64;
            }
        }
    }
    let user_bg_scale = request.bg_user_scale.unwrap_or(1.0).clamp(0.1, 10.0);
    let bg_origin = request
        .bg_origin
        .map(|o| Vec2::new(o[0], o[1]))
        .unwrap_or(Vec2::new(0.0, 0.0));

    let mut zones_norm: Vec<ZoneNormGeom> = if bundle.root_document.target_zones.is_empty() {
        vec![default_virtual_zone_norm()]
    } else {
        let mut sorted = bundle.root_document.target_zones.clone();
        sorted.sort_by_key(|z| z.sort_order);
        sorted.iter().map(build_zone_norm_geom).collect()
    };
    if zones_norm.is_empty() {
        zones_norm.push(default_virtual_zone_norm());
    }

    // Master-Kacheln (außerhalb inline-Subbäumen) Flächenbeitrag bestimmen
    let mut master_only_area = 0.0f64;
    let mut parent_anchor_pos: HashMap<String, Vec2> = HashMap::new();
    for (pid, &(x, y)) in &master_graph.local_card_pos {
        let (w, h) = master_graph.card_dims.get(pid).copied().unwrap_or((170.0, 68.0));
        master_only_area += (w + 20.0) * (h + 24.0);
        parent_anchor_pos.insert(pid.clone(), Vec2::new(x + w * 0.5, y + h * 0.5));
    }

    // Direct inline mounted subtree items einsammeln
    let mounted_anchor_ids: HashSet<String> = bundle
        .root_document
        .subtree_mounts
        .iter()
        .filter(|sm| sm.display_mode != "capsule" && bundle.sub_documents.contains_key(&sm.sub_document_id))
        .map(|sm| sm.anchor_person_id.clone())
        .collect();

    let find_ancestor_subtree = |anchor_id: &str| -> Option<String> {
        let mut cursor = master_graph
            .parent_of
            .get(anchor_id)
            .and_then(|o| o.clone())
            .or_else(|| {
                person_by_id
                    .get(anchor_id)
                    .and_then(|p| p.parent_ids.first().cloned())
            });
        let mut visited = HashSet::new();
        while let Some(pid) = cursor {
            if !visited.insert(pid.clone()) {
                break;
            }
            if pid != anchor_id && mounted_anchor_ids.contains(&pid) {
                return Some(pid);
            }
            cursor = master_graph
                .parent_of
                .get(&pid)
                .and_then(|o| o.clone())
                .or_else(|| {
                    person_by_id
                        .get(pid.as_str())
                        .and_then(|p| p.parent_ids.first().cloned())
                });
        }
        None
    };

    let mut items: Vec<SubtreeSolverItem> = Vec::new();
    for (idx, sm) in bundle.root_document.subtree_mounts.iter().enumerate() {
        if sm.display_mode == "capsule" {
            continue;
        }
        let Some(sub_doc) = bundle.sub_documents.get(&sm.sub_document_id) else {
            continue;
        };

        let hint = hint_by_anchor.get(sm.anchor_person_id.as_str()).copied();
        let (local_frame, base_pivot, _sub_count, profile_name) = if let Some(h) = hint {
            (
                (h.local_x, h.local_y, h.width.max(80.0), h.height.max(60.0)),
                Vec2::new(h.pivot_x, h.pivot_y),
                h.person_count.max(1),
                h.card_density_profile
                    .clone()
                    .unwrap_or_else(|| sub_doc.card_density_profile.clone()),
            )
        } else {
            let sub_graph = build_doc_graph_and_local_layout(
                sub_doc,
                &person_by_id,
                &stammahn_id,
                &bundle.sub_documents,
                true,
            );
            (
                sub_graph.local_frame,
                Vec2::new(sub_graph.pivot.0, sub_graph.pivot.1),
                sub_graph.visible_ids.len().max(1),
                sub_doc.card_density_profile.clone(),
            )
        };

        let name_font_px = hint
            .and_then(|h| h.name_font_size_px)
            .unwrap_or_else(|| profile_spec(&profile_name).name_font_px);

        let parent_in_master = hint
            .and_then(|h| h.parent_in_master_id.clone())
            .or_else(|| {
                master_graph
                    .parent_of
                    .get(&sm.anchor_person_id)
                    .and_then(|p| p.clone())
            });
        let parent_subtree_anchor = find_ancestor_subtree(&sm.anchor_person_id);

        let composed = compose_transform(&sm.auto_transform, &sm.layout_override);
        let init_scale = if sm.layout_override.is_pinned {
            composed.scale.clamp(0.2, 4.0)
        } else {
            1.0
        };
        let mut solver_item = SubtreeSolverItem {
            anchor_person_id: sm.anchor_person_id.clone(),
            parent_in_master_id: parent_in_master,
            parent_subtree_anchor,
            base_frame: local_frame,
            base_pivot,
            name_font_px,
            is_pinned: sm.layout_override.is_pinned,
            explicit_zone_id: sm.target_zone_id.clone(),
            assigned_zone_idx: 0,
            assignment_reason: String::new(),
            scale: init_scale,
            rotation_deg: if sm.layout_override.is_pinned {
                composed.rotation_deg
            } else {
                0.0
            },
            world_center: Vec2::new(0.0, 0.0),
            initial_parent_order: idx,
        };
        let pivot_world_now = Vec2::new(
            solver_item.base_pivot.x + composed.x,
            solver_item.base_pivot.y + composed.y,
        );
        solver_item.world_center = solver_item.box_center_from_world_pivot(pivot_world_now);
        items.push(solver_item);
    }

    on_progress(DesignSolveProgressPayload {
        document_id: doc_id.clone(),
        phase: "scaling".to_string(),
        percent: 25,
        processed: 0,
        total: items.len().max(1),
        message: "Berechne Kachel-Harmonisierung & Welt-Skalierung…".to_string(),
    });

    // Vorläufige Container-Fläche bei scale = 1.0 ermitteln
    let pad = bundle.root_document.placement_settings.container_padding_px.max(4.0);
    let unscaled_containers_area: f64 = items
        .iter()
        .map(|it| (it.base_frame.2 + 20.0 + pad) * (it.base_frame.3 + 36.0 + pad) * it.scale * it.scale)
        .sum();
    let total_raw_content_area = (unscaled_containers_area + master_only_area * 0.4).max(40_000.0);

    let bg_base_w = bg_nat_w * user_bg_scale;
    let bg_base_h = bg_nat_h * user_bg_scale;
    let norm_zone_cap_sum: f64 = zones_norm
        .iter()
        .map(|z| z.area_norm * z.target_fill_ratio)
        .sum::<f64>()
        .max(0.08);
    let world_scale_init = ((1.18 * total_raw_content_area) / (bg_base_w * bg_base_h * norm_zone_cap_sum))
        .sqrt()
        .clamp(0.35, 24.0);

    let growth_dir = bundle.root_document.growth_direction.clone();
    let zones_world_init: Vec<ZoneWorldGeom> = zones_norm
        .iter()
        .map(|zn| zn.project_to_world(bg_origin, bg_base_w * world_scale_init, bg_base_h * world_scale_init, &growth_dir))
        .collect();

    let fallback_root_pos = zones_world_init
        .first()
        .map(|z| z.centroid)
        .unwrap_or(Vec2::new(bg_origin.x + 200.0, bg_origin.y + 200.0));

    // Erstzuweisung in vorläufige Welt-Zonen (für fit_scale pro Subbaum & harmonisierte Skalierung)
    assign_subtrees_to_zones(&mut items, &zones_world_init, &parent_anchor_pos, fallback_root_pos);

    let master_font_px = profile_spec(&bundle.root_document.card_density_profile).name_font_px;
    let avg_zone_cap = zones_world_init.iter().map(|z| z.capacity_area).sum::<f64>()
        / items.len().max(1) as f64;
    let (master_card_scale, scaled_subtrees_area) = harmonize_subtree_scales(
        &mut items,
        master_font_px,
        &bundle.root_document.placement_settings.scale_harmonization,
        &zones_world_init,
        avg_zone_cap,
    );

    // Finaler `computedWorldScale` aus den harmonisierten Container-Flächen (+ Lesbarkeits-Mindestgrößen)
    let mut final_content_area = (scaled_subtrees_area + master_only_area * 0.4).max(40_000.0);
    // Stelle sicher, dass jedes Zonen-BBox mindestens die breiteste zugewiesene Kachel-/Subbaum-Breite fasst
    let mut computed_world_scale =
        ((1.18 * final_content_area) / (bg_base_w * bg_base_h * norm_zone_cap_sum))
            .sqrt()
            .clamp(0.35, 24.0);

    for z in &zones_norm {
        let mut needed_area_in_z = 0.0;
        let z_check = z.project_to_world(
            bg_origin,
            bg_base_w * computed_world_scale,
            bg_base_h * computed_world_scale,
            &growth_dir,
        );
        for it in items.iter().filter(|it| zones_world_init[it.assigned_zone_idx].id == z.id) {
            needed_area_in_z += (it.base_frame.2 + 24.0) * (it.base_frame.3 + 40.0) * it.scale * it.scale;
        }
        if needed_area_in_z > z_check.capacity_area && z_check.capacity_area > 1.0 {
            let boost = (needed_area_in_z / z_check.capacity_area).sqrt();
            computed_world_scale = (computed_world_scale * boost * 1.08).clamp(0.35, 28.0);
        }
    }
    let _ = &mut final_content_area;

    let zones_world: Vec<ZoneWorldGeom> = zones_norm
        .iter()
        .map(|zn| {
            zn.project_to_world(
                bg_origin,
                bg_base_w * computed_world_scale,
                bg_base_h * computed_world_scale,
                &growth_dir,
            )
        })
        .collect();

    // Endgültige Zonen-Zuweisung mit aktualisierten Zonen-Kapazitäten (nur unpinned zurücksetzen)
    for it in &mut items {
        if !it.is_pinned {
            it.assigned_zone_idx = 0;
            it.assignment_reason.clear();
        }
    }
    assign_subtrees_to_zones(&mut items, &zones_world, &parent_anchor_pos, fallback_root_pos);

    on_progress(DesignSolveProgressPayload {
        document_id: doc_id.clone(),
        phase: "packing".to_string(),
        percent: 45,
        processed: 0,
        total: items.len().max(1),
        message: format!("Ordne {} Subbäume in {} Zielzone(n) ein…", items.len(), zones_world.len()),
    });

    let crossing_before = count_subtree_edge_crossings(&items, &parent_anchor_pos, fallback_root_pos);

    pack_subtrees_inside_zones(&mut items, &zones_world, pad, &growth_dir);

    let settings = &bundle.root_document.placement_settings;
    let do_relax = settings.enable_force_relaxation || settings.layout_mode != "hierarchical_bands";
    let overlap_count_after_relaxation = if do_relax {
        relax_subtree_obbs(
            &mut items,
            &zones_world,
            &parent_anchor_pos,
            fallback_root_pos,
            pad,
            settings.relaxation_iterations.max(40),
            settings.crossing_weight,
            &doc_id,
            &on_progress,
        )
    } else {
        0
    };

    let crossing_after = count_subtree_edge_crossings(&items, &parent_anchor_pos, fallback_root_pos);

    // Ergebnisse zurück ins Bundle schreiben (is_pinned bleibt 100% unberührt!)
    let item_by_anchor: HashMap<String, &SubtreeSolverItem> = items
        .iter()
        .map(|it| (it.anchor_person_id.clone(), it))
        .collect();

    let break_bands = bundle.root_document.placement_settings.break_generation_levels
        || bundle.root_document.placement_settings.layout_mode == "shape_packed";

    for sm in &mut bundle.root_document.subtree_mounts {
        if let Some(&solved) = item_by_anchor.get(&sm.anchor_person_id) {
            let z_id = zones_world.get(solved.assigned_zone_idx).map(|z| z.id.clone());
            let effective_z_id = if z_id.as_deref() == Some("__virtual_canvas_zone__") {
                None
            } else {
                z_id
            };

            if solved.is_pinned {
                subtree_reports.push(SubtreePlacementReport {
                    anchor_person_id: sm.anchor_person_id.clone(),
                    sub_document_id: sm.sub_document_id.clone(),
                    resolved_zone_id: sm.target_zone_id.clone().or(effective_z_id),
                    assignment_reason: "pinned".to_string(),
                    auto_transform: sm.auto_transform.clone(),
                    applied_card_scale: sm.auto_transform.scale * sm.layout_override.scale,
                    is_pinned: true,
                });
                continue;
            }

            let target_pivot_world = solved.world_pivot_from_box_center();
            let auto_tf = Transform2DDto {
                x: ((target_pivot_world.x - solved.base_pivot.x) * 10.0).round() / 10.0,
                y: ((target_pivot_world.y - solved.base_pivot.y) * 10.0).round() / 10.0,
                rotation_deg: normalize_angle_deg((solved.rotation_deg * 10.0).round() / 10.0),
                scale: (solved.scale * 1000.0).round() / 1000.0,
            };
            sm.auto_transform = auto_tf.clone();
            sm.detach_from_level_bands = break_bands;

            subtree_reports.push(SubtreePlacementReport {
                anchor_person_id: sm.anchor_person_id.clone(),
                sub_document_id: sm.sub_document_id.clone(),
                resolved_zone_id: effective_z_id,
                assignment_reason: solved.assignment_reason.clone(),
                auto_transform: auto_tf,
                applied_card_scale: solved.scale,
                is_pinned: false,
            });
        }
    }

    // Einheitlicher 0°-Kontur-Solver für Dokumente mit Zielzonen (Subbaum oder Master ohne Inline-Subtrees)
    let mut contour_placed_groups = 0usize;
    if !bundle.root_document.target_zones.is_empty() && items.is_empty() {
        let primary_zone_norm = zones_norm[0].clone();
        let (contour_world_scale, placed_cnt) = solve_document_contour_groups(
            &mut bundle.root_document,
            &master_graph,
            &person_by_id,
            &bundle.sub_documents,
            &primary_zone_norm,
            bg_origin,
            bg_base_w,
            bg_base_h,
            computed_world_scale,
            &request.group_hints,
            request.zone_reference_rect,
            &on_progress,
        );
        computed_world_scale = contour_world_scale;
        contour_placed_groups = placed_cnt;
    }

    let rounded_world_scale = (computed_world_scale * 1000.0).round() / 1000.0;
    bundle.root_document.placement_settings.computed_world_scale = rounded_world_scale;

    on_progress(DesignSolveProgressPayload {
        document_id: doc_id,
        phase: "done".to_string(),
        percent: 100,
        processed: if contour_placed_groups > 0 { contour_placed_groups } else { items.len() },
        total: if contour_placed_groups > 0 { contour_placed_groups } else { items.len() },
        message: if contour_placed_groups > 0 {
            format!(
                "Kontur-Placement abgeschlossen (Weltfaktor {:.2}×, {} Gruppen).",
                rounded_world_scale, contour_placed_groups
            )
        } else {
            format!(
                "Auto-Placement abgeschlossen (Weltfaktor {:.2}×, {} Container).",
                rounded_world_scale,
                items.len()
            )
        },
    });

    Ok(DesignSolveResult {
        computed_world_scale: rounded_world_scale,
        master_card_scale: (master_card_scale * 1000.0).round() / 1000.0,
        effective_layout_mode: bundle.root_document.placement_settings.layout_mode.clone(),
        overlap_count_after_relaxation,
        edge_crossing_estimate_before: crossing_before,
        edge_crossing_estimate_after: crossing_after,
        subtree_reports,
        incremental_placements,
        elapsed_ms: t_start.elapsed().as_millis() as u64,
        bundle,
    })
}

/// Schreibt Solver-Ergebnisse atomar in SQLite zurück, ohne manuelle `is_pinned`-Overrides zu überschreiben.
pub fn persist_solved_bundle(conn: &mut Connection, bundle: &DesignTreeBundleDto) -> Result<(), String> {
    let tx = crate::db::begin_write_tx(conn).map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();

    let all_docs: Vec<&DesignDocumentDto> = std::iter::once(&bundle.root_document)
        .chain(bundle.sub_documents.values())
        .collect();

    for doc in all_docs {
        let settings_json =
            serde_json::to_string(&doc.placement_settings).map_err(|e| e.to_string())?;
        let known_json =
            serde_json::to_string(&doc.known_person_ids).map_err(|e| e.to_string())?;
        tx.execute(
            "UPDATE design_documents SET
                placement_settings_json = ?1,
                known_person_ids_json = ?2,
                updated_at = ?3
             WHERE id = ?4",
            params![settings_json, known_json, now, doc.id],
        )
        .map_err(|e| e.to_string())?;

        for sm in &doc.subtree_mounts {
            if sm.layout_override.is_pinned {
                continue;
            }
            tx.execute(
                "UPDATE design_subtree_mounts SET
                    detach_from_level_bands = ?1,
                    auto_x = ?2,
                    auto_y = ?3,
                    auto_rotation_deg = ?4,
                    auto_scale = ?5
                 WHERE parent_document_id = ?6 AND anchor_person_id = ?7",
                params![
                    if sm.detach_from_level_bands { 1 } else { 0 },
                    sm.auto_transform.x,
                    sm.auto_transform.y,
                    sm.auto_transform.rotation_deg,
                    sm.auto_transform.scale,
                    doc.id,
                    sm.anchor_person_id
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        for gr in &doc.group_rules {
            if gr.layout_override.is_pinned {
                continue;
            }
            let members_json = gr
                .custom_member_ids
                .as_ref()
                .and_then(|v| serde_json::to_string(v).ok());
            let (auto_x, auto_y, auto_rot, auto_scale) = match &gr.auto_transform {
                Some(tf) => (Some(tf.x), Some(tf.y), tf.rotation_deg, tf.scale),
                None => (None, None, 0.0, 1.0),
            };
            let anchor_parent = gr.anchor_parent_id.as_ref().filter(|pid| {
                tx.query_row(
                    "SELECT count(*) FROM individuals WHERE id = ?1",
                    [pid],
                    |r| r.get::<_, i64>(0),
                )
                .unwrap_or(0)
                    > 0
            });
            tx.execute(
                "INSERT INTO design_group_rules (
                    document_id, group_key, anchor_parent_id, max_columns_per_row,
                    relative_delta_x, dock_target_group_key, custom_member_ids_json, level_override,
                    detach_from_level_band, target_zone_id, auto_x, auto_y, auto_rotation_deg, auto_scale,
                    override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)
                 ON CONFLICT(document_id, group_key) DO UPDATE SET
                    dock_target_group_key = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.dock_target_group_key ELSE excluded.dock_target_group_key END,
                    level_override = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.level_override ELSE excluded.level_override END,
                    detach_from_level_band = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.detach_from_level_band ELSE excluded.detach_from_level_band END,
                    target_zone_id = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.target_zone_id ELSE excluded.target_zone_id END,
                    auto_x = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.auto_x ELSE excluded.auto_x END,
                    auto_y = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.auto_y ELSE excluded.auto_y END,
                    auto_rotation_deg = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.auto_rotation_deg ELSE excluded.auto_rotation_deg END,
                    auto_scale = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.auto_scale ELSE excluded.auto_scale END,
                    relative_delta_x = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.relative_delta_x ELSE excluded.relative_delta_x END,
                    override_offset_x = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.override_offset_x ELSE excluded.override_offset_x END,
                    override_offset_y = CASE WHEN design_group_rules.is_pinned = 1 THEN design_group_rules.override_offset_y ELSE excluded.override_offset_y END",
                params![
                    doc.id,
                    gr.group_key,
                    anchor_parent,
                    gr.max_columns_per_row,
                    gr.relative_delta_x,
                    gr.dock_target_group_key,
                    members_json,
                    gr.level_override,
                    if gr.detach_from_level_band { 1 } else { 0 },
                    gr.target_zone_id,
                    auto_x,
                    auto_y,
                    auto_rot,
                    auto_scale,
                    gr.layout_override.offset_x,
                    gr.layout_override.offset_y,
                    gr.layout_override.rotation_deg,
                    gr.layout_override.scale,
                    if gr.layout_override.is_pinned { 1 } else { 0 },
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        for pr in &doc.person_rules {
            if pr.layout_override.is_pinned {
                continue;
            }
            let p_ok: bool = tx
                .query_row(
                    "SELECT count(*) FROM individuals WHERE id = ?1",
                    [&pr.person_id],
                    |r| r.get::<_, i64>(0),
                )
                .unwrap_or(0)
                > 0;
            if !p_ok {
                continue;
            }
            tx.execute(
                "INSERT INTO design_person_rules (
                    document_id, person_id, is_hidden, custom_group_key, level_offset,
                    implex_active_parent_id, split_children_by_marriage,
                    override_offset_x, override_offset_y, override_rotation_deg, override_scale, is_pinned,
                    needs_review, review_reason, auto_placed_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
                 ON CONFLICT(document_id, person_id) DO UPDATE SET
                    level_offset = CASE WHEN design_person_rules.is_pinned = 1 THEN design_person_rules.level_offset ELSE excluded.level_offset END,
                    override_offset_x = CASE WHEN design_person_rules.is_pinned = 1 THEN design_person_rules.override_offset_x ELSE excluded.override_offset_x END,
                    override_offset_y = CASE WHEN design_person_rules.is_pinned = 1 THEN design_person_rules.override_offset_y ELSE excluded.override_offset_y END,
                    override_rotation_deg = CASE WHEN design_person_rules.is_pinned = 1 THEN design_person_rules.override_rotation_deg ELSE excluded.override_rotation_deg END,
                    override_scale = CASE WHEN design_person_rules.is_pinned = 1 THEN design_person_rules.override_scale ELSE excluded.override_scale END,
                    needs_review = MAX(design_person_rules.needs_review, excluded.needs_review),
                    review_reason = COALESCE(design_person_rules.review_reason, excluded.review_reason),
                    auto_placed_at = COALESCE(design_person_rules.auto_placed_at, excluded.auto_placed_at)",
                params![
                    doc.id,
                    pr.person_id,
                    if pr.is_hidden { 1 } else { 0 },
                    pr.custom_group_key,
                    pr.level_offset,
                    pr.implex_active_parent_id,
                    if pr.split_children_by_marriage { 1 } else { 0 },
                    pr.layout_override.offset_x,
                    pr.layout_override.offset_y,
                    pr.layout_override.rotation_deg,
                    pr.layout_override.scale,
                    if pr.layout_override.is_pinned { 1 } else { 0 },
                    if pr.needs_review { 1 } else { 0 },
                    pr.review_reason,
                    pr.auto_placed_at
                ],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn solve_design_layout_in_db<F>(
    conn: &mut Connection,
    request: DesignSolveRequest,
    on_progress: F,
) -> Result<DesignSolveResult, String>
where
    F: Fn(DesignSolveProgressPayload),
{
    let bundle = design_repo::load_design_tree_bundle(conn, &request.document_id)?;
    let persons = crate::get_all_persons_internal(conn)?;
    let mut solved = solve_design_bundle_in_memory(bundle, &persons, &request, on_progress)?;
    persist_solved_bundle(conn, &solved.bundle)?;
    solved.bundle = design_repo::load_design_tree_bundle(conn, &request.document_id)?;
    Ok(solved)
}

// ============================================================================
// Unit Tests (Stufe 3)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design_repo::{PlacementSettingsDto, SubtreeMountRuleDto};

    fn seed_test_family_tree(conn: &mut Connection) {
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, death_date, json_data) VALUES
              ('I1', 'I1', 'Heinrich', 'Weber', 'M', '1850', '1920', '{}'),
              ('I2', 'I2', 'Maria', 'Weber', 'F', '1854', '1928', '{}'),
              ('I3', 'I3', 'Wilhelm', 'Weber', 'M', '1880', '1950', '{}'),
              ('I4', 'I4', 'Anna', 'Weber', 'F', '1883', '1958', '{}'),
              ('I5', 'I5', 'Karl', 'Weber', 'M', '1886', '1962', '{}'),
              ('I6', 'I6', 'Bernard', 'Weber', 'M', '1910', '1980', '{}'),
              ('I7', 'I7', 'Clara', 'Weber', 'F', '1914', '1992', '{}'),
              ('I8', 'I8', 'Emil', 'Weber', 'M', '1912', '1985', '{}'),
              ('I9', 'I9', 'Luise', 'Weber', 'F', '1916', '1999', '{}');

            INSERT INTO families (id, xref_id, husband_id, wife_id, marriage_date, is_divorced, json_data) VALUES
              ('F1', 'F1', 'I1', 'I2', '1878', 0, '{}');

            INSERT INTO parent_child (family_id, child_id) VALUES
              ('F1', 'I3'),
              ('F1', 'I4'),
              ('F1', 'I5');

            INSERT INTO families (id, xref_id, husband_id, wife_id, json_data) VALUES
              ('F2', 'F2', 'I3', NULL, '{}'),
              ('F3', 'F3', 'I5', NULL, '{}');

            INSERT INTO parent_child (family_id, child_id) VALUES
              ('F2', 'I6'),
              ('F2', 'I7'),
              ('F3', 'I8'),
              ('F3', 'I9');

            INSERT INTO root_ancestors (person_id, starting_code) VALUES ('I1', '1');
            INSERT INTO proband_henry_codes (proband_id, person_id, henry_code, generation) VALUES
              ('I1', 'I1', '1', 1),
              ('I1', 'I3', '11', 2),
              ('I1', 'I4', '12', 2),
              ('I1', 'I5', '13', 2),
              ('I1', 'I6', '111', 3),
              ('I1', 'I7', '112', 3),
              ('I1', 'I8', '131', 3),
              ('I1', 'I9', '132', 3);
            ",
        )
        .unwrap();
    }

    fn base_doc(id: &str, name: &str, root: &str, kind: &str, profile: &str) -> DesignDocumentDto {
        DesignDocumentDto {
            id: id.to_string(),
            name: name.to_string(),
            root_person_id: root.to_string(),
            document_kind: kind.to_string(),
            growth_direction: "bottom_up".to_string(),
            lineage_policy: "patrilinear".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            enable_line_bridges: true,
            card_density_profile: profile.to_string(),
            card_config_json: "{}".to_string(),
            card_display_config: Some(CardDisplayConfigDto::default()),
            bg_asset_id: None,
            bg_config_json: None,
            placement_settings: PlacementSettingsDto::default(),
            known_person_ids: Vec::new(),
            show_master_root_tree: true,
            target_zones: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
            person_rules: Vec::new(),
            group_rules: Vec::new(),
            subtree_mounts: Vec::new(),
            edge_waypoints: Vec::new(),
        }
    }

    #[test]
    fn test_card_scale_harmonization_enforces_min_name_font_size() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);

        let sub_a = base_doc("sub_a", "Zweig Wilhelm", "I3", "subtree", "narrow");
        let sub_b = base_doc("sub_b", "Zweig Karl", "I5", "subtree", "detail");
        design_repo::save_design_document(&mut conn, sub_a, false).unwrap();
        design_repo::save_design_document(&mut conn, sub_b, false).unwrap();

        let mut master = base_doc("master_h", "Master Harmonisierung", "I1", "master", "standard");
        master.placement_settings = PlacementSettingsDto {
            layout_mode: "shape_packed".to_string(),
            break_generation_levels: true,
            enable_force_relaxation: true,
            relaxation_iterations: 60,
            container_padding_px: 20.0,
            crossing_weight: 10.0,
            computed_world_scale: 1.0,
            scale_harmonization: CardScaleHarmonizationDto {
                mode: "bounded_ratio".to_string(),
                min_relative_scale: 0.70,
                max_relative_scale: 1.40,
                min_name_font_size_px: 13.0, // > narrow (10px) und > detail (12px)!
                harmonize_card_profile: true,
            },
            ..Default::default()
        };
        master.target_zones = vec![DesignTargetZoneDto {
            id: "z_tight".to_string(),
            name: "Kleine Zone".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.2, 0.2], [0.5, 0.2], [0.5, 0.5], [0.2, 0.5]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.35,
        }];
        master.subtree_mounts = vec![
            SubtreeMountRuleDto {
                anchor_person_id: "I3".to_string(),
                sub_document_id: "sub_a".to_string(),
                display_mode: "inline".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: Some("z_tight".to_string()),
                detach_from_level_bands: false,
                auto_transform: Transform2DDto::default(),
                layout_override: LayoutOverrideDto::default(),
            },
            SubtreeMountRuleDto {
                anchor_person_id: "I5".to_string(),
                sub_document_id: "sub_b".to_string(),
                display_mode: "inline".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: Some("z_tight".to_string()),
                detach_from_level_bands: false,
                auto_transform: Transform2DDto::default(),
                layout_override: LayoutOverrideDto::default(),
            },
        ];
        design_repo::save_design_document(&mut conn, master, false).unwrap();

        let result = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "master_h".to_string(),
                mode: SolveMode::Full,
                bg_natural_width: Some(800.0),
                bg_natural_height: Some(600.0),
                bg_user_scale: None,
                bg_origin: None,
                subtree_hints: Vec::new(),
                card_hints: Vec::new(),
                group_hints: Vec::new(),
                zone_reference_rect: None,
                new_person_ids: None,
            },
            |_| {},
        )
        .unwrap();

        assert_eq!(result.subtree_reports.len(), 2);
        let rep_a = result
            .subtree_reports
            .iter()
            .find(|r| r.anchor_person_id == "I3")
            .unwrap();
        let rep_b = result
            .subtree_reports
            .iter()
            .find(|r| r.anchor_person_id == "I5")
            .unwrap();

        // Prüfe harte Lesbarkeits-Schranke: narrow (10px) * scale >= 13.0px; detail (12px) * scale >= 13.0px
        assert!(
            rep_a.applied_card_scale * 10.0 + 1e-3 >= 13.0,
            "narrow Schriftgröße unterschritt 13px: {}",
            rep_a.applied_card_scale * 10.0
        );
        assert!(
            rep_b.applied_card_scale * 12.0 + 1e-3 >= 13.0,
            "detail Schriftgröße unterschritt 13px: {}",
            rep_b.applied_card_scale * 12.0
        );
        assert!(result.computed_world_scale > 1.0);
    }

    #[test]
    fn test_obb_relaxation_in_polygon_and_sector_preserves_pinned_and_inner_geometry() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);

        let mut sub_pinned = base_doc("sub_p", "Gepinnter Zweig", "I3", "subtree", "standard");
        // Innere Personen-Regel im isolierten Subbaum speichern (darf vom Master-Solver NIE verändert werden!)
        sub_pinned.person_rules.push(PersonDesignRuleDto {
            person_id: "I6".to_string(),
            is_hidden: false,
            custom_group_key: None,
            level_offset: 0,
            implex_active_parent_id: None,
            split_children_by_marriage: false,
            layout_override: LayoutOverrideDto {
                offset_x: 33.0,
                offset_y: -17.0,
                rotation_deg: 0.0,
                scale: 1.0,
                is_pinned: true,
            },
            needs_review: false,
            review_reason: None,
            auto_placed_at: None,
        });
        let sub_free = base_doc("sub_f", "Freier Zweig", "I5", "subtree", "standard");
        design_repo::save_design_document(&mut conn, sub_pinned, false).unwrap();
        design_repo::save_design_document(&mut conn, sub_free, false).unwrap();

        let mut master = base_doc("master_obb", "Master OBB", "I1", "master", "standard");
        master.placement_settings = PlacementSettingsDto {
            layout_mode: "shape_packed".to_string(),
            break_generation_levels: true,
            enable_force_relaxation: true,
            relaxation_iterations: 120,
            container_padding_px: 20.0,
            crossing_weight: 10.0,
            computed_world_scale: 1.0,
            scale_harmonization: CardScaleHarmonizationDto::default(),
            ..Default::default()
        };
        master.target_zones = vec![
            DesignTargetZoneDto {
                id: "z_poly".to_string(),
                name: "Ast-Polygon".to_string(),
                sort_order: 0,
                shape: TargetZoneShapeDto::Polygon {
                    points: vec![[0.05, 0.1], [0.55, 0.1], [0.55, 0.85], [0.05, 0.85]],
                },
                guide_axis: Some(vec![[0.2, 0.8], [0.45, 0.15]]),
                allow_auto_rotation: true,
                target_fill_ratio: 0.70,
            },
            DesignTargetZoneDto {
                id: "z_fan".to_string(),
                name: "Krone Fächer".to_string(),
                sort_order: 1,
                shape: TargetZoneShapeDto::CircleSector {
                    cx: 0.72,
                    cy: 0.82,
                    inner_radius: 0.12,
                    outer_radius: 0.55,
                    start_angle_deg: -115.0,
                    end_angle_deg: -65.0,
                },
                guide_axis: None,
                allow_auto_rotation: true,
                target_fill_ratio: 0.65,
            },
        ];

        master.subtree_mounts = vec![
            SubtreeMountRuleDto {
                anchor_person_id: "I3".to_string(),
                sub_document_id: "sub_p".to_string(),
                display_mode: "inline".to_string(),
                relative_delta_x: 111.0,
                target_zone_id: Some("z_poly".to_string()),
                detach_from_level_bands: true,
                auto_transform: Transform2DDto {
                    x: 10.0,
                    y: 20.0,
                    rotation_deg: 12.0,
                    scale: 1.0,
                },
                layout_override: LayoutOverrideDto {
                    offset_x: 111.0,
                    offset_y: -44.0,
                    rotation_deg: 25.0,
                    scale: 1.15,
                    is_pinned: true,
                },
            },
            SubtreeMountRuleDto {
                anchor_person_id: "I5".to_string(),
                sub_document_id: "sub_f".to_string(),
                display_mode: "inline".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: None, // soll per FFD / Vererbung platziert werden!
                detach_from_level_bands: false,
                auto_transform: Transform2DDto::default(),
                layout_override: LayoutOverrideDto::default(),
            },
        ];
        design_repo::save_design_document(&mut conn, master, false).unwrap();

        let result = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "master_obb".to_string(),
                mode: SolveMode::Full,
                bg_natural_width: Some(1400.0),
                bg_natural_height: Some(1000.0),
                bg_user_scale: None,
                bg_origin: None,
                subtree_hints: Vec::new(),
                card_hints: Vec::new(),
                group_hints: Vec::new(),
                zone_reference_rect: None,
                new_person_ids: None,
            },
            |_| {},
        )
        .unwrap();

        assert_eq!(result.overlap_count_after_relaxation, 0);

        let loaded = design_repo::load_design_tree_bundle(&conn, "master_obb").unwrap();
        let pinned_mount = loaded
            .root_document
            .subtree_mounts
            .iter()
            .find(|m| m.anchor_person_id == "I3")
            .unwrap();
        // Gepinnter Container muss bit-identisch unberührt bleiben!
        assert!(pinned_mount.layout_override.is_pinned);
        assert!((pinned_mount.layout_override.offset_x - 111.0).abs() < 1e-6);
        assert!((pinned_mount.layout_override.offset_y - (-44.0)).abs() < 1e-6);
        assert!((pinned_mount.layout_override.rotation_deg - 25.0).abs() < 1e-6);
        assert!((pinned_mount.layout_override.scale - 1.15).abs() < 1e-6);
        assert!((pinned_mount.auto_transform.x - 10.0).abs() < 1e-6);

        // Freier Subbaum wurde strikt aufrecht (0°) in Zielzone platziert & entkoppelt
        let free_mount = loaded
            .root_document
            .subtree_mounts
            .iter()
            .find(|m| m.anchor_person_id == "I5")
            .unwrap();
        assert!(!free_mount.layout_override.is_pinned);
        assert!(free_mount.detach_from_level_bands);
        assert!(free_mount.auto_transform.rotation_deg.abs() < 1e-6);

        // Innere Geometrie im Sub-Dokument `sub_p` muss 1:1 unverändert bleiben
        let inner_rule = loaded
            .sub_documents
            .get("sub_p")
            .unwrap()
            .person_rules
            .iter()
            .find(|r| r.person_id == "I6")
            .unwrap();
        assert!((inner_rule.layout_override.offset_x - 33.0).abs() < 1e-6);
        assert!((inner_rule.layout_override.offset_y - (-17.0)).abs() < 1e-6);
        assert!(inner_rule.layout_override.is_pinned);
    }

    #[test]
    fn test_incremental_placement_for_new_person_preserves_pinned_and_needs_review() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);

        let mut master = base_doc("master_inc", "Master Inkrementell", "I1", "master", "standard");
        master.known_person_ids = vec![
            "I1", "I3", "I4", "I5", "I6", "I7", "I8", "I9",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        // I6 manuell pinnen
        master.person_rules.push(PersonDesignRuleDto {
            person_id: "I6".to_string(),
            is_hidden: false,
            custom_group_key: None,
            level_offset: 0,
            implex_active_parent_id: None,
            split_children_by_marriage: false,
            layout_override: LayoutOverrideDto {
                offset_x: 55.0,
                offset_y: 12.0,
                rotation_deg: 5.0,
                scale: 1.0,
                is_pinned: true,
            },
            needs_review: false,
            review_reason: None,
            auto_placed_at: None,
        });
        design_repo::save_design_document(&mut conn, master, false).unwrap();

        // Nachträglicher Neuzugang I10 (Kind von I3) in DB einfügen
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data)
            VALUES ('I10', 'I10', 'Neugeborenes', 'Weber', 'M', '1920', '{}');
            INSERT INTO parent_child (family_id, child_id) VALUES ('F2', 'I10');
            ",
        )
        .unwrap();

        let result = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "master_inc".to_string(),
                mode: SolveMode::Incremental,
                bg_natural_width: None,
                bg_natural_height: None,
                bg_user_scale: None,
                bg_origin: None,
                subtree_hints: Vec::new(),
                card_hints: Vec::new(),
                group_hints: Vec::new(),
                zone_reference_rect: None,
                new_person_ids: Some(vec!["I10".to_string()]),
            },
            |_| {},
        )
        .unwrap();

        assert_eq!(result.incremental_placements.len(), 1);
        assert_eq!(result.incremental_placements[0].person_id, "I10");
        assert!(result.incremental_placements[0].needs_review);

        let reloaded = design_repo::load_design_document(&conn, "master_inc").unwrap();
        let rule_pinned = reloaded
            .person_rules
            .iter()
            .find(|r| r.person_id == "I6")
            .unwrap();
        assert!(rule_pinned.layout_override.is_pinned);
        assert!((rule_pinned.layout_override.offset_x - 55.0).abs() < 1e-6);

        let rule_new = reloaded
            .person_rules
            .iter()
            .find(|r| r.person_id == "I10")
            .unwrap();
        assert!(rule_new.needs_review);
        assert!(!rule_new.layout_override.is_pinned);
        assert_eq!(rule_new.review_reason.as_deref(), Some("incremental_insert"));
        assert!(reloaded.known_person_ids.contains(&"I10".to_string()));
    }

    #[test]
    fn test_card_display_config_drives_world_scale() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);

        let sub_a = base_doc("sub_cfg", "Sub Config", "I3", "subtree", "standard");
        design_repo::save_design_document(&mut conn, sub_a, false).unwrap();

        let mut master_min = base_doc("m_min", "Minimal", "I1", "master", "standard");
        let mut cfg_min = CardDisplayConfigDto::default();
        cfg_min.show_birth_date = false;
        cfg_min.show_death_date = false;
        cfg_min.show_spouse_name = false;
        cfg_min.show_marriage_date = false;
        cfg_min.show_henry_id = false;
        master_min.card_display_config = Some(cfg_min);
        master_min.placement_settings.layout_mode = "shape_packed".to_string();
        master_min.subtree_mounts = vec![SubtreeMountRuleDto {
            anchor_person_id: "I3".to_string(),
            sub_document_id: "sub_cfg".to_string(),
            display_mode: "inline".to_string(),
            relative_delta_x: 0.0,
            target_zone_id: None,
            detach_from_level_bands: false,
            auto_transform: Transform2DDto::default(),
            layout_override: LayoutOverrideDto::default(),
        }];

        let mut master_full = master_min.clone();
        master_full.id = "m_full".to_string();
        let mut cfg_full = CardDisplayConfigDto::default();
        cfg_full.life_dates_layout = "multi".to_string();
        cfg_full.show_birth_place = true;
        cfg_full.show_death_place = true;
        cfg_full.show_spouse_name = true;
        cfg_full.show_spouse_henry_id = true;
        cfg_full.show_marriage_place = true;
        master_full.card_display_config = Some(cfg_full);

        let persons = crate::get_all_persons_internal(&conn).unwrap();
        let bundle_min = DesignTreeBundleDto {
            root_document: master_min,
            sub_documents: HashMap::from([(
                "sub_cfg".to_string(),
                base_doc("sub_cfg", "Sub Minimal", "I3", "subtree", "standard"),
            )]),
            media_assets: HashMap::new(),
            media_metas: HashMap::new(),
        };
        let mut sub_full = base_doc("sub_cfg", "Sub Full", "I3", "subtree", "standard");
        sub_full.card_display_config = bundle_min
            .root_document
            .card_display_config
            .clone();
        sub_full.card_display_config = master_full.card_display_config.clone();

        let bundle_full = DesignTreeBundleDto {
            root_document: master_full,
            sub_documents: HashMap::from([("sub_cfg".to_string(), sub_full)]),
            media_assets: HashMap::new(),
            media_metas: HashMap::new(),
        };

        let req = DesignSolveRequest {
            document_id: "m_min".to_string(),
            mode: SolveMode::Full,
            bg_natural_width: Some(800.0),
            bg_natural_height: Some(600.0),
            bg_user_scale: None,
            bg_origin: None,
            subtree_hints: Vec::new(),
            card_hints: Vec::new(),
            group_hints: Vec::new(),
            zone_reference_rect: None,
            new_person_ids: None,
        };
        let res_min = solve_design_bundle_in_memory(bundle_min, &persons, &req, |_| {}).unwrap();
        let res_full = solve_design_bundle_in_memory(
            bundle_full,
            &persons,
            &DesignSolveRequest {
                document_id: "m_full".to_string(),
                ..req
            },
            |_| {},
        )
        .unwrap();

        assert!(
            res_full.computed_world_scale > res_min.computed_world_scale,
            "Volle CardDisplayConfig ({}) muss größeren Welt-Faktor ergeben als minimale ({})",
            res_full.computed_world_scale,
            res_min.computed_world_scale
        );
    }

    #[test]
    fn test_unassigned_subtree_inherits_parent_zone_and_ffd_capacity() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);

        let sub_parent = base_doc("sub_par", "Parent-Zweig", "I3", "subtree", "standard");
        let sub_child = base_doc("sub_ch", "Kind-Zweig", "I6", "subtree", "standard");
        let sub_other = base_doc("sub_oth", "Anderer Zweig", "I5", "subtree", "standard");
        design_repo::save_design_document(&mut conn, sub_parent, false).unwrap();
        design_repo::save_design_document(&mut conn, sub_child, false).unwrap();
        design_repo::save_design_document(&mut conn, sub_other, false).unwrap();

        let mut master = base_doc("master_inh", "Vererbung & FFD", "I1", "master", "standard");
        master.placement_settings.layout_mode = "shape_packed".to_string();
        master.placement_settings.break_generation_levels = true;
        master.target_zones = vec![
            DesignTargetZoneDto {
                id: "z_alpha".to_string(),
                name: "Alpha".to_string(),
                sort_order: 0,
                shape: TargetZoneShapeDto::Polygon {
                    points: vec![[0.05, 0.05], [0.48, 0.05], [0.48, 0.95], [0.05, 0.95]],
                },
                guide_axis: None,
                allow_auto_rotation: false,
                target_fill_ratio: 0.7,
            },
            DesignTargetZoneDto {
                id: "z_beta".to_string(),
                name: "Beta".to_string(),
                sort_order: 1,
                shape: TargetZoneShapeDto::Polygon {
                    points: vec![[0.52, 0.05], [0.95, 0.05], [0.95, 0.95], [0.52, 0.95]],
                },
                guide_axis: None,
                allow_auto_rotation: false,
                target_fill_ratio: 0.7,
            },
        ];
        master.subtree_mounts = vec![
            SubtreeMountRuleDto {
                anchor_person_id: "I3".to_string(),
                sub_document_id: "sub_par".to_string(),
                display_mode: "inline".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: Some("z_beta".to_string()),
                detach_from_level_bands: false,
                auto_transform: Transform2DDto::default(),
                layout_override: LayoutOverrideDto::default(),
            },
            SubtreeMountRuleDto {
                anchor_person_id: "I6".to_string(), // Kind von I3 -> muss z_beta erben!
                sub_document_id: "sub_ch".to_string(),
                display_mode: "inline".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: None,
                detach_from_level_bands: false,
                auto_transform: Transform2DDto::default(),
                layout_override: LayoutOverrideDto::default(),
            },
            SubtreeMountRuleDto {
                anchor_person_id: "I5".to_string(), // Unabhängig -> FFD in Alpha (sort_order 0)!
                sub_document_id: "sub_oth".to_string(),
                display_mode: "inline".to_string(),
                relative_delta_x: 0.0,
                target_zone_id: None,
                detach_from_level_bands: false,
                auto_transform: Transform2DDto::default(),
                layout_override: LayoutOverrideDto::default(),
            },
        ];
        design_repo::save_design_document(&mut conn, master, false).unwrap();

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "master_inh".to_string(),
                mode: SolveMode::Full,
                bg_natural_width: Some(1600.0),
                bg_natural_height: Some(1000.0),
                bg_user_scale: None,
                bg_origin: None,
                subtree_hints: Vec::new(),
                card_hints: Vec::new(),
                group_hints: Vec::new(),
                zone_reference_rect: None,
                new_person_ids: None,
            },
            |_| {},
        )
        .unwrap();

        let rep_child = res.subtree_reports.iter().find(|r| r.anchor_person_id == "I6").unwrap();
        let rep_other = res.subtree_reports.iter().find(|r| r.anchor_person_id == "I5").unwrap();
        assert_eq!(rep_child.resolved_zone_id.as_deref(), Some("z_beta"));
        assert_eq!(rep_child.assignment_reason, "inherited");
        assert_eq!(rep_other.assignment_reason, "ffd_capacity");
        assert_eq!(result_overlap_zero(&res), 0);
    }

    fn result_overlap_zero(res: &DesignSolveResult) -> usize {
        res.overlap_count_after_relaxation
    }

    #[test]
    fn test_incremental_placement_inside_isolated_subtree_preserves_pinned_and_reviews() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);

        let mut sub_wilhelm = base_doc("sub_w", "Zweig Wilhelm", "I3", "subtree", "standard");
        sub_wilhelm.known_person_ids = vec!["I3".to_string(), "I6".to_string(), "I7".to_string()];
        // Bestehende Karte I7 im Subbaum festpinnen
        sub_wilhelm.person_rules.push(PersonDesignRuleDto {
            person_id: "I7".to_string(),
            is_hidden: false,
            custom_group_key: None,
            level_offset: 0,
            implex_active_parent_id: None,
            split_children_by_marriage: false,
            layout_override: LayoutOverrideDto {
                offset_x: -40.0,
                offset_y: 18.0,
                rotation_deg: 0.0,
                scale: 1.0,
                is_pinned: true,
            },
            needs_review: false,
            review_reason: None,
            auto_placed_at: None,
        });
        design_repo::save_design_document(&mut conn, sub_wilhelm, false).unwrap();

        let mut master = base_doc("master_sub_inc", "Master + Sub", "I1", "master", "standard");
        master.known_person_ids = vec!["I1".to_string(), "I3".to_string(), "I4".to_string(), "I5".to_string(), "I8".to_string(), "I9".to_string()];
        master.subtree_mounts.push(SubtreeMountRuleDto {
            anchor_person_id: "I3".to_string(),
            sub_document_id: "sub_w".to_string(),
            display_mode: "inline".to_string(),
            relative_delta_x: 0.0,
            target_zone_id: None,
            detach_from_level_bands: false,
            auto_transform: Transform2DDto::default(),
            layout_override: LayoutOverrideDto::default(),
        });
        design_repo::save_design_document(&mut conn, master, false).unwrap();

        // Neuzugang I11 im Subbaum Wilhelm einfügen
        conn.execute_batch(
            "
            INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data)
            VALUES ('I11', 'I11', 'Nachkomme', 'Weber', 'F', '1945', '{}');
            INSERT INTO families (id, xref_id, husband_id, wife_id, json_data) VALUES ('F4', 'F4', 'I6', NULL, '{}');
            INSERT INTO parent_child (family_id, child_id) VALUES ('F4', 'I11');
            ",
        )
        .unwrap();

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "master_sub_inc".to_string(),
                mode: SolveMode::Incremental,
                bg_natural_width: None,
                bg_natural_height: None,
                bg_user_scale: None,
                bg_origin: None,
                subtree_hints: Vec::new(),
                card_hints: Vec::new(),
                group_hints: Vec::new(),
                zone_reference_rect: None,
                new_person_ids: Some(vec!["I11".to_string()]),
            },
            |_| {},
        )
        .unwrap();

        // I11 muss im isolierten Subbaum sub_w nachplatziert worden sein
        let sub_inc = res
            .incremental_placements
            .iter()
            .find(|p| p.document_id == "sub_w" && p.person_id == "I11")
            .expect("I11 musste im Sub-Dokument sub_w platziert werden");
        assert!(sub_inc.needs_review);

        let sub_loaded = design_repo::load_design_document(&conn, "sub_w").unwrap();
        let pinned_i7 = sub_loaded.person_rules.iter().find(|r| r.person_id == "I7").unwrap();
        assert!(pinned_i7.layout_override.is_pinned);
        assert!((pinned_i7.layout_override.offset_x - (-40.0)).abs() < 1e-6);

        let review_i11 = sub_loaded.person_rules.iter().find(|r| r.person_id == "I11").unwrap();
        assert!(review_i11.needs_review);
        assert!(!review_i11.layout_override.is_pinned);
    }

    #[test]
    fn test_subtree_contour_solver_wraps_multiple_sibling_groups_into_subrows() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);
        // Zusätzliche Kinder für I4, sodass Generation 3 aus 3 separaten Geschwistergruppen besteht
        // (Kinder von I3: I6, I7; Kinder von I4: I20, I21; Kinder von I5: I8, I9)
        conn.execute_batch(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, birth_date, json_data) VALUES
                ('I20', 'I20', 'Franz', 'Weber', 'M', '1911', '{}'),
                ('I21', 'I21', 'Greta', 'Weber', 'F', '1915', '{}');
             INSERT INTO families (id, xref_id, husband_id, json_data) VALUES ('F_I4', 'F_I4', 'I4', '{}');
             INSERT INTO parent_child (family_id, child_id) VALUES ('F_I4', 'I20'), ('F_I4', 'I21');",
        )
        .unwrap();

        let mut sub = base_doc("sub_contour", "Subbaum Kontur", "I1", "subtree", "standard");
        sub.target_zones = vec![DesignTargetZoneDto {
            id: "z_narrow".to_string(),
            name: "Schmale Kontur".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                // Schmale hohe Form (Breite 0.28, Höhe 0.90) -> erzwingt Sub-Zeilen zwischen Gruppen
                points: vec![[0.36, 0.05], [0.64, 0.05], [0.64, 0.95], [0.36, 0.95]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.78,
        }];
        design_repo::save_design_document(&mut conn, sub, false).unwrap();

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "sub_contour".to_string(),
                mode: SolveMode::Full,
                bg_natural_width: Some(1200.0),
                bg_natural_height: Some(1400.0),
                bg_user_scale: Some(1.0),
                bg_origin: Some([0.0, 0.0]),
                subtree_hints: Vec::new(),
                card_hints: Vec::new(),
                group_hints: Vec::new(),
                zone_reference_rect: None,
                new_person_ids: None,
            },
            |_| {},
        )
        .unwrap();

        let doc = &res.bundle.root_document;
        // Keine automatischen custom_group_key Splits und keine automatischen max_columns_per_row!
        assert!(doc.person_rules.iter().all(|r| r.custom_group_key.is_none()));
        assert!(doc.group_rules.iter().all(|r| r.max_columns_per_row.is_none()));

        let gen3_ys: Vec<f64> = ["sub_contour::grp_I3", "sub_contour::grp_I4", "sub_contour::grp_I5"]
            .iter()
            .map(|k| {
                let r = doc.group_rules.iter().find(|gr| gr.group_key == *k).expect("Gruppe fehlt");
                assert!(!r.detach_from_level_band, "Bänder-Modell darf detach_from_level_band nicht setzen");
                r.auto_transform.as_ref().expect("auto_transform fehlt").y
            })
            .collect();
        let has_level_offset = doc.person_rules.iter().any(|pr| pr.level_offset > 0);
        assert!(
            has_level_offset,
            "Die 3 Geschwistergruppen in Gen 3 hätten per level_offset auf Bänder gestaffelt werden müssen"
        );
        let min_y = gen3_ys.iter().copied().fold(f64::INFINITY, f64::min);
        let max_y = gen3_ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(
            max_y - min_y >= 50.0,
            "Die 3 Geschwistergruppen in Gen 3 hätten auf gestaffelte Ebenen-Bänder verteilt werden müssen: {:?}",
            gen3_ys
        );
    }

    #[test]
    fn test_subtree_contour_solver_preserves_oversized_sibling_group_without_splitting() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);
        // 6 Geschwister unter I3 (I6, I7 + I30..I33) -> Gesamtbreite ~1090px
        conn.execute_batch(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES
                ('I30', 'I30', 'Kind3', 'Weber', 'M', '{}'),
                ('I31', 'I31', 'Kind4', 'Weber', 'F', '{}'),
                ('I32', 'I32', 'Kind5', 'Weber', 'M', '{}'),
                ('I33', 'I33', 'Kind6', 'Weber', 'F', '{}');
             INSERT INTO parent_child (family_id, child_id) VALUES
                ('F2', 'I30'), ('F2', 'I31'), ('F2', 'I32'), ('F2', 'I33');",
        )
        .unwrap();

        let mut sub = base_doc("sub_wide", "Breiter Verband", "I3", "subtree", "standard");
        sub.target_zones = vec![DesignTargetZoneDto {
            id: "z_slim".to_string(),
            name: "Sehr schmale Form".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.42, 0.05], [0.58, 0.05], [0.58, 0.95], [0.42, 0.95]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.75,
        }];
        design_repo::save_design_document(&mut conn, sub, false).unwrap();

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "sub_wide".to_string(),
                mode: SolveMode::Full,
                bg_natural_width: Some(1000.0),
                bg_natural_height: Some(1000.0),
                bg_user_scale: Some(1.0),
                bg_origin: Some([0.0, 0.0]),
                subtree_hints: Vec::new(),
                card_hints: Vec::new(),
                group_hints: Vec::new(),
                zone_reference_rect: None,
                new_person_ids: None,
            },
            |_| {},
        )
        .unwrap();

        let doc = &res.bundle.root_document;
        // Geschwistergruppe bleibt untrennbar (kein custom_group_key, kein max_columns_per_row)
        assert!(doc.person_rules.iter().all(|r| r.custom_group_key.is_none()));
        let sib_rule = doc
            .group_rules
            .iter()
            .find(|r| r.group_key == "sub_wide::grp_I3")
            .expect("Geschwistergruppe grp_I3 fehlt");
        assert!(sib_rule.max_columns_per_row.is_none());
        assert!(!sib_rule.detach_from_level_band);
        assert!(sib_rule.auto_transform.is_some());
    }

    #[test]
    fn test_subtree_contour_solver_treats_manually_split_siblings_as_independent_units() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);
        // 4 Kinder unter I3: I6 & I7 bleiben im Verband; I30 & I31 sind manuell als Einzelkacheln herausgelöst
        conn.execute_batch(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES
                ('I30', 'I30', 'DetachedA', 'Weber', 'M', '{}'),
                ('I31', 'I31', 'DetachedB', 'Weber', 'F', '{}');
             INSERT INTO parent_child (family_id, child_id) VALUES
                ('F2', 'I30'), ('F2', 'I31');",
        )
        .unwrap();

        let mut sub = base_doc("sub_split", "Manuell getrennt", "I3", "subtree", "standard");
        sub.person_rules.push(PersonDesignRuleDto {
            person_id: "I30".to_string(),
            is_hidden: false,
            custom_group_key: Some("sub_split::detached_I30".to_string()),
            level_offset: 0,
            implex_active_parent_id: None,
            split_children_by_marriage: false,
            layout_override: LayoutOverrideDto::default(),
            needs_review: false,
            review_reason: None,
            auto_placed_at: None,
        });
        sub.person_rules.push(PersonDesignRuleDto {
            person_id: "I31".to_string(),
            is_hidden: false,
            custom_group_key: Some("sub_split::detached_I31".to_string()),
            level_offset: 0,
            implex_active_parent_id: None,
            split_children_by_marriage: false,
            layout_override: LayoutOverrideDto::default(),
            needs_review: false,
            review_reason: None,
            auto_placed_at: None,
        });
        sub.target_zones = vec![DesignTargetZoneDto {
            id: "z_split".to_string(),
            name: "Schmale Form".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.36, 0.05], [0.64, 0.05], [0.64, 0.95], [0.36, 0.95]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.78,
        }];
        design_repo::save_design_document(&mut conn, sub, false).unwrap();

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "sub_split".to_string(),
                mode: SolveMode::Full,
                bg_natural_width: Some(1000.0),
                bg_natural_height: Some(1200.0),
                bg_user_scale: Some(1.0),
                bg_origin: Some([0.0, 0.0]),
                subtree_hints: Vec::new(),
                card_hints: Vec::new(),
                group_hints: Vec::new(),
                zone_reference_rect: None,
                new_person_ids: None,
            },
            |_| {},
        )
        .unwrap();

        let doc = &res.bundle.root_document;
        let base_grp = doc
            .group_rules
            .iter()
            .find(|r| r.group_key == "sub_split::grp_I3")
            .expect("Rest-Verband grp_I3 fehlt");
        let det_a = doc
            .group_rules
            .iter()
            .find(|r| r.group_key == "sub_split::detached_I30")
            .expect("Manuell herausgelöste Kachel I30 fehlt");
        let det_b = doc
            .group_rules
            .iter()
            .find(|r| r.group_key == "sub_split::detached_I31")
            .expect("Manuell herausgelöste Kachel I31 fehlt");

        let ys = [
            base_grp.auto_transform.as_ref().unwrap().y,
            det_a.auto_transform.as_ref().unwrap().y,
            det_b.auto_transform.as_ref().unwrap().y,
        ];
        let span_y = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - ys.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            span_y >= 50.0,
            "Manuell getrennte Kacheln sollten unabhängig auf Sub-Zeilen verteilt werden: {:?}",
            ys
        );
    }

    #[test]
    fn test_subtree_contour_solver_respects_pinned_manual_edits() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);

        let mut sub = base_doc("sub_pin", "Gepinnte Gruppe", "I1", "subtree", "standard");
        sub.group_rules.push(GroupDesignRuleDto {
            group_key: "sub_pin::grp_I3".to_string(),
            anchor_parent_id: Some("I3".to_string()),
            max_columns_per_row: Some(1),
            relative_delta_x: 0.0,
            dock_target_group_key: None,
            custom_member_ids: None,
            level_override: None,
            detach_from_level_band: true,
            target_zone_id: Some("z_pin".to_string()),
            auto_transform: Some(Transform2DDto {
                x: 444.0,
                y: 222.0,
                rotation_deg: 0.0,
                scale: 1.0,
            }),
            layout_override: LayoutOverrideDto {
                offset_x: 25.0,
                offset_y: -15.0,
                rotation_deg: 0.0,
                scale: 1.0,
                is_pinned: true,
            },
        });
        sub.target_zones = vec![DesignTargetZoneDto {
            id: "z_pin".to_string(),
            name: "Zone".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.2, 0.1], [0.8, 0.1], [0.8, 0.9], [0.2, 0.9]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.72,
        }];
        design_repo::save_design_document(&mut conn, sub, false).unwrap();

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "sub_pin".to_string(),
                mode: SolveMode::Full,
                bg_natural_width: Some(1000.0),
                bg_natural_height: Some(1000.0),
                bg_user_scale: Some(1.0),
                bg_origin: Some([0.0, 0.0]),
                subtree_hints: Vec::new(),
                card_hints: Vec::new(),
                group_hints: Vec::new(),
                zone_reference_rect: None,
                new_person_ids: None,
            },
            |_| {},
        )
        .unwrap();

        let pinned = res
            .bundle
            .root_document
            .group_rules
            .iter()
            .find(|r| r.group_key == "sub_pin::grp_I3")
            .unwrap();
        assert!(pinned.layout_override.is_pinned);
        assert_eq!(pinned.max_columns_per_row, Some(1));
        assert!((pinned.auto_transform.as_ref().unwrap().x - 444.0).abs() < 1e-6);
        assert!((pinned.auto_transform.as_ref().unwrap().y - 222.0).abs() < 1e-6);
        assert!((pinned.layout_override.offset_x - 25.0).abs() < 1e-6);
        assert!((pinned.layout_override.offset_y - (-15.0)).abs() < 1e-6);
    }

    #[test]
    fn test_nested_shell_subrows_place_inner_branches_closer_to_parents() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);
        seed_synthetic_individuals(&conn, &["A", "B", "C", "D", "A1", "B1", "C1", "D1"]);

        let mut sub = base_doc("sub_shells", "Klammer-Schalen", "I1", "subtree", "standard");
        sub.growth_direction = "bottom_up".to_string();
        sub.target_zones = vec![DesignTargetZoneDto {
            id: "z_shell".to_string(),
            name: "Schmale Form".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.05, 0.05], [0.95, 0.05], [0.95, 0.95], [0.05, 0.95]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.80,
        }];
        design_repo::save_design_document(&mut conn, sub, false).unwrap();

        let hints = vec![
            ContourGroupHint {
                group_key: "sub_shells::grp_root".to_string(),
                anchor_parent_id: None,
                level: 1,
                topo_order: 0,
                member_ids: vec!["I1".to_string()],
                block_w: 170.0,
                block_h: 68.0,
                is_pinned: false,
                current_x: 200.0,
                current_y: 700.0,
                has_capsule: false,
                ..Default::default()
            },
            ContourGroupHint {
                group_key: "sub_shells::grp_I1".to_string(),
                anchor_parent_id: Some("I1".to_string()),
                level: 2,
                topo_order: 1,
                member_ids: vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()],
                block_w: 500.0,
                block_h: 68.0,
                is_pinned: false,
                current_x: 30.0,
                current_y: 520.0,
                has_capsule: false,
                ..Default::default()
            },
            ContourGroupHint {
                group_key: "sub_shells::grp_A".to_string(),
                anchor_parent_id: Some("A".to_string()),
                level: 3,
                topo_order: 2,
                member_ids: vec!["A1".to_string()],
                block_w: 220.0,
                block_h: 68.0,
                is_pinned: false,
                current_x: 0.0,
                current_y: 200.0,
                has_capsule: false,
                ..Default::default()
            },
            ContourGroupHint {
                group_key: "sub_shells::grp_B".to_string(),
                anchor_parent_id: Some("B".to_string()),
                level: 3,
                topo_order: 3,
                member_ids: vec!["B1".to_string()],
                block_w: 220.0,
                block_h: 68.0,
                is_pinned: false,
                current_x: 220.0,
                current_y: 200.0,
                has_capsule: false,
                ..Default::default()
            },
            ContourGroupHint {
                group_key: "sub_shells::grp_C".to_string(),
                anchor_parent_id: Some("C".to_string()),
                level: 3,
                topo_order: 4,
                member_ids: vec!["C1".to_string()],
                block_w: 220.0,
                block_h: 68.0,
                is_pinned: false,
                current_x: 440.0,
                current_y: 200.0,
                has_capsule: false,
                ..Default::default()
            },
            ContourGroupHint {
                group_key: "sub_shells::grp_D".to_string(),
                anchor_parent_id: Some("D".to_string()),
                level: 3,
                topo_order: 5,
                member_ids: vec!["D1".to_string()],
                block_w: 220.0,
                block_h: 68.0,
                is_pinned: false,
                current_x: 660.0,
                current_y: 200.0,
                has_capsule: false,
                ..Default::default()
            },
        ];

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "sub_shells".to_string(),
                mode: SolveMode::Full,
                group_hints: hints,
                zone_reference_rect: Some([0.0, 0.0, 620.0, 900.0]),
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();

        let doc = &res.bundle.root_document;
        let y_of = |k: &str| {
            doc.group_rules
                .iter()
                .find(|r| r.group_key == k)
                .unwrap()
                .auto_transform
                .as_ref()
                .unwrap()
                .y
        };
        let x_of = |k: &str| {
            doc.group_rules
                .iter()
                .find(|r| r.group_key == k)
                .unwrap()
                .auto_transform
                .as_ref()
                .unwrap()
                .x
        };

        let y_a = y_of("sub_shells::grp_A");
        let y_b = y_of("sub_shells::grp_B");
        let y_c = y_of("sub_shells::grp_C");
        let y_d = y_of("sub_shells::grp_D");
        let y_gen2 = y_of("sub_shells::grp_I1");

        assert!((y_b - y_c).abs() < 1.0, "B ({}) und C ({}) müssen gemeinsam als innere Krone gehoben werden", y_b, y_c);
        assert!((y_a - y_d).abs() < 1.0, "A ({}) und D ({}) müssen gemeinsam auf der unteren Ebene bleiben", y_a, y_d);
        assert!(
            y_a > y_b + 40.0 && y_gen2 > y_a + 40.0,
            "Bei bottom_up muss die innere Krone B/C ({}) über äußeren Zweigen A/D ({}) und diese über Eltern ({}) liegen",
            y_b,
            y_a,
            y_gen2
        );
        let b1_offset = doc.person_rules.iter().find(|r| r.person_id == "B1").map(|r| r.level_offset).unwrap_or(0);
        let c1_offset = doc.person_rules.iter().find(|r| r.person_id == "C1").map(|r| r.level_offset).unwrap_or(0);
        assert!(b1_offset >= 1 && c1_offset >= 1, "B1 ({}) und C1 ({}) müssen level_offset >= 1 tragen", b1_offset, c1_offset);
        assert!(x_of("sub_shells::grp_A") < x_of("sub_shells::grp_D"));
        assert!(x_of("sub_shells::grp_B") < x_of("sub_shells::grp_C"));
    }

    #[test]
    fn test_contour_solver_keeps_drawn_zone_fixed_when_content_fits() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);

        let mut sub = base_doc("sub_fixed", "Feste Zone", "I1", "subtree", "standard");
        sub.target_zones = vec![DesignTargetZoneDto {
            id: "z_fixed".to_string(),
            name: "Große gezeichnete Form".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.05, 0.05], [0.95, 0.05], [0.95, 0.95], [0.05, 0.95]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.72,
        }];
        design_repo::save_design_document(&mut conn, sub, false).unwrap();

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "sub_fixed".to_string(),
                mode: SolveMode::Full,
                zone_reference_rect: Some([100.0, 50.0, 1400.0, 1000.0]),
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();

        assert!(
            (res.computed_world_scale - 1.0).abs() < 1e-3,
            "Feste gezeichnete Form hätte nicht umskaliert werden dürfen: {}",
            res.computed_world_scale
        );
    }

    #[test]
    fn test_contour_solver_uses_frontend_group_hints_as_single_source_of_truth() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);

        let mut sub = base_doc("sub_sot", "Single Source of Truth", "I1", "subtree", "standard");
        sub.target_zones = vec![DesignTargetZoneDto {
            id: "z_sot".to_string(),
            name: "Zone".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.75,
        }];
        design_repo::save_design_document(&mut conn, sub, false).unwrap();

        let custom_hints = vec![
            ContourGroupHint {
                group_key: "sub_sot::custom_g1".to_string(),
                anchor_parent_id: None,
                level: 1,
                topo_order: 0,
                member_ids: vec!["I1".to_string()],
                block_w: 240.0,
                block_h: 110.0,
                is_pinned: false,
                current_x: 0.0,
                current_y: 0.0,
                has_capsule: false,
                ..Default::default()
            },
            ContourGroupHint {
                group_key: "sub_sot::custom_g2".to_string(),
                anchor_parent_id: Some("I1".to_string()),
                level: 2,
                topo_order: 1,
                member_ids: vec!["I3".to_string()],
                block_w: 310.0,
                block_h: 95.0,
                is_pinned: false,
                current_x: 0.0,
                current_y: 0.0,
                has_capsule: false,
                ..Default::default()
            },
        ];

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "sub_sot".to_string(),
                mode: SolveMode::Full,
                group_hints: custom_hints,
                zone_reference_rect: Some([0.0, 0.0, 1000.0, 800.0]),
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();

        let doc = &res.bundle.root_document;
        assert!(doc.group_rules.iter().any(|r| r.group_key == "sub_sot::custom_g1" && r.auto_transform.is_some()));
        assert!(doc.group_rules.iter().any(|r| r.group_key == "sub_sot::custom_g2" && r.auto_transform.is_some()));
    }

    fn verify_solved_hints_no_overlaps_and_route(
        doc: &DesignDocumentDto,
        hints: &[ContourGroupHint],
    ) -> crate::design_router::GlobalRoutingResult {
        use crate::design_router::{
            route_global_edges, GlobalEdgeInputDto, GlobalRoutingRequest, PortAnchorObbDto,
            RoutingObstacleDto,
        };
        use std::collections::HashMap;

        let mut card_boxes: HashMap<String, (f64, f64, f64, f64)> = HashMap::new(); // (cx, cy, half_w, half_h)
        let mut obstacles: Vec<RoutingObstacleDto> = Vec::new();

        for h in hints {
            let tr = doc
                .group_rules
                .iter()
                .find(|gr| gr.group_key == h.group_key)
                .and_then(|gr| gr.auto_transform.as_ref())
                .unwrap_or_else(|| panic!("auto_transform fehlt für {}", h.group_key));
            let n = h.member_ids.len().max(1);
            let slot_step = h.block_w / n as f64;
            let card_w = ((slot_step - 10.0).max(80.0)).min(h.block_w);
            let card_h = h.block_h.max(48.0);
            for (idx, mid) in h.member_ids.iter().enumerate() {
                let lcx = h
                    .member_local_centers_x
                    .get(idx)
                    .copied()
                    .unwrap_or((idx as f64 + 0.5) * slot_step);
                let cx = tr.x + lcx;
                let cy = tr.y + card_h * 0.5;
                card_boxes.insert(mid.clone(), (cx, cy, card_w * 0.5, card_h * 0.5));
                obstacles.push(RoutingObstacleDto {
                    id: mid.clone(),
                    kind: "card".to_string(),
                    center: [cx, cy],
                    half_extents: [card_w * 0.5, card_h * 0.5],
                    rotation_deg: 0.0,
                    padding: 12.0,
                });
            }
        }

        // Keine Kachel-Überlappungen prüfen
        let ids: Vec<String> = card_boxes.keys().cloned().collect();
        for i in 0..ids.len() {
            let (cx1, cy1, hw1, hh1) = card_boxes[&ids[i]];
            for j in (i + 1)..ids.len() {
                let (cx2, cy2, hw2, hh2) = card_boxes[&ids[j]];
                let overlap_x = (cx1 - cx2).abs() < hw1 + hw2 - 0.5;
                let overlap_y = (cy1 - cy2).abs() < hh1 + hh2 - 0.5;
                assert!(
                    !(overlap_x && overlap_y),
                    "Kachel-Überlappung zwischen {} ({:.1},{:.1}) und {} ({:.1},{:.1})",
                    ids[i],
                    cx1,
                    cy1,
                    ids[j],
                    cx2,
                    cy2
                );
            }
        }

        let mut edges: Vec<GlobalEdgeInputDto> = Vec::new();
        for h in hints {
            let Some(pid) = h.anchor_parent_id.as_ref() else {
                continue;
            };
            let Some(&(pcx, pcy, phw, phh)) = card_boxes.get(pid) else {
                continue;
            };
            let mut target_ids = Vec::new();
            let mut target_anchors = Vec::new();
            let mut ignore_ids = vec![pid.clone()];
            for mid in &h.member_ids {
                if let Some(&(ccx, ccy, chw, chh)) = card_boxes.get(mid) {
                    target_ids.push(mid.clone());
                    target_anchors.push(PortAnchorObbDto {
                        center: [ccx, ccy],
                        half_extents: [chw, chh],
                        rotation_deg: 0.0,
                    });
                    ignore_ids.push(mid.clone());
                }
            }
            edges.push(GlobalEdgeInputDto {
                edge_key: format!("e::{}", h.group_key),
                parent_id: pid.clone(),
                parent_anchor: PortAnchorObbDto {
                    center: [pcx, pcy],
                    half_extents: [phw, phh],
                    rotation_deg: 0.0,
                },
                target_ids,
                target_anchors,
                growth_direction: doc.growth_direction.clone(),
                routing_style: "orthogonal_bus".to_string(),
                custom_waypoints: Vec::new(),
                is_pinned: false,
                ignore_obstacle_ids: ignore_ids,
                lane_offset_delta: 0.0,
                manual_lane_y: None,
                bus_offset_delta: 0.0,
                manual_bus_y: None,
            });
        }

        let req = GlobalRoutingRequest {
            document_id: doc.id.clone(),
            obstacles,
            edges,
            obstacle_padding_px: doc.placement_settings.edge_obstacle_padding_px,
            crossing_penalty: 1600.0,
            turn_penalty: 120.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: doc.placement_settings.edge_line_spacing_px,
        };
        route_global_edges(&req)
    }

    fn seed_synthetic_individuals(conn: &Connection, ids: &[&str]) {
        for &id in ids {
            conn.execute(
                "INSERT OR IGNORE INTO individuals (id, xref_id, given_name, surname, sex, json_data)
                 VALUES (?1, ?1, ?1, 'Weber', 'M', '{}')",
                [id],
            )
            .unwrap();
        }
    }

    fn make_hint(
        doc_id: &str,
        key: &str,
        parent: Option<&str>,
        level: usize,
        topo_order: usize,
        members: &[&str],
        block_w: f64,
    ) -> ContourGroupHint {
        ContourGroupHint {
            group_key: format!("{}::{}", doc_id, key),
            anchor_parent_id: parent.map(|s| s.to_string()),
            level,
            base_generation: level,
            topo_order,
            member_ids: members.iter().map(|s| s.to_string()).collect(),
            member_local_centers_x: Vec::new(),
            block_w,
            block_h: 68.0,
            is_pinned: false,
            current_x: 0.0,
            current_y: 0.0,
            has_capsule: false,
        }
    }

    #[test]
    fn test_stage1_bottom_up_contour_compaction_slides_short_branches_under_neighbor_crowns() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);
        seed_synthetic_individuals(
            &conn,
            &["A", "B", "C", "A1", "A2a", "A2b", "A3a", "A3b", "B1", "C1", "C2a", "C2b", "C3a", "C3b"],
        );

        let mut doc = base_doc("stage1_comp", "Stage 1 Kontur", "I1", "subtree", "standard");
        doc.growth_direction = "bottom_up".to_string();
        doc.target_zones = vec![DesignTargetZoneDto {
            id: "z_s1".to_string(),
            name: "Ausreichend breit".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.05, 0.05], [0.95, 0.05], [0.95, 0.95], [0.05, 0.95]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.85,
        }];
        design_repo::save_design_document(&mut conn, doc, false).unwrap();

        // 5 Generationen: kurzer Zweig B1 auf L3 zwischen zwei breiten Kronen A2/A3 und C2/C3 auf L4..L5
        let hints = vec![
            make_hint("stage1_comp", "g_root", None, 1, 0, &["I1"], 160.0),
            make_hint("stage1_comp", "g_l2", Some("I1"), 2, 1, &["A", "B", "C"], 520.0),
            make_hint("stage1_comp", "g_A1", Some("A"), 3, 2, &["A1"], 160.0),
            make_hint("stage1_comp", "g_A2", Some("A1"), 4, 3, &["A2a", "A2b"], 360.0),
            make_hint("stage1_comp", "g_A3", Some("A2b"), 5, 4, &["A3a", "A3b"], 360.0),
            make_hint("stage1_comp", "g_B1", Some("B"), 3, 5, &["B1"], 160.0),
            make_hint("stage1_comp", "g_C1", Some("C"), 3, 6, &["C1"], 160.0),
            make_hint("stage1_comp", "g_C2", Some("C1"), 4, 7, &["C2a", "C2b"], 360.0),
            make_hint("stage1_comp", "g_C3", Some("C2a"), 5, 8, &["C3a", "C3b"], 360.0),
        ];

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "stage1_comp".to_string(),
                mode: SolveMode::Full,
                group_hints: hints.clone(),
                zone_reference_rect: Some([0.0, 0.0, 1250.0, 1000.0]),
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();

        let solved = &res.bundle.root_document;
        // Stage 1 benötigt in der breiten Zone keinen Ebenen-Versatz (level_offset == 0)
        assert!(
            solved.person_rules.iter().all(|pr| pr.level_offset == 0),
            "Stage 1 Kontur-Kompaktierung sollte ohne level_offset auskommen: {:?}",
            solved
                .person_rules
                .iter()
                .filter(|pr| pr.level_offset != 0)
                .map(|pr| (&pr.person_id, pr.level_offset))
                .collect::<Vec<_>>()
        );

        let a2_right = solved
            .group_rules
            .iter()
            .find(|gr| gr.group_key == "stage1_comp::g_A2")
            .and_then(|gr| gr.auto_transform.as_ref())
            .unwrap()
            .x
            + 360.0;
        let c2_left = solved
            .group_rules
            .iter()
            .find(|gr| gr.group_key == "stage1_comp::g_C2")
            .and_then(|gr| gr.auto_transform.as_ref())
            .unwrap()
            .x;
        // A2/C2 Krone kann sich dank freier L4/L5-Kontur über B1 hinweg enger zusammenschieben als 360+160+360
        assert!(
            c2_left - (a2_right - 360.0) < 360.0 + 160.0 + 360.0 + 56.0,
            "Krone muss durch Kontur-Kompaktierung über kurzem Zweig verdichtet sein"
        );

        let route = verify_solved_hints_no_overlaps_and_route(solved, &hints);
        assert_eq!(route.total_bridges, 0, "Stage 1 darf keine Linienbrücke erzeugen");
    }

    #[test]
    fn test_stage2_telescoping_lifts_central_subtree_with_dummy_slot_and_zero_bridges_across_5_generations() {
        for direction in ["bottom_up", "top_down"] {
            let mut conn = crate::db::init_in_memory_database().unwrap();
            seed_test_family_tree(&mut conn);
            seed_synthetic_individuals(
                &conn,
                &["A", "B", "C", "D", "A1", "A2", "B1", "B2", "B3", "C1", "C2", "C3", "D1", "D2"],
            );

            let mut doc = base_doc("stage2_tele", "Stage 2 Teleskop", "I1", "subtree", "standard");
            doc.growth_direction = direction.to_string();
            doc.target_zones = vec![DesignTargetZoneDto {
                id: "z_tele".to_string(),
                name: "Schmale hohe Zone".to_string(),
                sort_order: 0,
                shape: TargetZoneShapeDto::Polygon {
                    points: vec![[0.05, 0.05], [0.95, 0.05], [0.95, 0.95], [0.05, 0.95]],
                },
                guide_axis: None,
                allow_auto_rotation: false,
                target_fill_ratio: 0.85,
            }];
            design_repo::save_design_document(&mut conn, doc, false).unwrap();

            // 5 Generationen: 4 volle Zweige A..D auf L3 (> 900px Gesamtbreite) in einer 640px Zielzone
            let hints = vec![
                make_hint("stage2_tele", "g_root", None, 1, 0, &["I1"], 160.0),
                make_hint("stage2_tele", "g_l2", Some("I1"), 2, 1, &["A", "B", "C", "D"], 540.0),
                make_hint("stage2_tele", "g_A1", Some("A"), 3, 2, &["A1"], 210.0),
                make_hint("stage2_tele", "g_A2", Some("A1"), 4, 3, &["A2"], 210.0),
                make_hint("stage2_tele", "g_B1", Some("B"), 3, 4, &["B1"], 210.0),
                make_hint("stage2_tele", "g_B2", Some("B1"), 4, 5, &["B2"], 210.0),
                make_hint("stage2_tele", "g_B3", Some("B2"), 5, 6, &["B3"], 210.0),
                make_hint("stage2_tele", "g_C1", Some("C"), 3, 7, &["C1"], 210.0),
                make_hint("stage2_tele", "g_C2", Some("C1"), 4, 8, &["C2"], 210.0),
                make_hint("stage2_tele", "g_C3", Some("C2"), 5, 9, &["C3"], 210.0),
                make_hint("stage2_tele", "g_D1", Some("D"), 3, 10, &["D1"], 210.0),
                make_hint("stage2_tele", "g_D2", Some("D1"), 4, 11, &["D2"], 210.0),
            ];

            let res = solve_design_layout_in_db(
                &mut conn,
                DesignSolveRequest {
                    document_id: "stage2_tele".to_string(),
                    mode: SolveMode::Full,
                    group_hints: hints.clone(),
                    zone_reference_rect: Some([0.0, 0.0, 640.0, 1200.0]),
                    ..Default::default()
                },
                |_| {},
            )
            .unwrap();

            let solved = &res.bundle.root_document;
            let off_b1 = solved
                .person_rules
                .iter()
                .find(|r| r.person_id == "B1")
                .map(|r| r.level_offset)
                .unwrap_or(0);
            let off_c1 = solved
                .person_rules
                .iter()
                .find(|r| r.person_id == "C1")
                .map(|r| r.level_offset)
                .unwrap_or(0);
            assert!(
                off_b1 >= 1 || off_c1 >= 1,
                "Stage 2 ({}) musste zentrale Teilbäume anheben (B1={}, C1={})",
                direction,
                off_b1,
                off_c1
            );

            // Dummy-Riser-Gasse zwischen A1 und D1 muss mindestens 36 px offen bleiben
            let x_a1 = solved
                .group_rules
                .iter()
                .find(|gr| gr.group_key == "stage2_tele::g_A1")
                .and_then(|gr| gr.auto_transform.as_ref())
                .unwrap()
                .x;
            let x_d1 = solved
                .group_rules
                .iter()
                .find(|gr| gr.group_key == "stage2_tele::g_D1")
                .and_then(|gr| gr.auto_transform.as_ref())
                .unwrap()
                .x;
            assert!(
                x_d1 - (x_a1 + 210.0) >= 36.0,
                "Dummy-Riser-Gasse zwischen A1 und D1 zu eng in {}: {:.1} px",
                direction,
                x_d1 - (x_a1 + 210.0)
            );

            let route = verify_solved_hints_no_overlaps_and_route(solved, &hints);
            assert_eq!(
                route.total_bridges, 0,
                "Stage 2 Teleskop ({}) muss 0 Linienbrücken erzeugen (gefunden: {})",
                direction, route.total_bridges
            );
            assert_eq!(
                route.total_crossings, 0,
                "Stage 2 Teleskop ({}) muss 0 Kreuzungen erzeugen",
                direction
            );
        }
    }

    #[test]
    fn test_stage2_dissolves_unpinned_docked_groups_and_preserves_pinned_docked_groups() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);
        seed_synthetic_individuals(&conn, &["A", "B", "C", "D", "A1", "B1", "C1", "D1"]);

        let mut doc = base_doc("sub_dock", "Dock Invariante", "I1", "subtree", "standard");
        doc.target_zones = vec![DesignTargetZoneDto {
            id: "z_dock".to_string(),
            name: "Schmale Zone".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.05, 0.05], [0.95, 0.05], [0.95, 0.95], [0.05, 0.95]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.80,
        }];
        doc.group_rules = vec![
            GroupDesignRuleDto {
                group_key: "sub_dock::g_B1".to_string(),
                anchor_parent_id: Some("B".to_string()),
                max_columns_per_row: None,
                relative_delta_x: 0.0,
                dock_target_group_key: Some("sub_dock::g_A1".to_string()),
                custom_member_ids: None,
                level_override: Some(3),
                detach_from_level_band: true,
                target_zone_id: None,
                auto_transform: Some(Transform2DDto {
                    x: 10.0,
                    y: 20.0,
                    rotation_deg: 0.0,
                    scale: 1.0,
                }),
                layout_override: LayoutOverrideDto::default(),
            },
            GroupDesignRuleDto {
                group_key: "sub_dock::g_D1".to_string(),
                anchor_parent_id: Some("D".to_string()),
                max_columns_per_row: None,
                relative_delta_x: 0.0,
                dock_target_group_key: Some("sub_dock::g_A1".to_string()),
                custom_member_ids: None,
                level_override: None,
                detach_from_level_band: false,
                target_zone_id: None,
                auto_transform: Some(Transform2DDto {
                    x: 742.0,
                    y: 311.0,
                    rotation_deg: 0.0,
                    scale: 1.0,
                }),
                layout_override: LayoutOverrideDto {
                    is_pinned: true,
                    ..Default::default()
                },
            },
        ];
        design_repo::save_design_document(&mut conn, doc, false).unwrap();

        let mut h_d1 = make_hint("sub_dock", "g_D1", Some("D"), 3, 4, &["D1"], 200.0);
        h_d1.is_pinned = true;
        h_d1.current_x = 742.0;
        h_d1.current_y = 311.0;

        let hints = vec![
            make_hint("sub_dock", "g_root", None, 1, 0, &["I1"], 160.0),
            make_hint("sub_dock", "g_l2", Some("I1"), 2, 1, &["A", "B", "C", "D"], 520.0),
            make_hint("sub_dock", "g_A1", Some("A"), 3, 2, &["A1"], 220.0),
            make_hint("sub_dock", "g_B1", Some("B"), 3, 3, &["B1"], 220.0),
            make_hint("sub_dock", "g_C1", Some("C"), 3, 5, &["C1"], 220.0),
            h_d1,
        ];

        solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "sub_dock".to_string(),
                mode: SolveMode::Full,
                group_hints: hints,
                zone_reference_rect: Some([0.0, 0.0, 560.0, 900.0]),
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();

        // Über echten SQLite-Reload prüfen, ob persist_solved_bundle sauber speichert!
        let reloaded = design_repo::load_design_tree_bundle(&conn, "sub_dock").unwrap();
        let b1_rule = reloaded
            .root_document
            .group_rules
            .iter()
            .find(|r| r.group_key == "sub_dock::g_B1")
            .unwrap();
        assert!(
            b1_rule.dock_target_group_key.is_none(),
            "Unfixiertes Andocken muss beim Auto-Placement gelöst und persistiert werden"
        );
        assert!(!b1_rule.detach_from_level_band);
        assert!(b1_rule.level_override.is_none());

        let d1_rule = reloaded
            .root_document
            .group_rules
            .iter()
            .find(|r| r.group_key == "sub_dock::g_D1")
            .unwrap();
        assert!(d1_rule.layout_override.is_pinned);
        assert_eq!(d1_rule.dock_target_group_key.as_deref(), Some("sub_dock::g_A1"));
        let d1_tr = d1_rule.auto_transform.as_ref().unwrap();
        assert!((d1_tr.x - 742.0).abs() < 1e-6 && (d1_tr.y - 311.0).abs() < 1e-6);

        let b1_offset = reloaded
            .root_document
            .person_rules
            .iter()
            .find(|r| r.person_id == "B1")
            .map(|r| r.level_offset)
            .unwrap_or(0);
        assert!(b1_offset >= 1, "Unfixierte Gruppe B1 muss via level_offset gehoben werden");
    }

    #[test]
    fn test_stage3_leaf_terrace_fallback_when_zone_height_is_tight() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);
        seed_synthetic_individuals(&conn, &["A", "B", "C", "D", "A1", "B1", "C1", "D1"]);

        let mut doc = base_doc("stage3_leaf", "Stage 3 Blattterrasse", "I1", "subtree", "standard");
        doc.growth_direction = "bottom_up".to_string();
        doc.target_zones = vec![DesignTargetZoneDto {
            id: "z_flat".to_string(),
            name: "Flache breite Zone".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.05, 0.05], [0.95, 0.05], [0.95, 0.95], [0.05, 0.95]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.85,
        }];
        design_repo::save_design_document(&mut conn, doc, false).unwrap();

        // Reine Blatt-Geschwistergruppen A1..D1 (> 860px) in schmaler, flacher Zone (Höhe 430px -> Budget knapp)
        let hints = vec![
            make_hint("stage3_leaf", "g_root", None, 1, 0, &["I1"], 160.0),
            make_hint("stage3_leaf", "g_l2", Some("I1"), 2, 1, &["A", "B", "C", "D"], 520.0),
            make_hint("stage3_leaf", "g_A1", Some("A"), 3, 2, &["A1"], 210.0),
            make_hint("stage3_leaf", "g_B1", Some("B"), 3, 3, &["B1"], 210.0),
            make_hint("stage3_leaf", "g_C1", Some("C"), 3, 4, &["C1"], 210.0),
            make_hint("stage3_leaf", "g_D1", Some("D"), 3, 5, &["D1"], 210.0),
        ];

        let res = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "stage3_leaf".to_string(),
                mode: SolveMode::Full,
                group_hints: hints.clone(),
                zone_reference_rect: Some([0.0, 0.0, 560.0, 430.0]),
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();

        let solved = &res.bundle.root_document;
        let off_a1 = solved.person_rules.iter().find(|r| r.person_id == "A1").map(|r| r.level_offset).unwrap_or(0);
        let off_b1 = solved.person_rules.iter().find(|r| r.person_id == "B1").map(|r| r.level_offset).unwrap_or(0);
        let off_c1 = solved.person_rules.iter().find(|r| r.person_id == "C1").map(|r| r.level_offset).unwrap_or(0);
        let off_d1 = solved.person_rules.iter().find(|r| r.person_id == "D1").map(|r| r.level_offset).unwrap_or(0);

        assert_eq!(off_a1, 0);
        assert_eq!(off_d1, 0);
        assert!(
            off_b1 >= 1 || off_c1 >= 1,
            "Stage 3 musste innere Blatt-Gruppen B1/C1 auf +1 Ebene terrassieren (B1={}, C1={})",
            off_b1,
            off_c1
        );

        let route = verify_solved_hints_no_overlaps_and_route(solved, &hints);
        assert_eq!(route.total_bridges, 0, "Stage 3 Blattterrasse muss 0 Brücken liefern");
    }

    #[test]
    fn test_autoplacement_idempotency_on_repeated_runs() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);
        seed_synthetic_individuals(&conn, &["A", "B", "C", "D", "A1", "B1", "B2", "C1", "C2", "D1"]);

        let mut doc = base_doc("idem_doc", "Idempotenz", "I1", "subtree", "standard");
        doc.growth_direction = "bottom_up".to_string();
        doc.target_zones = vec![DesignTargetZoneDto {
            id: "z_idem".to_string(),
            name: "Zielform".to_string(),
            sort_order: 0,
            shape: TargetZoneShapeDto::Polygon {
                points: vec![[0.05, 0.05], [0.95, 0.05], [0.95, 0.95], [0.05, 0.95]],
            },
            guide_axis: None,
            allow_auto_rotation: false,
            target_fill_ratio: 0.80,
        }];
        design_repo::save_design_document(&mut conn, doc, false).unwrap();

        let hints = vec![
            make_hint("idem_doc", "g_root", None, 1, 0, &["I1"], 160.0),
            make_hint("idem_doc", "g_l2", Some("I1"), 2, 1, &["A", "B", "C", "D"], 520.0),
            make_hint("idem_doc", "g_A1", Some("A"), 3, 2, &["A1"], 210.0),
            make_hint("idem_doc", "g_B1", Some("B"), 3, 3, &["B1"], 210.0),
            make_hint("idem_doc", "g_B2", Some("B1"), 4, 4, &["B2"], 210.0),
            make_hint("idem_doc", "g_C1", Some("C"), 3, 5, &["C1"], 210.0),
            make_hint("idem_doc", "g_C2", Some("C1"), 4, 6, &["C2"], 210.0),
            make_hint("idem_doc", "g_D1", Some("D"), 3, 7, &["D1"], 210.0),
        ];

        let run1 = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "idem_doc".to_string(),
                mode: SolveMode::Full,
                group_hints: hints.clone(),
                zone_reference_rect: Some([0.0, 0.0, 620.0, 950.0]),
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();

        let hints2: Vec<ContourGroupHint> = hints
            .iter()
            .map(|h| {
                let mut h2 = h.clone();
                if let Some(tr) = run1
                    .bundle
                    .root_document
                    .group_rules
                    .iter()
                    .find(|gr| gr.group_key == h.group_key)
                    .and_then(|gr| gr.auto_transform.as_ref())
                {
                    h2.current_x = tr.x;
                    h2.current_y = tr.y;
                }
                h2
            })
            .collect();

        let run2 = solve_design_layout_in_db(
            &mut conn,
            DesignSolveRequest {
                document_id: "idem_doc".to_string(),
                mode: SolveMode::Full,
                group_hints: hints2,
                zone_reference_rect: Some([0.0, 0.0, 620.0, 950.0]),
                ..Default::default()
            },
            |_| {},
        )
        .unwrap();

        let doc1 = &run1.bundle.root_document;
        let doc2 = &run2.bundle.root_document;
        for pid in ["A1", "B1", "B2", "C1", "C2", "D1"] {
            let o1 = doc1.person_rules.iter().find(|r| r.person_id == pid).map(|r| r.level_offset).unwrap_or(0);
            let o2 = doc2.person_rules.iter().find(|r| r.person_id == pid).map(|r| r.level_offset).unwrap_or(0);
            assert_eq!(o1, o2, "level_offset muss bei Wiederholung für {} identisch sein", pid);
        }
        for h in &hints {
            let t1 = doc1.group_rules.iter().find(|r| r.group_key == h.group_key).unwrap().auto_transform.as_ref().unwrap();
            let t2 = doc2.group_rules.iter().find(|r| r.group_key == h.group_key).unwrap().auto_transform.as_ref().unwrap();
            assert!(
                (t1.x - t2.x).abs() < 1e-6 && (t1.y - t2.y).abs() < 1e-6,
                "Transform von {} muss idempotent sein: ({},{}) vs ({},{})",
                h.group_key,
                t1.x,
                t1.y,
                t2.x,
                t2.y
            );
        }
    }
}
