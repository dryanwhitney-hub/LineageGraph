use petgraph::graph::{DiGraph, NodeIndex};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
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

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContourGroupHint {
    pub group_key: String,
    #[serde(default)]
    pub anchor_parent_id: Option<String>,
    pub level: usize,
    #[serde(default)]
    pub topo_order: usize,
    #[serde(default)]
    pub member_ids: Vec<String>,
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

/// Teilt eine nach Eltern-X sortierte Liste von Geschwistergruppen per **Klammer-/Schalen-Prinzip**
/// in Sub-Zeilen auf: Schale 0 enthält den innersten zusammenhängenden Kern (elternnah),
/// Schale 1, 2, ... enthalten die linken/rechten äußeren Zweige, die außen an den inneren
/// Sub-Zeilen vorbeigeführt werden (minimale Linienkreuzungen & Brücken).
fn partition_level_into_nested_shells(
    ordered_indices: &[usize],
    grps: &[ContourGroupItem],
    avail_w: f64,
    group_gap_x: f64,
) -> Vec<(Vec<usize>, bool)> {
    if ordered_indices.is_empty() {
        return Vec::new();
    }
    let total_w: f64 = ordered_indices.iter().map(|&i| grps[i].block_w).sum::<f64>()
        + (ordered_indices.len().saturating_sub(1) as f64) * group_gap_x;
    if total_w <= avail_w + 1.0 {
        return vec![(ordered_indices.to_vec(), false)];
    }

    let mut rem: Vec<usize> = ordered_indices.to_vec();
    let mut shells: Vec<(Vec<usize>, bool)> = Vec::new();

    while !rem.is_empty() {
        let mid = rem.len() / 2;
        let mut left = mid;
        let mut right = mid;
        let mut used_w = grps[rem[mid]].block_w;
        let is_oversized = used_w > avail_w + 1.0;

        if !is_oversized {
            loop {
                let can_left = left > 0
                    && used_w + group_gap_x + grps[rem[left - 1]].block_w <= avail_w + 1.0;
                let can_right = right + 1 < rem.len()
                    && used_w + group_gap_x + grps[rem[right + 1]].block_w <= avail_w + 1.0;
                if !can_left && !can_right {
                    break;
                }
                let rem_left_cnt = left;
                let rem_right_cnt = rem.len().saturating_sub(right + 1);
                if can_left && (!can_right || rem_left_cnt >= rem_right_cnt) {
                    left -= 1;
                    used_w += group_gap_x + grps[rem[left]].block_w;
                } else {
                    right += 1;
                    used_w += group_gap_x + grps[rem[right]].block_w;
                }
            }
        }

        let shell_row: Vec<usize> = rem[left..=right].to_vec();
        shells.push((shell_row, is_oversized));

        let mut next_rem = Vec::with_capacity(rem.len().saturating_sub(right - left + 1));
        next_rem.extend_from_slice(&rem[..left]);
        if right + 1 < rem.len() {
            next_rem.extend_from_slice(&rem[(right + 1)..]);
        }
        rem = next_rem;
    }

    shells
}

/// Ordnet Geschwistergruppen eines Dokuments (Subbaum oder Master) aufrecht (0°) innerhalb seiner
/// Umriss-Zielzone an:
/// - **Single Source of Truth:** Nutzt `group_hints` aus dem Frontend (falls vorhanden), sonst `build_contour_sibling_groups`.
/// - **Klammer-/Schalen-Sub-Zeilen:** Innere Zweige nah an den Eltern, äußere Zweige in tieferen Sub-Zeilen außen herum.
/// - **Elternnahe X-Ausrichtung (Barycenter-Clamping)** innerhalb der Zonen-Sehne.
/// - **Dynamische Ganghöhen** aus `edge_line_spacing_px` für überlagerungsfreie 90°-Spuren.
/// - **Feste Form-Verankerung:** Hält die gezeichnete Form bei `zone_reference_rect` fix und skaliert nur sanft hoch, wenn der Inhalt sonst nicht passt.
/// - **Geschwister-Schutz:** Bestehende Verbände bleiben untrennbar; manuell getrennte Kacheln sind eigenständig; Gepinnte bleiben fix.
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
    let mut groups: Vec<ContourGroupItem> = if !group_hints.is_empty() {
        group_hints
            .iter()
            .enumerate()
            .map(|(idx, h)| ContourGroupItem {
                group_key: h.group_key.clone(),
                anchor_parent_id: h.anchor_parent_id.clone(),
                level: h.level.max(1),
                topo_order: if h.topo_order > 0 || idx == 0 { h.topo_order } else { idx },
                member_ids: h.member_ids.clone(),
                block_w: h.block_w.max(80.0),
                block_h: h.block_h.max(48.0),
                is_pinned: h.is_pinned,
                placed_x: h.current_x,
                placed_y: h.current_y,
            })
            .collect()
    } else {
        build_contour_sibling_groups(doc, graph, person_by_id, sub_documents)
    };

    if groups.is_empty() {
        return (initial_world_scale, 0);
    }

    let line_spacing = doc.placement_settings.edge_line_spacing_px.clamp(4.0, 24.0);
    let group_gap_x = (24.0 + line_spacing * 0.75).max(28.0);
    let zone_pad_x = 12.0f64;
    let zone_pad_y = 14.0f64;

    let mut asc_levels: Vec<usize> = groups.iter().map(|g| g.level).collect();
    asc_levels.sort();
    asc_levels.dedup();

    let is_top_down = doc.growth_direction == "top_down";
    let growth_dir = doc.growth_direction.clone();

    // Feste Form-Verankerung:
    // - Mit fixed_zone_ref (Canvas-Aufruf mit gezeichneter Form): starte exakt bei bestehendem world_scale
    //   (Form bleibt stabil stehen und wird nur sanft vergrößert, falls Inhalt sonst nicht hineinpasst).
    // - Ohne fixed_zone_ref (Headless): kalibriere aus realer Gruppenfläche & Zielfüllgrad.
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
        let total_groups_area: f64 = groups
            .iter()
            .map(|g| (g.block_w + group_gap_x) * (g.block_h + 36.0 + line_spacing * 2.0))
            .sum();
        let zone_cap_norm =
            (primary_zone_norm.area_norm * primary_zone_norm.target_fill_ratio).max(0.05);
        let init_s = ((1.12 * total_groups_area) / (bg_base_w * bg_base_h * zone_cap_norm))
            .sqrt()
            .max(initial_world_scale * 0.55)
            .clamp(0.35, 24.0);
        (bg_origin, bg_base_w, bg_base_h, init_s)
    };

    let run_pack_pass = |scale: f64, grps: &mut [ContourGroupItem]| -> (ZoneWorldGeom, f64, f64) {
        let zone = primary_zone_norm.project_to_world(
            eff_origin,
            eff_base_w * scale,
            eff_base_h * scale,
            &growth_dir,
        );
        let usable_top = zone.bbox_min.y + zone_pad_y;
        let usable_bottom = (zone.bbox_max.y - zone_pad_y).max(usable_top + 60.0);
        let usable_h = (usable_bottom - usable_top).max(60.0);

        let pinned_rects: Vec<Rect2D> = grps
            .iter()
            .filter(|g| g.is_pinned)
            .map(|g| Rect2D {
                x: g.placed_x,
                y: g.placed_y,
                w: g.block_w,
                h: g.block_h,
            })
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

        // Schritt A: In aufsteigender Generationenfolge (1 -> N) Schalen bilden und vorläufige Eltern-X
        // berechnen, damit jede Generation ihre Gruppen exakt nach Eltern-X sortiert!
        let mut person_x_center: HashMap<String, f64> = HashMap::new();
        for g in grps.iter().filter(|g| g.is_pinned) {
            let n = g.member_ids.len().max(1) as f64;
            let step = g.block_w / n;
            for (mi, mid) in g.member_ids.iter().enumerate() {
                person_x_center.insert(mid.clone(), g.placed_x + (mi as f64 + 0.5) * step);
            }
        }

        // Pro Generation (aufsteigend): liste der visuellen Sub-Zeilen in Schalen-Reihenfolge (Schale 0 = elternnah)
        struct LevelPlan {
            level: usize,
            shells: Vec<(Vec<usize>, f64, bool)>, // (group_indices, row_h, is_oversized)
        }
        let mut level_plans: Vec<LevelPlan> = Vec::with_capacity(asc_levels.len());
        let lvl_count = asc_levels.len().max(1) as f64;

        for (li, &lvl) in asc_levels.iter().enumerate() {
            let mut lvl_indices: Vec<usize> = grps
                .iter()
                .enumerate()
                .filter(|(_, g)| !g.is_pinned && g.level == lvl)
                .map(|(i, _)| i)
                .collect();
            if lvl_indices.is_empty() {
                continue;
            }

            // Sortiere nach bekanntem Eltern-X (Barycenter), Tie-Break: DFS-topo_order
            lvl_indices.sort_by(|&a, &b| {
                let pa = grps[a]
                    .anchor_parent_id
                    .as_ref()
                    .and_then(|pid| person_x_center.get(pid).copied())
                    .unwrap_or(zone.centroid.x);
                let pb = grps[b]
                    .anchor_parent_id
                    .as_ref()
                    .and_then(|pid| person_x_center.get(pid).copied())
                    .unwrap_or(zone.centroid.x);
                pa.partial_cmp(&pb)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| grps[a].topo_order.cmp(&grps[b].topo_order))
            });

            // Geschätzte vertikale Position dieser Generation innerhalb der Zone für die Sehnenbreite
            let frac = if is_top_down {
                (li as f64 + 0.5) / lvl_count
            } else {
                1.0 - (li as f64 + 0.5) / lvl_count
            };
            let est_y = usable_top + frac * usable_h;
            let avg_h = lvl_indices
                .iter()
                .map(|&i| grps[i].block_h)
                .fold(64.0f64, f64::max);
            let (ax0, ax1) = free_span_at(est_y - avg_h * 0.5, avg_h);
            let avail_w = (ax1 - ax0).max(0.0);

            let raw_shells =
                partition_level_into_nested_shells(&lvl_indices, grps, avail_w, group_gap_x);
            let mut shells_with_h = Vec::with_capacity(raw_shells.len());
            for (row_ids, is_ov) in raw_shells {
                let rh = row_ids
                    .iter()
                    .map(|&i| grps[i].block_h)
                    .fold(52.0f64, f64::max);
                // Vorläufige X-Positionen (elternnah geklemmt) eintragen für Folgegeneration
                let row_w: f64 = row_ids.iter().map(|&i| grps[i].block_w).sum::<f64>()
                    + (row_ids.len().saturating_sub(1) as f64) * group_gap_x;
                let mut parent_xs: Vec<f64> = row_ids
                    .iter()
                    .filter_map(|&i| {
                        grps[i]
                            .anchor_parent_id
                            .as_ref()
                            .and_then(|pid| person_x_center.get(pid).copied())
                    })
                    .collect();
                let target_cx = if parent_xs.is_empty() {
                    (ax0 + ax1) * 0.5
                } else {
                    parent_xs.iter().sum::<f64>() / parent_xs.len() as f64
                };
                parent_xs.clear();
                let mut x_pos = if is_ov || row_w >= avail_w {
                    (ax0 + ax1) * 0.5 - row_w * 0.5
                } else {
                    (target_cx - row_w * 0.5).clamp(ax0, (ax1 - row_w).max(ax0))
                };
                for &gi in &row_ids {
                    let n = grps[gi].member_ids.len().max(1) as f64;
                    let step = grps[gi].block_w / n;
                    for (mi, mid) in grps[gi].member_ids.iter().enumerate() {
                        person_x_center.insert(mid.clone(), x_pos + (mi as f64 + 0.5) * step);
                    }
                    x_pos += grps[gi].block_w + group_gap_x;
                }
                shells_with_h.push((row_ids, rh, is_ov));
            }
            level_plans.push(LevelPlan {
                level: lvl,
                shells: shells_with_h,
            });
        }

        // Schritt B: Visuelle Reihenfolge von oben nach unten (top_down: Gen 1..N mit Schale 0..S;
        // bottom_up: Gen N..1 mit Schale S..0, damit Schale 0 immer direkt bei den Eltern liegt!)
        struct VisualRow {
            level: usize,
            row_ids: Vec<usize>,
            row_h: f64,
            is_oversized: bool,
            gap_after_y: f64,
        }
        let mut visual_rows: Vec<VisualRow> = Vec::new();
        let ordered_plans: Vec<&LevelPlan> = if is_top_down {
            level_plans.iter().collect()
        } else {
            level_plans.iter().rev().collect()
        };

        for (p_idx, lp) in ordered_plans.iter().enumerate() {
            let shell_order: Vec<usize> = if is_top_down {
                (0..lp.shells.len()).collect()
            } else {
                (0..lp.shells.len()).rev().collect()
            };
            let is_last_level = p_idx + 1 >= ordered_plans.len();
            let gen_edge_count = lp.shells.iter().map(|s| s.0.len()).sum::<usize>();
            let dyn_gen_gap_y =
                (40.0 + (gen_edge_count.min(12) as f64) * line_spacing * 0.65).max(54.0);

            for (s_pos, &si) in shell_order.iter().enumerate() {
                let (ref row_ids, row_h, is_ov) = lp.shells[si];
                let is_last_in_lvl = s_pos + 1 >= shell_order.len();
                let outer_tracks = lp.shells.len().saturating_sub(1).max(1) + row_ids.len().min(6);
                let dyn_sub_gap_y =
                    (24.0 + (outer_tracks.min(8) as f64) * line_spacing).max(32.0);
                let gap_after_y = if !is_last_in_lvl {
                    dyn_sub_gap_y
                } else if !is_last_level {
                    dyn_gen_gap_y
                } else {
                    0.0
                };
                visual_rows.push(VisualRow {
                    level: lp.level,
                    row_ids: row_ids.clone(),
                    row_h,
                    is_oversized: is_ov,
                    gap_after_y,
                });
            }
        }

        let total_used_h: f64 = visual_rows
            .iter()
            .map(|r| r.row_h + r.gap_after_y)
            .sum::<f64>()
            .max(1.0);

        // Schritt C: Finale Y-Zentrierung in der festen Zone & elternnahe X-Ausrichtung (Barycenter-Clamping)
        let start_y = if total_used_h < usable_h {
            usable_top + (usable_h - total_used_h) * 0.5
        } else {
            usable_top
        };

        let mut row_ys: Vec<f64> = Vec::with_capacity(visual_rows.len());
        let mut y_cur = start_y;
        for vr in &visual_rows {
            row_ys.push(y_cur);
            y_cur += vr.row_h + vr.gap_after_y;
        }

        // Finale X-Platzierung in aufsteigender Generationenfolge (Eltern vor Kindern -> exakte Barycenter!)
        let mut final_person_x: HashMap<String, f64> = HashMap::new();
        for g in grps.iter().filter(|g| g.is_pinned) {
            let n = g.member_ids.len().max(1) as f64;
            let step = g.block_w / n;
            for (mi, mid) in g.member_ids.iter().enumerate() {
                final_person_x.insert(mid.clone(), g.placed_x + (mi as f64 + 0.5) * step);
            }
        }

        let mut row_order_by_gen: Vec<usize> = (0..visual_rows.len()).collect();
        row_order_by_gen.sort_by_key(|&ri| visual_rows[ri].level);

        for ri in row_order_by_gen {
            let vr = &visual_rows[ri];
            let ny = row_ys[ri];
            let (ax0, ax1) = free_span_at(ny, vr.row_h);
            let avail_w = (ax1 - ax0).max(0.0);
            let row_w: f64 = vr.row_ids.iter().map(|&i| grps[i].block_w).sum::<f64>()
                + (vr.row_ids.len().saturating_sub(1) as f64) * group_gap_x;

            let parent_xs: Vec<f64> = vr
                .row_ids
                .iter()
                .filter_map(|&i| {
                    grps[i]
                        .anchor_parent_id
                        .as_ref()
                        .and_then(|pid| final_person_x.get(pid).copied())
                })
                .collect();
            let target_cx = if parent_xs.is_empty() {
                (ax0 + ax1) * 0.5
            } else {
                parent_xs.iter().sum::<f64>() / parent_xs.len() as f64
            };

            let mut x_pos = if vr.is_oversized || row_w >= avail_w {
                (ax0 + ax1) * 0.5 - row_w * 0.5
            } else {
                (target_cx - row_w * 0.5).clamp(ax0, (ax1 - row_w).max(ax0))
            };

            // Bei äußeren Schalen mit 2 Gruppen (links & rechts außen) optional sanft unter ihre jeweiligen Eltern spreizen
            if vr.row_ids.len() == 2 && !vr.is_oversized && row_w + group_gap_x < avail_w {
                let g_l = vr.row_ids[0];
                let g_r = vr.row_ids[1];
                let pl = grps[g_l]
                    .anchor_parent_id
                    .as_ref()
                    .and_then(|pid| final_person_x.get(pid).copied());
                let pr = grps[g_r]
                    .anchor_parent_id
                    .as_ref()
                    .and_then(|pid| final_person_x.get(pid).copied());
                if let (Some(px_l), Some(px_r)) = (pl, pr) {
                    let cand_l = (px_l - grps[g_l].block_w * 0.5).clamp(ax0, (ax1 - grps[g_l].block_w).max(ax0));
                    let cand_r = (px_r - grps[g_r].block_w * 0.5).clamp(ax0, (ax1 - grps[g_r].block_w).max(ax0));
                    if cand_l + grps[g_l].block_w + group_gap_x <= cand_r {
                        grps[g_l].placed_x = cand_l;
                        grps[g_l].placed_y = ny;
                        grps[g_r].placed_x = cand_r;
                        grps[g_r].placed_y = ny;
                        for &gi in &[g_l, g_r] {
                            let n = grps[gi].member_ids.len().max(1) as f64;
                            let step = grps[gi].block_w / n;
                            for (mi, mid) in grps[gi].member_ids.iter().enumerate() {
                                final_person_x.insert(mid.clone(), grps[gi].placed_x + (mi as f64 + 0.5) * step);
                            }
                        }
                        continue;
                    }
                }
            }

            for &gi in &vr.row_ids {
                grps[gi].placed_x = x_pos;
                grps[gi].placed_y = ny;
                let n = grps[gi].member_ids.len().max(1) as f64;
                let step = grps[gi].block_w / n;
                for (mi, mid) in grps[gi].member_ids.iter().enumerate() {
                    final_person_x.insert(mid.clone(), x_pos + (mi as f64 + 0.5) * step);
                }
                x_pos += grps[gi].block_w + group_gap_x;
            }
        }

        (zone, total_used_h, usable_h)
    };

    // Pass 1..3: Feste Form respektieren! Nur sanft nach oben skalieren, wenn Inhalt vertikal
    // nicht hineinpasst (kein unnötiges Schrumpfen oder Springen der gezeichneten Form!).
    let mut final_zone = primary_zone_norm.project_to_world(
        eff_origin,
        eff_base_w * world_scale,
        eff_base_h * world_scale,
        &growth_dir,
    );
    for pass in 0..3 {
        let (z, used_h, usable_h) = run_pack_pass(world_scale, &mut groups);
        final_zone = z;
        on_progress(DesignSolveProgressPayload {
            document_id: doc.id.clone(),
            phase: "packing".to_string(),
            percent: 55 + pass * 12,
            processed: (pass + 1) as usize,
            total: 3,
            message: format!("Klammer-Kontur-Packing (Durchgang {}/3)…", pass + 1),
        });
        if used_h > usable_h * 1.03 {
            let boost = (used_h / (usable_h * 0.94)).clamp(1.03, 1.9);
            world_scale = (world_scale * boost).clamp(0.35, 24.0);
        } else {
            break;
        }
    }

    // Ergebnisse nicht-destruktiv in doc.group_rules schreiben (gepinnte Gruppen unberührt,
    // max_columns_per_row und custom_group_key bleiben unangetastet!)
    let mut placed_count = 0usize;
    for g in &groups {
        if g.is_pinned {
            continue;
        }
        let auto_tf = Transform2DDto {
            x: (g.placed_x * 10.0).round() / 10.0,
            y: (g.placed_y * 10.0).round() / 10.0,
            rotation_deg: 0.0,
            scale: 1.0,
        };
        if let Some(existing) = doc.group_rules.iter_mut().find(|r| r.group_key == g.group_key) {
            if existing.layout_override.is_pinned {
                continue;
            }
            existing.anchor_parent_id = g.anchor_parent_id.clone();
            existing.detach_from_level_band = true;
            existing.target_zone_id = Some(final_zone.id.clone());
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
                detach_from_level_band: true,
                target_zone_id: Some(final_zone.id.clone()),
                auto_transform: Some(auto_tf),
                layout_override: LayoutOverrideDto::default(),
            });
        }
        placed_count += 1;
    }

    doc.placement_settings.break_generation_levels = true;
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
              ('I1', 'I1', 'Heinrich', 'Froning', 'M', '1850', '1920', '{}'),
              ('I2', 'I2', 'Maria', 'Froning', 'F', '1854', '1928', '{}'),
              ('I3', 'I3', 'Wilhelm', 'Froning', 'M', '1880', '1950', '{}'),
              ('I4', 'I4', 'Anna', 'Froning', 'F', '1883', '1958', '{}'),
              ('I5', 'I5', 'Karl', 'Froning', 'M', '1886', '1962', '{}'),
              ('I6', 'I6', 'Bernard', 'Froning', 'M', '1910', '1980', '{}'),
              ('I7', 'I7', 'Clara', 'Froning', 'F', '1914', '1992', '{}'),
              ('I8', 'I8', 'Emil', 'Froning', 'M', '1912', '1985', '{}'),
              ('I9', 'I9', 'Luise', 'Froning', 'F', '1916', '1999', '{}');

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
            VALUES ('I10', 'I10', 'Neugeborenes', 'Froning', 'M', '1920', '{}');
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
            VALUES ('I11', 'I11', 'Nachkomme', 'Froning', 'F', '1945', '{}');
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
                ('I20', 'I20', 'Franz', 'Froning', 'M', '1911', '{}'),
                ('I21', 'I21', 'Greta', 'Froning', 'F', '1915', '{}');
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
                assert!(r.detach_from_level_band);
                r.auto_transform.as_ref().expect("auto_transform fehlt").y
            })
            .collect();
        let min_y = gen3_ys.iter().copied().fold(f64::INFINITY, f64::min);
        let max_y = gen3_ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(
            max_y - min_y >= 50.0,
            "Die 3 Geschwistergruppen in Gen 3 hätten auf Sub-Zeilen umbrochen werden müssen: {:?}",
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
                ('I30', 'I30', 'Kind3', 'Froning', 'M', '{}'),
                ('I31', 'I31', 'Kind4', 'Froning', 'F', '{}'),
                ('I32', 'I32', 'Kind5', 'Froning', 'M', '{}'),
                ('I33', 'I33', 'Kind6', 'Froning', 'F', '{}');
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
        assert!(sib_rule.detach_from_level_band);
        assert!(sib_rule.auto_transform.is_some());
    }

    #[test]
    fn test_subtree_contour_solver_treats_manually_split_siblings_as_independent_units() {
        let mut conn = crate::db::init_in_memory_database().unwrap();
        seed_test_family_tree(&mut conn);
        // 4 Kinder unter I3: I6 & I7 bleiben im Verband; I30 & I31 sind manuell als Einzelkacheln herausgelöst
        conn.execute_batch(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data) VALUES
                ('I30', 'I30', 'DetachedA', 'Froning', 'M', '{}'),
                ('I31', 'I31', 'DetachedB', 'Froning', 'F', '{}');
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

        assert!((y_b - y_c).abs() < 1.0, "B ({}) und C ({}) müssen in derselben inneren Sub-Zeile stehen", y_b, y_c);
        assert!((y_a - y_d).abs() < 1.0, "A ({}) und D ({}) müssen in derselben äußeren Sub-Zeile stehen", y_a, y_d);
        assert!(
            y_b > y_a + 40.0 && y_gen2 > y_b + 40.0,
            "Bei bottom_up müssen innere Zweige B/C ({}) zwischen äußeren A/D ({}) und Eltern ({}) liegen",
            y_b,
            y_a,
            y_gen2
        );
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
}
