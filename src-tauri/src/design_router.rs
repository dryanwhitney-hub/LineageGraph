use petgraph::algo::astar;
use petgraph::graph::{DiGraph, NodeIndex};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

// ============================================================================
// Öffentliche Request- & Response-DTOs für Globales A*-Routing
// ============================================================================

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RoutingObstacleDto {
    pub id: String,
    #[serde(default)]
    pub kind: String, // "card" | "subtree"
    pub center: [f64; 2],
    pub half_extents: [f64; 2],
    #[serde(default)]
    pub rotation_deg: f64,
    #[serde(default)]
    pub padding: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PortAnchorObbDto {
    pub center: [f64; 2],
    pub half_extents: [f64; 2],
    #[serde(default)]
    pub rotation_deg: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GlobalEdgeInputDto {
    pub edge_key: String,
    pub parent_id: String,
    pub parent_anchor: PortAnchorObbDto,
    #[serde(default)]
    pub target_ids: Vec<String>,
    pub target_anchors: Vec<PortAnchorObbDto>,
    #[serde(default = "default_growth_dir")]
    pub growth_direction: String,
    #[serde(default = "default_routing_style")]
    pub routing_style: String,
    #[serde(default)]
    pub custom_waypoints: Vec<[f64; 2]>,
    #[serde(default)]
    pub is_pinned: bool,
    #[serde(default)]
    pub ignore_obstacle_ids: Vec<String>,
    #[serde(default)]
    pub lane_offset_delta: f64,
    #[serde(default)]
    pub manual_lane_y: Option<f64>,
    #[serde(default)]
    pub bus_offset_delta: f64,
    #[serde(default)]
    pub manual_bus_y: Option<f64>,
}

fn default_growth_dir() -> String {
    "bottom_up".to_string()
}

fn default_routing_style() -> String {
    "orthogonal_bus".to_string()
}

fn default_obstacle_pad() -> f64 {
    12.0
}

fn default_crossing_penalty() -> f64 {
    1600.0
}

fn default_turn_penalty() -> f64 {
    120.0
}

fn default_bridge_style() -> String {
    "arc".to_string()
}

fn default_bridge_radius() -> f64 {
    5.5
}

fn default_line_spacing_px() -> f64 {
    8.0
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GlobalRoutingRequest {
    pub document_id: String,
    #[serde(default)]
    pub obstacles: Vec<RoutingObstacleDto>,
    #[serde(default)]
    pub edges: Vec<GlobalEdgeInputDto>,
    #[serde(default = "default_obstacle_pad")]
    pub obstacle_padding_px: f64,
    #[serde(default = "default_crossing_penalty")]
    pub crossing_penalty: f64,
    #[serde(default = "default_turn_penalty")]
    pub turn_penalty: f64,
    #[serde(default = "default_true")]
    pub enable_bridges: bool,
    #[serde(default = "default_bridge_style")]
    pub bridge_style: String, // "arc" | "gap"
    #[serde(default = "default_bridge_radius")]
    pub bridge_radius: f64,
    #[serde(default = "default_line_spacing_px")]
    pub line_spacing_px: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RoutedBridgeArcDto {
    pub cx: f64,
    pub cy: f64,
    pub radius: f64,
    pub orientation: String, // "horizontal" | "vertical" | "oblique"
    pub sweep_up: bool,
    pub angle_deg: f64,
    pub style: String, // "arc" | "gap"
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RoutedArrowDto {
    pub x: f64,
    pub y: f64,
    pub points: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RoutedParentAnchorDto {
    pub x: f64,
    pub y: f64,
    pub d: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RoutedGlobalEdgeDto {
    pub edge_key: String,
    pub svg_path: String,
    pub trunk_path: String,
    pub branch_path: String,
    pub polyline_points: Vec<[f64; 2]>,
    pub parent_port: [f64; 2],
    pub parent_anchor: RoutedParentAnchorDto,
    pub child_arrows: Vec<RoutedArrowDto>,
    pub bridge_arcs: Vec<RoutedBridgeArcDto>,
    pub crossing_count: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GlobalRoutingResult {
    pub document_id: String,
    pub edges: Vec<RoutedGlobalEdgeDto>,
    pub total_crossings: usize,
    pub total_bridges: usize,
    pub elapsed_ms: u64,
}

// ============================================================================
// 2D-OBB-Mathematik & Räumlicher Hash-Index (Performance für 1.800+ Einträge)
// ============================================================================

#[derive(Debug, Clone, Copy)]
struct Obb {
    center: [f64; 2],
    half: [f64; 2],
    cos: f64,
    sin: f64,
}

impl Obb {
    fn from_center_half_rot(center: [f64; 2], half: [f64; 2], rotation_deg: f64, extra_pad: f64) -> Self {
        let rad = rotation_deg.to_radians();
        Self {
            center,
            half: [
                (half[0] + extra_pad).max(1.0),
                (half[1] + extra_pad).max(1.0),
            ],
            cos: rad.cos(),
            sin: rad.sin(),
        }
    }

    fn world_to_local(&self, p: [f64; 2]) -> [f64; 2] {
        let dx = p[0] - self.center[0];
        let dy = p[1] - self.center[1];
        [dx * self.cos + dy * self.sin, -dx * self.sin + dy * self.cos]
    }

    fn local_to_world(&self, lp: [f64; 2]) -> [f64; 2] {
        [
            self.center[0] + lp[0] * self.cos - lp[1] * self.sin,
            self.center[1] + lp[0] * self.sin + lp[1] * self.cos,
        ]
    }

    fn world_aabb(&self, margin: f64) -> [f64; 4] {
        let ex = (self.half[0] * self.cos).abs() + (self.half[1] * self.sin).abs() + margin;
        let ey = (self.half[0] * self.sin).abs() + (self.half[1] * self.cos).abs() + margin;
        [
            self.center[0] - ex,
            self.center[1] - ey,
            self.center[0] + ex,
            self.center[1] + ey,
        ]
    }

    /// Exakte Liang-Barsky Slab-Schnittprüfung im gedrehten lokalen OBB-System.
    fn intersects_segment(&self, p0: [f64; 2], p1: [f64; 2]) -> bool {
        let a = self.world_to_local(p0);
        let b = self.world_to_local(p1);
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];

        let mut t0 = 0.0f64;
        let mut t1 = 1.0f64;

        let checks = [
            (-dx, a[0] + self.half[0]),
            (dx, self.half[0] - a[0]),
            (-dy, a[1] + self.half[1]),
            (dy, self.half[1] - a[1]),
        ];

        for (p, q) in checks {
            if p.abs() < 1e-9 {
                if q <= 0.0 {
                    return false;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    if r > t1 {
                        return false;
                    }
                    if r > t0 {
                        t0 = r;
                    }
                } else {
                    if r < t0 {
                        return false;
                    }
                    if r < t1 {
                        t1 = r;
                    }
                }
            }
        }
        t0 < t1 - 1e-4
    }
}

struct SpatialGrid {
    cell_size: f64,
    cells: HashMap<(i32, i32), Vec<usize>>,
}

impl SpatialGrid {
    fn new(cell_size: f64) -> Self {
        Self {
            cell_size: cell_size.max(32.0),
            cells: HashMap::new(),
        }
    }

    fn cell_range(&self, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> (i32, i32, i32, i32) {
        let gx0 = (min_x / self.cell_size).floor() as i32;
        let gy0 = (min_y / self.cell_size).floor() as i32;
        let gx1 = (max_x / self.cell_size).floor() as i32;
        let gy1 = (max_y / self.cell_size).floor() as i32;
        (gx0, gy0, gx1, gy1)
    }

    fn insert_aabb(&mut self, id: usize, aabb: [f64; 4]) {
        let (gx0, gy0, gx1, gy1) = self.cell_range(aabb[0], aabb[1], aabb[2], aabb[3]);
        for gx in gx0..=gx1 {
            for gy in gy0..=gy1 {
                self.cells.entry((gx, gy)).or_default().push(id);
            }
        }
    }

    fn query_aabb(&self, aabb: [f64; 4], out: &mut Vec<usize>, seen: &mut HashSet<usize>) {
        out.clear();
        seen.clear();
        let (gx0, gy0, gx1, gy1) = self.cell_range(aabb[0], aabb[1], aabb[2], aabb[3]);
        for gx in gx0..=gx1 {
            for gy in gy0..=gy1 {
                if let Some(bucket) = self.cells.get(&(gx, gy)) {
                    for &id in bucket {
                        if seen.insert(id) {
                            out.push(id);
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct PlacedSeg {
    edge_idx: usize,
    a: [f64; 2],
    b: [f64; 2],
}

fn segment_aabb(a: [f64; 2], b: [f64; 2], margin: f64) -> [f64; 4] {
    [
        a[0].min(b[0]) - margin,
        a[1].min(b[1]) - margin,
        a[0].max(b[0]) + margin,
        a[1].max(b[1]) + margin,
    ]
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    (dx * dx + dy * dy).sqrt()
}

/// Parametrischer 2D-Schnittpunkt zweier Liniensegmente `a0->a1` und `b0->b1`.
/// Gibt `Some((t_a, t_b, ix, iy))` für echte innere Schnittpunkte zurück (ohne kollineare Überlagerung).
fn segment_intersection_param(
    a0: [f64; 2],
    a1: [f64; 2],
    b0: [f64; 2],
    b1: [f64; 2],
) -> Option<(f64, f64, f64, f64)> {
    let dax = a1[0] - a0[0];
    let day = a1[1] - a0[1];
    let dbx = b1[0] - b0[0];
    let dby = b1[1] - b0[1];
    let len_a = dax.hypot(day);
    let len_b = dbx.hypot(dby);
    if len_a < 1e-4 || len_b < 1e-4 {
        return None;
    }

    let denom = dax * dby - day * dbx;
    let sin_angle = denom / (len_a * len_b);
    if sin_angle.abs() < 0.12 {
        return None;
    }

    let rx = b0[0] - a0[0];
    let ry = b0[1] - a0[1];
    let t = (rx * dby - ry * dbx) / denom;
    let u = (rx * day - ry * dax) / denom;
    if (0.005..=0.995).contains(&t) && (0.005..=0.995).contains(&u) {
        Some((t, u, a0[0] + t * dax, a0[1] + t * day))
    } else {
        None
    }
}

#[derive(Debug, Clone)]
struct ObstacleInfo {
    id: String,
    is_card: bool,
    obb: Obb,
    raw_aabb: [f64; 4], // [min_x, min_y, max_x, max_y] ohne Padding
    port_xs: Vec<f64>,  // Mittelachse + reale Anschluss-X-Positionen für Port-Sperrzone (Regel 3d)
}

#[derive(Debug, Clone, Copy)]
struct CorridorBounds {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
}

const CARD_VERTICAL_CLEARANCE_PX: f64 = 10.0;
const CARD_PORT_EXCLUSION_PX: f64 = 12.0;
const MIN_JOG_PX: f64 = 18.0;
const EDGE_ALIGN_SNAP_PX: f64 = 10.0;

// ============================================================================
// Strenge horizontale Port-Zuweisung (ausschließlich zugewandte Kachelkanten)
// ============================================================================

#[derive(Debug, Clone)]
struct AssignedLegPorts {
    parent_port: [f64; 2],
    parent_stub: [f64; 2],
    parent_anchor: RoutedParentAnchorDto,
    target_ports: Vec<([f64; 2], [f64; 2], RoutedArrowDto)>, // (stop_port, outer_stub, arrow)
}

#[derive(Debug, Clone, Copy)]
struct PortRequest {
    edge_idx: usize,
    sub_idx: usize,
    target_world: [f64; 2],
}

fn assign_sorted_ports(
    edges: &[GlobalEdgeInputDto],
    stub_pad: f64,
) -> (Vec<AssignedLegPorts>, HashMap<String, Vec<f64>>) {
    let mut parent_requests: HashMap<&str, Vec<PortRequest>> = HashMap::new();
    let mut child_requests: HashMap<String, Vec<PortRequest>> = HashMap::new();
    let mut card_port_xs: HashMap<String, Vec<f64>> = HashMap::new();

    for (e_idx, edge) in edges.iter().enumerate() {
        let p_target = if let Some(&wp0) = edge.custom_waypoints.first() {
            wp0
        } else if !edge.target_anchors.is_empty() {
            let sx: f64 = edge.target_anchors.iter().map(|t| t.center[0]).sum();
            let sy: f64 = edge.target_anchors.iter().map(|t| t.center[1]).sum();
            let cnt = edge.target_anchors.len() as f64;
            [sx / cnt, sy / cnt]
        } else {
            edge.parent_anchor.center
        };
        parent_requests
            .entry(edge.parent_id.as_str())
            .or_default()
            .push(PortRequest {
                edge_idx: e_idx,
                sub_idx: 0,
                target_world: p_target,
            });

        let p_src = if let Some(&wplast) = edge.custom_waypoints.last() {
            wplast
        } else {
            edge.parent_anchor.center
        };
        for (s_idx, _ta) in edge.target_anchors.iter().enumerate() {
            let tid = edge
                .target_ids
                .get(s_idx)
                .cloned()
                .unwrap_or_else(|| format!("{}::target_{}", edge.edge_key, s_idx));
            child_requests.entry(tid).or_default().push(PortRequest {
                edge_idx: e_idx,
                sub_idx: s_idx,
                target_world: p_src,
            });
        }
    }

    let safe_stub_len = (stub_pad.min(10.0) + 4.0).clamp(6.0, 14.0);

    let mut parent_port_map: HashMap<usize, ([f64; 2], [f64; 2], RoutedParentAnchorDto)> =
        HashMap::new();
    for (pid, reqs) in parent_requests {
        if reqs.is_empty() {
            continue;
        }
        let sample_edge = &edges[reqs[0].edge_idx];
        let obb = Obb::from_center_half_rot(
            sample_edge.parent_anchor.center,
            sample_edge.parent_anchor.half_extents,
            sample_edge.parent_anchor.rotation_deg,
            0.0,
        );
        // Regel 2a: strikt zugewandte horizontale Kante (oben bei bottom_up, unten bei top_down)
        let dir_y = if sample_edge.growth_direction == "top_down" {
            1.0
        } else {
            -1.0
        };

        let mut sorted: Vec<(usize, f64)> = reqs
            .iter()
            .map(|r| {
                let lp = obb.world_to_local(r.target_world);
                let forward = (lp[1] * dir_y).max(1.0);
                let ang = lp[0].atan2(forward);
                (r.edge_idx, ang)
            })
            .collect();
        sorted.sort_by(|a, b| {
            a.1.partial_cmp(&b.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });

        for &(e_idx, _) in &sorted {
            // Ausgehender Anknüpfpunkt liegt IMMER exakt mittig (t = 0.0) an der zugewandten horizontalen Kante
            let loc_port = [0.0, dir_y * obb.half[1]];
            let w_port = obb.local_to_world(loc_port);
            // Vertikaler Austritt strikt in Wuchsrichtung (dir_y)
            let w_stub = [w_port[0], w_port[1] + dir_y * safe_stub_len];
            card_port_xs.entry(pid.to_string()).or_default().push(w_port[0]);

            // Halbkreis-Anker exakt mittig an der horizontalen Austrittskante
            let a0 = [w_port[0] - 5.0, w_port[1]];
            let a1 = [w_port[0] + 5.0, w_port[1]];
            let sweep = if dir_y < 0.0 { 1 } else { 0 };
            let anchor_d = format!(
                "M {:.2} {:.2} A 5 5 0 0 {} {:.2} {:.2} Z",
                a0[0], a0[1], sweep, a1[0], a1[1]
            );
            parent_port_map.insert(
                e_idx,
                (
                    w_port,
                    w_stub,
                    RoutedParentAnchorDto {
                        x: w_port[0],
                        y: w_port[1],
                        d: anchor_d,
                    },
                ),
            );
        }
    }

    let mut child_port_map: HashMap<(usize, usize), ([f64; 2], [f64; 2], RoutedArrowDto)> =
        HashMap::new();
    for (cid, reqs) in child_requests {
        if reqs.is_empty() {
            continue;
        }
        let sample_e = &edges[reqs[0].edge_idx];
        let sample_ta = &sample_e.target_anchors[reqs[0].sub_idx];
        let obb = Obb::from_center_half_rot(
            sample_ta.center,
            sample_ta.half_extents,
            sample_ta.rotation_deg,
            0.0,
        );
        let dir_y = if sample_e.growth_direction == "top_down" {
            1.0
        } else {
            -1.0
        };

        let mut sorted: Vec<(usize, usize, f64)> = reqs
            .iter()
            .map(|r| {
                let lp = obb.world_to_local(r.target_world);
                let forward = (-lp[1] * dir_y).max(1.0);
                let ang = lp[0].atan2(forward);
                (r.edge_idx, r.sub_idx, ang)
            })
            .collect();
        sorted.sort_by(|a, b| {
            a.2.partial_cmp(&b.2)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });

        let k = sorted.len();
        for (slot_i, (e_idx, s_idx, _)) in sorted.iter().enumerate() {
            let t = if k == 1 {
                0.0
            } else {
                -0.68 + 1.36 * (slot_i as f64 / (k - 1) as f64)
            };
            // Eingehender Port strikt auf der elternzugewandten horizontalen Kante (-dir_y * half_h)
            let loc_port = [t * obb.half[0], -dir_y * obb.half[1]];
            let loc_stop = [t * obb.half[0], -dir_y * (obb.half[1] + 3.0)];
            let loc_arrow_l = [t * obb.half[0] - 4.0, -dir_y * (obb.half[1] + 7.5)];
            let loc_arrow_r = [t * obb.half[0] + 4.0, -dir_y * (obb.half[1] + 7.5)];

            let wp = obb.local_to_world(loc_port);
            let ws = obb.local_to_world(loc_stop);
            let wstub = [ws[0], ws[1] - dir_y * safe_stub_len];
            card_port_xs.entry(cid.clone()).or_default().push(wp[0]);

            let al = obb.local_to_world(loc_arrow_l);
            let ar = obb.local_to_world(loc_arrow_r);

            let arrow_pts = format!(
                "{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
                wp[0], wp[1], al[0], al[1], ar[0], ar[1]
            );
            child_port_map.insert(
                (*e_idx, *s_idx),
                (
                    ws,
                    wstub,
                    RoutedArrowDto {
                        x: wp[0],
                        y: wp[1],
                        points: arrow_pts,
                    },
                ),
            );
        }
    }

    let mut out = Vec::with_capacity(edges.len());
    for (e_idx, edge) in edges.iter().enumerate() {
        let (parent_port, parent_stub, parent_anchor) =
            parent_port_map.remove(&e_idx).unwrap_or_else(|| {
                let c = edge.parent_anchor.center;
                (
                    c,
                    c,
                    RoutedParentAnchorDto {
                        x: c[0],
                        y: c[1],
                        d: String::new(),
                    },
                )
            });
        let mut target_ports = Vec::with_capacity(edge.target_anchors.len());
        for s_idx in 0..edge.target_anchors.len() {
            if let Some(v) = child_port_map.remove(&(e_idx, s_idx)) {
                target_ports.push(v);
            } else {
                let c = edge.target_anchors[s_idx].center;
                target_ports.push((
                    c,
                    c,
                    RoutedArrowDto {
                        x: c[0],
                        y: c[1],
                        points: String::new(),
                    },
                ));
            }
        }
        out.push(AssignedLegPorts {
            parent_port,
            parent_stub,
            parent_anchor,
            target_ports,
        });
    }
    (out, card_port_xs)
}

// ============================================================================
// petgraph::algo::astar Strikt Orthogonales 90°-Hanan-Grid mit Kreuzungs-Penalty
// ============================================================================

fn dedup_sorted_coords(vals: &mut Vec<f64>, tol: f64) {
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut out: Vec<f64> = Vec::with_capacity(vals.len());
    for &v in vals.iter() {
        if out.last().is_none_or(|&prev| (v - prev).abs() > tol) {
            out.push(v);
        }
    }
    *vals = out;
}

fn find_nearest_coord_idx(coords: &[f64], target: f64) -> usize {
    let mut best_i = 0usize;
    let mut best_d = f64::INFINITY;
    for (i, &c) in coords.iter().enumerate() {
        let d = (c - target).abs();
        if d < best_d {
            best_d = d;
            best_i = i;
        }
    }
    best_i
}

fn orthogonal_z_fallback(start: [f64; 2], goal: [f64; 2]) -> Vec<[f64; 2]> {
    if (start[0] - goal[0]).abs() < 1e-3 || (start[1] - goal[1]).abs() < 1e-3 {
        return vec![start, goal];
    }
    let mid_y = (start[1] + goal[1]) * 0.5;
    vec![start, [start[0], mid_y], [goal[0], mid_y], goal]
}

fn segment_hits_any_obstacle_info(
    p0: [f64; 2],
    p1: [f64; 2],
    obstacles: &[ObstacleInfo],
    candidate_ids: &[usize],
    ignored: &HashSet<String>,
) -> bool {
    for &oid in candidate_ids {
        let obs = &obstacles[oid];
        if ignored.contains(&obs.id) {
            continue;
        }
        if obs.obb.intersects_segment(p0, p1) {
            return true;
        }
    }
    false
}

/// Prüft, ob ein Punkt innerhalb der 90°-Knick-Verbotszone einer fremden Kachel
/// (`raw_aabb` vertikal um `CARD_VERTICAL_CLEARANCE_PX` erweitert) oder eines Subbaum-OBBs liegt.
fn vertex_in_turn_forbidden_zone(
    pt: [f64; 2],
    obstacles: &[ObstacleInfo],
    candidate_ids: &[usize],
    ignored: &HashSet<String>,
) -> bool {
    for &oid in candidate_ids {
        let obs = &obstacles[oid];
        if ignored.contains(&obs.id) {
            continue;
        }
        if obs.is_card {
            let ab = obs.raw_aabb;
            // Innerhalb der Kachel-Breite (+2 px Toleranz) und weniger als 10 px vertikal vom Rand entfernt
            if pt[0] >= ab[0] - 2.0
                && pt[0] <= ab[2] + 2.0
                && pt[1] > ab[1] - CARD_VERTICAL_CLEARANCE_PX
                && pt[1] < ab[3] + CARD_VERTICAL_CLEARANCE_PX
            {
                return true;
            }
        } else {
            let lp = obs.obb.world_to_local(pt);
            if lp[0].abs() < obs.obb.half[0] && lp[1].abs() < obs.obb.half[1] {
                return true;
            }
        }
    }
    false
}

/// Bewertet ein vertikales Gittersegment bzgl. Regel 3 (Führung hinter Kacheln):
/// - `None`: strikt verboten (trifft Subbaum-Hindernis)
/// - `Some(penalty)`: zulässig; `0.0` in freier Gasse, moderater progressiver Soft-Penalty hinter Kacheln,
///   stark erhöhter Zusatz-Penalty innerhalb der Port-/Mittelachsen-Sperrzone (`CARD_PORT_EXCLUSION_PX`).
fn evaluate_vertical_segment_behind_cards(
    p0: [f64; 2],
    p1: [f64; 2],
    obstacles: &[ObstacleInfo],
    candidate_ids: &[usize],
    ignored: &HashSet<String>,
    card_pass_counts: &[usize],
) -> Option<f64> {
    let x = (p0[0] + p1[0]) * 0.5;
    let y_lo = p0[1].min(p1[1]);
    let y_hi = p0[1].max(p1[1]);
    let mut penalty = 0.0f64;

    for &oid in candidate_ids {
        let obs = &obstacles[oid];
        if ignored.contains(&obs.id) {
            continue;
        }
        if !obs.is_card {
            // Subbaum-Container bleiben harte Hindernisse (keine Durchquerung)
            if obs.obb.intersects_segment(p0, p1) {
                return None;
            }
            continue;
        }

        let ab = obs.raw_aabb;
        // Prüfen, ob die vertikale Linie hinter dieser Kachel durchläuft
        if x >= ab[0] - 1.5 && x <= ab[2] + 1.5 && y_hi > ab[1] + 0.5 && y_lo < ab[3] - 0.5 {
            let cy = (ab[1] + ab[3]) * 0.5;
            // Penalty exakt einmal pro Kachel anrechnen (beim Überqueren der vertikalen Kachelmitte)
            if y_lo <= cy && y_hi >= cy {
                let passes = card_pass_counts.get(oid).copied().unwrap_or(0);
                // Moderater progressiver Soft-Penalty (deutlich kleiner als 1 Brücke = 1600)
                penalty += 220.0 + (passes as f64) * 180.0;
                // Regel 3d: Port-/Mittelachsen-Sperrzone strikt vermeiden, sofern geometrisch möglich
                let hits_port_zone = obs
                    .port_xs
                    .iter()
                    .any(|&px| (x - px).abs() < CARD_PORT_EXCLUSION_PX);
                if hits_port_zone {
                    penalty += 900.0;
                }
            }
        }
    }
    Some(penalty)
}

fn count_segment_crossings_and_overlaps(
    p0: [f64; 2],
    p1: [f64; 2],
    placed_segs: &[PlacedSeg],
    seg_grid: &SpatialGrid,
    tmp_ids: &mut Vec<usize>,
    tmp_seen: &mut HashSet<usize>,
) -> (f64, f64) {
    seg_grid.query_aabb(segment_aabb(p0, p1, 4.0), tmp_ids, tmp_seen);
    let dax = p1[0] - p0[0];
    let day = p1[1] - p0[1];
    let len_a = dax.hypot(day);
    if len_a < 1e-4 {
        return (0.0, 0.0);
    }
    let mut hits = 0.0f64;
    let mut overlaps = 0.0f64;
    let a_horiz = day.abs() < 0.5 && dax.abs() >= 1.0;
    let a_vert = dax.abs() < 0.5 && day.abs() >= 1.0;
    for &sid in tmp_ids.iter() {
        let ps = &placed_segs[sid];
        let dbx = ps.b[0] - ps.a[0];
        let dby = ps.b[1] - ps.a[1];
        let len_b = dbx.hypot(dby);
        if len_b < 1e-4 {
            continue;
        }
        let denom = dax * dby - day * dbx;
        if (denom / (len_a * len_b)).abs() < 0.12 {
            // Kollineare / parallele Überlagerung erkennen (verhindert Linien-Stapelung im A*)
            if a_horiz && dby.abs() < 0.5 && (p0[1] - ps.a[1]).abs() < 2.5 {
                let ov = p0[0].max(p1[0]).min(ps.a[0].max(ps.b[0]))
                    - p0[0].min(p1[0]).max(ps.a[0].min(ps.b[0]));
                if ov > 2.0 {
                    overlaps += 1.0;
                }
            } else if a_vert && dbx.abs() < 0.5 && (p0[0] - ps.a[0]).abs() < 2.5 {
                let ov = p0[1].max(p1[1]).min(ps.a[1].max(ps.b[1]))
                    - p0[1].min(p1[1]).max(ps.a[1].min(ps.b[1]));
                if ov > 2.0 {
                    overlaps += 1.0;
                }
            }
            continue;
        }
        let rx = ps.a[0] - p0[0];
        let ry = ps.a[1] - p0[1];
        let t = (rx * dby - ry * dbx) / denom;
        let u = (rx * day - ry * dax) / denom;
        if (0.005..=0.995).contains(&u) {
            if (0.005..=0.995).contains(&t) {
                hits += 1.0;
            } else if (-1e-4..=1.0 + 1e-4).contains(&t) {
                // Hanan-Grid-Vertex liegt exakt auf einer fremden Kante -> 0.5 je anstoßender Gitterkante
                hits += 0.5;
            }
        }
    }
    (hits, overlaps)
}

fn simplify_polyline(pts: &mut Vec<[f64; 2]>, pinned_indices: &HashSet<usize>) {
    if pts.len() <= 2 {
        return;
    }
    let mut kept: Vec<[f64; 2]> = Vec::with_capacity(pts.len());
    kept.push(pts[0]);
    for i in 1..(pts.len() - 1) {
        if pinned_indices.contains(&i) {
            kept.push(pts[i]);
            continue;
        }
        let a = *kept.last().unwrap();
        let b = pts[i];
        let c = pts[i + 1];
        let ab = [b[0] - a[0], b[1] - a[1]];
        let bc = [c[0] - b[0], c[1] - b[1]];
        let lab = ab[0].hypot(ab[1]);
        let lbc = bc[0].hypot(bc[1]);
        if lab < 0.5 {
            continue;
        }
        if lbc > 1e-4 {
            let same_x = ab[0].abs() < 0.5 && bc[0].abs() < 0.5;
            let same_y = ab[1].abs() < 0.5 && bc[1].abs() < 0.5;
            if same_x || same_y {
                continue;
            }
        }
        kept.push(b);
    }
    kept.push(*pts.last().unwrap());
    *pts = kept;
}

#[allow(clippy::too_many_arguments)]
fn route_single_segment_astar(
    start: [f64; 2],
    goal: [f64; 2],
    _orthogonal_pref: bool,
    preferred_lane_y: Option<f64>,
    manual_lane_locked: bool,
    port_clearance: f64,
    corridor: CorridorBounds,
    line_spacing: f64,
    obstacles: &[ObstacleInfo],
    obstacle_grid: &SpatialGrid,
    ignored: &HashSet<String>,
    placed_segs: &[PlacedSeg],
    placed_grid: &SpatialGrid,
    card_pass_counts: &[usize],
    crossing_penalty: f64,
    turn_penalty: f64,
) -> Vec<[f64; 2]> {
    if dist2(start, goal) < 1.5 {
        return vec![start, goal];
    }

    let mut tmp_obs = Vec::new();
    let mut seen_obs = HashSet::new();
    let mut tmp_seg = Vec::new();
    let mut seen_seg = HashSet::new();

    // 1. Orthogonale Fast-Paths (direkte Achse oder VCG-Spur-Z-Pfad) strikt innerhalb des Korridors
    //    ohne Hindernis-Kollision, ohne Knick in Kachel-Sperrzone, ohne Kreuzungen & Überlagerungen
    let direct_box = segment_aabb(start, goal, 160.0);
    obstacle_grid.query_aabb(direct_box, &mut tmp_obs, &mut seen_obs);

    // Manuell vom Nutzer gewählte horizontale Linienhöhe (lane_offset_delta / manual_lane_y)
    // bzw. achsenparalleler manueller Wegpunkt-Abschnitt: direkt knickfrei übernehmen!
    if manual_lane_locked {
        if (start[0] - goal[0]).abs() < 0.5 {
            if evaluate_vertical_segment_behind_cards(
                start,
                goal,
                obstacles,
                &tmp_obs,
                ignored,
                card_pass_counts,
            )
            .is_some()
            {
                return vec![start, goal];
            }
        } else if (start[1] - goal[1]).abs() < 0.5 {
            if !segment_hits_any_obstacle_info(start, goal, obstacles, &tmp_obs, ignored) {
                return vec![start, goal];
            }
        } else if let Some(pref_y) = preferred_lane_y {
            let cy = pref_y.clamp(corridor.min_y, corridor.max_y);
            let cand = vec![start, [start[0], cy], [goal[0], cy], goal];
            let corners_ok = !vertex_in_turn_forbidden_zone(cand[1], obstacles, &tmp_obs, ignored)
                && !vertex_in_turn_forbidden_zone(cand[2], obstacles, &tmp_obs, ignored);
            let horiz_ok = !segment_hits_any_obstacle_info(cand[1], cand[2], obstacles, &tmp_obs, ignored);
            let vert_ok = evaluate_vertical_segment_behind_cards(
                cand[0],
                cand[1],
                obstacles,
                &tmp_obs,
                ignored,
                card_pass_counts,
            )
            .is_some()
                && evaluate_vertical_segment_behind_cards(
                    cand[2],
                    cand[3],
                    obstacles,
                    &tmp_obs,
                    ignored,
                    card_pass_counts,
                )
                .is_some();
            if corners_ok && horiz_ok && vert_ok {
                return cand;
            }
        }
    }

    let mid_y = ((start[1] + goal[1]) * 0.5).clamp(corridor.min_y, corridor.max_y);
    let fast_candidates: Vec<Vec<[f64; 2]>> =
        if (start[0] - goal[0]).abs() < 0.5 || (start[1] - goal[1]).abs() < 0.5 {
            vec![vec![start, goal]]
        } else {
            let mut cands = Vec::with_capacity(2);
            if let Some(pref_y) = preferred_lane_y {
                let cy = pref_y.clamp(corridor.min_y, corridor.max_y);
                cands.push(vec![start, [start[0], cy], [goal[0], cy], goal]);
            }
            if preferred_lane_y.is_none_or(|py| (py - mid_y).abs() > 1.0) {
                cands.push(vec![start, [start[0], mid_y], [goal[0], mid_y], goal]);
            }
            cands
        };

    for cand in &fast_candidates {
        let mut blocked = false;
        let mut cr_sum = 0.0f64;
        let mut ov_sum = 0.0f64;
        // Innere Knickpunkte dürfen nicht in der Kachel-Sperrzone liegen
        for pt in cand.iter().skip(1).take(cand.len().saturating_sub(2)) {
            if vertex_in_turn_forbidden_zone(*pt, obstacles, &tmp_obs, ignored) {
                blocked = true;
                break;
            }
        }
        if blocked {
            continue;
        }
        for w in cand.windows(2) {
            if segment_hits_any_obstacle_info(w[0], w[1], obstacles, &tmp_obs, ignored) {
                blocked = true;
                break;
            }
            let (cr, ov) = count_segment_crossings_and_overlaps(
                w[0],
                w[1],
                placed_segs,
                placed_grid,
                &mut tmp_seg,
                &mut seen_seg,
            );
            cr_sum += cr;
            ov_sum += ov;
        }
        if !blocked && cr_sum < 0.01 && ov_sum < 0.01 {
            return cand.clone();
        }
    }

    // 2. Korridor-Hindernisse sammeln (strikt innerhalb/überlappend zum erlaubten Korridor)
    let corridor_box = [
        corridor.min_x - 24.0,
        corridor.min_y - 24.0,
        corridor.max_x + 24.0,
        corridor.max_y + 24.0,
    ];
    obstacle_grid.query_aabb(corridor_box, &mut tmp_obs, &mut seen_obs);

    let mut sorted_obs: Vec<(usize, f64)> = tmp_obs
        .iter()
        .copied()
        .filter(|&oid| !ignored.contains(&obstacles[oid].id))
        .map(|oid| {
            let c = obstacles[oid].obb.center;
            let d = dist2(c, [(start[0] + goal[0]) * 0.5, (start[1] + goal[1]) * 0.5]);
            (oid, d)
        })
        .collect();
    sorted_obs.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    sorted_obs.truncate(20);
    let corridor_obs_ids: Vec<usize> = sorted_obs.iter().map(|&(oid, _)| oid).collect();

    // 3. Strikt orthogonales Hanan-Grid INNERHALB der erlaubten Korridorgrenzen aufbauen
    //    (Regel 2b/2c: keinerlei Außen-Gitterlinien oberhalb, unterhalb oder seitlich des Korridors!)
    let mut xs: Vec<f64> = Vec::with_capacity(corridor_obs_ids.len() * 4 + 20);
    let mut ys: Vec<f64> = Vec::with_capacity(corridor_obs_ids.len() * 4 + 24);

    let min_sg_y = start[1].min(goal[1]).clamp(corridor.min_y, corridor.max_y);
    let max_sg_y = start[1].max(goal[1]).clamp(corridor.min_y, corridor.max_y);
    let track_step = line_spacing.clamp(4.0, 24.0);
    let corr_h = corridor.max_y - corridor.min_y;
    let has_port_clear_band = corr_h >= port_clearance * 2.0 + 14.0;
    let safe_y_lo = if has_port_clear_band {
        corridor.min_y + port_clearance
    } else {
        min_sg_y
    };
    let safe_y_hi = if has_port_clear_band {
        corridor.max_y - port_clearance
    } else {
        max_sg_y
    };

    let push_x_in_corridor = |xs: &mut Vec<f64>, val: f64| {
        if val >= corridor.min_x - 0.5 && val <= corridor.max_x + 0.5 {
            xs.push(val.clamp(corridor.min_x, corridor.max_x));
        }
    };
    let push_y_in_corridor = |ys: &mut Vec<f64>, val: f64| {
        if val >= corridor.min_y - 0.5 && val <= corridor.max_y + 0.5 {
            ys.push(val.clamp(corridor.min_y, corridor.max_y));
        }
    };

    xs.push(start[0]);
    xs.push(goal[0]);
    push_x_in_corridor(&mut xs, (start[0] + goal[0]) * 0.5);
    ys.push(start[1]);
    ys.push(goal[1]);
    if let Some(pref_y) = preferred_lane_y {
        push_y_in_corridor(&mut ys, pref_y);
    }

    // Mehrspurige Kanal-Linien strikt innerhalb der Port-Freistellungszone für kreuzungsfreies Ausweichen
    let usable_dy = (safe_y_hi - safe_y_lo).max(0.0);
    if usable_dy >= 16.0 {
        for frac in [0.15, 0.32, 0.50, 0.68, 0.85] {
            push_y_in_corridor(&mut ys, safe_y_lo + usable_dy * frac);
        }
    } else {
        push_y_in_corridor(&mut ys, mid_y);
    }

    // Freie Parallelen (±spacing) neben bereits platzierten horizontalen & vertikalen Segmenten im Korridor
    placed_grid.query_aabb(corridor_box, &mut tmp_seg, &mut seen_seg);
    let mut added_h_lanes = 0usize;
    let mut added_v_lanes = 0usize;
    for &sid in &tmp_seg {
        let ps = &placed_segs[sid];
        if added_h_lanes < 10 && (ps.a[1] - ps.b[1]).abs() < 0.5 && (ps.a[0] - ps.b[0]).abs() > 10.0 {
            let sy = ps.a[1];
            if sy > corridor.min_y + 2.0 && sy < corridor.max_y - 2.0 {
                push_y_in_corridor(&mut ys, sy - track_step);
                push_y_in_corridor(&mut ys, sy + track_step);
                added_h_lanes += 1;
            }
        } else if added_v_lanes < 10
            && (ps.a[0] - ps.b[0]).abs() < 0.5
            && (ps.a[1] - ps.b[1]).abs() > 10.0
        {
            let sx = ps.a[0];
            if sx > corridor.min_x + 2.0 && sx < corridor.max_x - 2.0 {
                push_x_in_corridor(&mut xs, sx - track_step);
                push_x_in_corridor(&mut xs, sx + track_step);
                added_v_lanes += 1;
            }
        }
    }

    for &oid in &corridor_obs_ids {
        let obs = &obstacles[oid];
        let ab = obs.obb.world_aabb(4.0);
        push_x_in_corridor(&mut xs, ab[0]);
        push_x_in_corridor(&mut xs, ab[2]);
        push_y_in_corridor(&mut ys, ab[1]);
        push_y_in_corridor(&mut ys, ab[3]);

        if obs.is_card {
            // Regel 2b & 3c: Port-Freistellung (>= 18 px) + gerade Ein-/Austritts-Linien (>= 10 px vor/nach Kachel)
            push_y_in_corridor(&mut ys, obs.raw_aabb[1] - (CARD_VERTICAL_CLEARANCE_PX + 0.5));
            push_y_in_corridor(&mut ys, obs.raw_aabb[3] + (CARD_VERTICAL_CLEARANCE_PX + 0.5));
            push_y_in_corridor(&mut ys, obs.raw_aabb[1] - port_clearance);
            push_y_in_corridor(&mut ys, obs.raw_aabb[3] + port_clearance);

            // Regel 3d: Port-sichere vertikale Durchgangs-Kandidaten abseits der Kachel-Mittelachse/Ports
            let card_w = obs.raw_aabb[2] - obs.raw_aabb[0];
            if card_w >= 44.0 {
                let mut cand_xs = vec![obs.raw_aabb[0] + 16.0, obs.raw_aabb[2] - 16.0];
                let port_offset = CARD_PORT_EXCLUSION_PX + 4.0;
                for &px in &obs.port_xs {
                    cand_xs.push(px - port_offset);
                    cand_xs.push(px + port_offset);
                }
                for cx in cand_xs {
                    if cx >= obs.raw_aabb[0] + 4.0
                        && cx <= obs.raw_aabb[2] - 4.0
                        && !obs
                            .port_xs
                            .iter()
                            .any(|&px| (cx - px).abs() < CARD_PORT_EXCLUSION_PX)
                    {
                        push_x_in_corridor(&mut xs, cx);
                    }
                }
            }
        }
    }

    dedup_sorted_coords(&mut xs, 2.5);
    dedup_sorted_coords(&mut ys, 2.5);

    // Exakte Start- & Zielkoordinaten sicherstellen
    let sx_i = find_nearest_coord_idx(&xs, start[0]);
    let sy_i = find_nearest_coord_idx(&ys, start[1]);
    xs[sx_i] = start[0];
    ys[sy_i] = start[1];
    let gx_i = find_nearest_coord_idx(&xs, goal[0]);
    let gy_i = find_nearest_coord_idx(&ys, goal[1]);
    xs[gx_i] = goal[0];
    ys[gy_i] = goal[1];

    let nx = xs.len();
    let ny = ys.len();
    let start_vid = sy_i * nx + sx_i;
    let goal_vid = gy_i * nx + gx_i;

    if start_vid == goal_vid {
        return orthogonal_z_fallback(start, goal);
    }

    // Vorabberechnung: welche Gitter-Knoten liegen in der 90°-Knick-Verbotszone einer Kachel?
    let mut vertex_turn_forbidden: Vec<bool> = vec![false; nx * ny];
    for yi in 0..ny {
        for xi in 0..nx {
            let vid = yi * nx + xi;
            if vid == start_vid || vid == goal_vid {
                continue;
            }
            vertex_turn_forbidden[vid] = vertex_in_turn_forbidden_zone(
                [xs[xi], ys[yi]],
                obstacles,
                &corridor_obs_ids,
                ignored,
            );
        }
    }

    // 4. Richtungs-Zustandsgraph auf Hanan-Grid (orient: 0 = H, 1 = V, 2 = Start)
    let mut graph: DiGraph<(usize, u8), f64> = DiGraph::with_capacity(nx * ny * 2 + 1, nx * ny * 6);
    let mut node_lookup: HashMap<(usize, u8), NodeIndex> = HashMap::new();
    let start_node = graph.add_node((start_vid, 2u8));
    node_lookup.insert((start_vid, 2u8), start_node);

    let get_or_add =
        |g: &mut DiGraph<(usize, u8), f64>, map: &mut HashMap<(usize, u8), NodeIndex>, v: usize, orient: u8| -> NodeIndex {
            if let Some(&idx) = map.get(&(v, orient)) {
                idx
            } else {
                let idx = g.add_node((v, orient));
                map.insert((v, orient), idx);
                idx
            }
        };

    // Horizontale & vertikale Gitter-Nachbarkanten einfügen (garantiert 90°-Winkel, Port-Freistellung & Regel 3a–e)
    let overlap_penalty = crossing_penalty.max(200.0) * 0.45;
    let mut add_grid_edge = |u: usize, v: usize, p_u: [f64; 2], p_v: [f64; 2], orient: u8| {
        let d = (p_v[0] - p_u[0]).abs() + (p_v[1] - p_u[1]).abs();
        if d < 0.25 {
            return;
        }

        let card_pass_penalty = if orient == 0 {
            // Regel 3a & 3b & 3c: KEINE horizontalen Segmente hinter Kacheln und KEIN Knick < 10 px vor/nach Kachel!
            if vertex_turn_forbidden[u] || vertex_turn_forbidden[v] {
                return;
            }
            if segment_hits_any_obstacle_info(p_u, p_v, obstacles, &corridor_obs_ids, ignored) {
                return;
            }
            // Regel 2b (Port-Freistellung): Horizontale Spuren aus der unmittelbaren parent_stub-Zone
            // (< port_clearance von Kachelkanten / Korridor-Rändern) heraushalten!
            let y = (p_u[1] + p_v[1]) * 0.5;
            let is_locked_y = manual_lane_locked
                && preferred_lane_y.is_some_and(|py| (y - py).abs() < 2.0);
            if !is_locked_y {
                let x_lo = p_u[0].min(p_v[0]);
                let x_hi = p_u[0].max(p_v[0]);
                let in_corr_stub_zone = has_port_clear_band
                    && (y < corridor.min_y + port_clearance - 0.5
                        || y > corridor.max_y - port_clearance + 0.5);
                let near_card_stub_zone = corridor_obs_ids.iter().any(|&oid| {
                    let obs = &obstacles[oid];
                    if !obs.is_card {
                        return false;
                    }
                    let ab = obs.raw_aabb;
                    x_hi > ab[0] - 4.0
                        && x_lo < ab[2] + 4.0
                        && y > ab[1] - port_clearance
                        && y < ab[3] + port_clearance
                });
                if in_corr_stub_zone || near_card_stub_zone {
                    260.0
                } else {
                    0.0
                }
            } else {
                0.0
            }
        } else {
            // Regel 3: vertikale Durchquerung hinter Kacheln mit Soft-Penalty & Port-Sperrzone erlaubt,
            // Subbaum-Container bleiben harte Hindernisse
            match evaluate_vertical_segment_behind_cards(
                p_u,
                p_v,
                obstacles,
                &corridor_obs_ids,
                ignored,
                card_pass_counts,
            ) {
                Some(pen) => pen,
                None => return,
            }
        };

        let (crossings, overlaps) = count_segment_crossings_and_overlaps(
            p_u,
            p_v,
            placed_segs,
            placed_grid,
            &mut tmp_seg,
            &mut seen_seg,
        );
        let base_w =
            d + card_pass_penalty + crossings * crossing_penalty + overlaps * overlap_penalty;

        for (from_v, to_v) in [(u, v), (v, u)] {
            let in_orients: &[u8] = if from_v == start_vid {
                &[2u8, 0u8, 1u8]
            } else if vertex_turn_forbidden[from_v] {
                // In einer Kachel-Sperrzone ist ausschließlich gerades vertikales Weiterlaufen (1 -> 1) zulässig!
                &[1u8]
            } else {
                &[0u8, 1u8]
            };
            let to_node = get_or_add(&mut graph, &mut node_lookup, to_v, orient);
            for &h_in in in_orients {
                if vertex_turn_forbidden[from_v] && (h_in != 1 || orient != 1) {
                    continue;
                }
                let from_node = get_or_add(&mut graph, &mut node_lookup, from_v, h_in);
                let turn_cost = if h_in != 2 && h_in != orient {
                    turn_penalty
                } else {
                    0.0
                };
                graph.add_edge(from_node, to_node, base_w + turn_cost);
            }
        }
    };

    for yi in 0..ny {
        for xi in 0..nx {
            let u = yi * nx + xi;
            let p_u = [xs[xi], ys[yi]];
            if xi + 1 < nx {
                let v = yi * nx + (xi + 1);
                add_grid_edge(u, v, p_u, [xs[xi + 1], ys[yi]], 0u8);
            }
            if yi + 1 < ny {
                let v = (yi + 1) * nx + xi;
                add_grid_edge(u, v, p_u, [xs[xi], ys[yi + 1]], 1u8);
            }
        }
    }

    let res = astar(
        &graph,
        start_node,
        |n| graph[n].0 == goal_vid,
        |e| *e.weight(),
        |n| {
            let vid = graph[n].0;
            let px = xs[vid % nx];
            let py = ys[vid / nx];
            (px - goal[0]).abs() + (py - goal[1]).abs()
        },
    );

    if let Some((_cost, node_path)) = res {
        let mut path_pts = Vec::with_capacity(node_path.len());
        for ni in node_path {
            let vid = graph[ni].0;
            let pt = [xs[vid % nx], ys[vid / nx]];
            if path_pts.last().is_none_or(|&prev: &[f64; 2]| dist2(prev, pt) > 0.25) {
                path_pts.push(pt);
            }
        }
        if path_pts.len() >= 2 {
            // Exakte Start- & Zielkoordinaten sichern (bei minimalem Snapping)
            path_pts[0] = start;
            let last_i = path_pts.len() - 1;
            path_pts[last_i] = goal;
            return path_pts;
        }
    }

    // Fallback: garantiert 90°-Z-Pfad (niemals diagonal!)
    orthogonal_z_fallback(start, goal)
}

// ============================================================================
// Verallgemeinerte 2D-Brückenerkennung (auch für schräge Segmente) & SVG-Pfadbau
// ============================================================================

fn build_svg_from_polyline_with_bridges(
    pts: &[f64], // ungenutzt, nur Signatur-Hinweis vermieden
    _unused: (),
) -> String {
    let _ = pts;
    String::new()
}

#[allow(clippy::too_many_arguments)]
fn render_polyline_with_bridges(
    pts: &[[f64; 2]],
    edge_idx: usize,
    all_placed: &[PlacedSeg],
    seg_grid: &SpatialGrid,
    obstacles: &[ObstacleInfo],
    obstacle_grid: &SpatialGrid,
    _ignored: &HashSet<String>,
    enable_bridges: bool,
    bridge_style: &str,
    bridge_radius: f64,
    routing_style: &str,
) -> (String, Vec<RoutedBridgeArcDto>, usize) {
    let _ = build_svg_from_polyline_with_bridges;
    if pts.len() < 2 {
        return (String::new(), Vec::new(), 0);
    }

    let mut bridges: Vec<RoutedBridgeArcDto> = Vec::new();
    let mut crossing_count = 0usize;
    let mut tmp_ids = Vec::new();
    let mut tmp_seen = HashSet::new();
    let mut tmp_obs = Vec::new();
    let mut seen_obs = HashSet::new();
    let min_corner_clear = bridge_radius + 4.0;
    let card_edge_clear = bridge_radius + 4.0;

    // Regel 1c: Einheitliche Druck-Konvention — bei 90°-Kreuzung zeichnet STETS die horizontale Linie die Brücke!
    let seg_count = pts.len() - 1;
    let mut seg_crossings: Vec<Vec<(f64, [f64; 2])>> = vec![Vec::new(); seg_count];

    for si in 0..seg_count {
        let a = pts[si];
        let b = pts[si + 1];
        let seg_len = dist2(a, b);
        if seg_len < 1e-4 {
            continue;
        }
        let a_horiz = (a[1] - b[1]).abs() < 0.5 && (a[0] - b[0]).abs() > 1.0;
        let a_vert = (a[0] - b[0]).abs() < 0.5 && (a[1] - b[1]).abs() > 1.0;

        seg_grid.query_aabb(segment_aabb(a, b, 4.0), &mut tmp_ids, &mut tmp_seen);
        for &other_id in &tmp_ids {
            let os = &all_placed[other_id];
            if os.edge_idx == edge_idx {
                continue;
            }
            let b_horiz = (os.a[1] - os.b[1]).abs() < 0.5 && (os.a[0] - os.b[0]).abs() > 1.0;
            let b_vert = (os.a[0] - os.b[0]).abs() < 0.5 && (os.a[1] - os.b[1]).abs() > 1.0;

            let owns_bridge = if a_horiz && b_vert {
                true
            } else if a_vert && b_horiz {
                false
            } else {
                os.edge_idx < edge_idx
            };
            if !owns_bridge {
                continue;
            }

            if let Some((t, u, ix, iy)) = segment_intersection_param(a, b, os.a, os.b) {
                let d_end_a = t * seg_len;
                let d_end_b = (1.0 - t) * seg_len;
                let other_len = dist2(os.a, os.b);
                let d_other_0 = u * other_len;
                let d_other_1 = (1.0 - u) * other_len;

                // Reale Kreuzungen zuverlässig erfassen (parent_stub ist verschmolzen -> keine 18px-Totzone!)
                if d_end_a > bridge_radius + 2.5
                    && d_end_b > bridge_radius + 2.5
                    && d_other_0 > 3.0
                    && d_other_1 > 3.0
                {
                    crossing_count += 1;
                    if enable_bridges && d_end_a >= min_corner_clear && d_end_b >= min_corner_clear
                    {
                        // Keine Brücke direkt auf einer Kachelkante (< bridge_radius + 4 px Abstand)
                        obstacle_grid.query_aabb(
                            [
                                ix - card_edge_clear,
                                iy - card_edge_clear,
                                ix + card_edge_clear,
                                iy + card_edge_clear,
                            ],
                            &mut tmp_obs,
                            &mut seen_obs,
                        );
                        let too_close_to_card = tmp_obs.iter().any(|&oid| {
                            let obs = &obstacles[oid];
                            if !obs.is_card {
                                return false;
                            }
                            let ab = obs.raw_aabb;
                            ix >= ab[0] - card_edge_clear
                                && ix <= ab[2] + card_edge_clear
                                && iy >= ab[1] - card_edge_clear
                                && iy <= ab[3] + card_edge_clear
                        });
                        if !too_close_to_card {
                            seg_crossings[si].push((t, [ix, iy]));
                        }
                    }
                }
            }
        }
        if enable_bridges && !seg_crossings[si].is_empty() {
            seg_crossings[si]
                .sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
            // Zu nah beieinander liegende Kreuzungen zusammenfassen
            let mut dedup: Vec<(f64, [f64; 2])> = Vec::new();
            for item in &seg_crossings[si] {
                if dedup
                    .last()
                    .is_none_or(|prev| dist2(prev.1, item.1) >= bridge_radius * 2.4)
                {
                    dedup.push(*item);
                }
            }
            seg_crossings[si] = dedup;
        }
    }

    let _has_any_bridge = bridges_exist(&seg_crossings);
    let _ = routing_style;
    let mut path = format!("M {:.1} {:.1}", pts[0][0], pts[0][1]);

    for si in 0..seg_count {
        let a = pts[si];
        let b = pts[si + 1];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let seg_len = dx.hypot(dy);
        if seg_len < 1e-4 {
            continue;
        }
        let ux = dx / seg_len;
        let uy = dy / seg_len;

        if seg_crossings[si].is_empty() {
            path.push_str(&format!(" L {:.1} {:.1}", b[0], b[1]));
            continue;
        }

        let angle_deg = uy.atan2(ux).to_degrees();
        let orientation = if uy.abs() < 0.15 {
            "horizontal"
        } else if ux.abs() < 0.15 {
            "vertical"
        } else {
            "oblique"
        };

        // Konsistente Bogenrichtung unabhängig von Segmentrichtung (links->rechts bzw. oben->unten wölbend)
        let sweep_flag = if ux.abs() >= uy.abs() {
            if ux >= 0.0 { 1 } else { 0 }
        } else if uy >= 0.0 {
            1
        } else {
            0
        };

        for &(_t, [ix, iy]) in &seg_crossings[si] {
            let bx0 = ix - ux * bridge_radius;
            let by0 = iy - uy * bridge_radius;
            let bx1 = ix + ux * bridge_radius;
            let by1 = iy + uy * bridge_radius;
            if bridge_style == "gap" {
                path.push_str(&format!(
                    " L {:.1} {:.1} M {:.1} {:.1}",
                    bx0, by0, bx1, by1
                ));
            } else {
                path.push_str(&format!(
                    " L {:.1} {:.1} A {:.1} {:.1} 0 0 {} {:.1} {:.1}",
                    bx0, by0, bridge_radius, bridge_radius, sweep_flag, bx1, by1
                ));
            }
            bridges.push(RoutedBridgeArcDto {
                cx: ix,
                cy: iy,
                radius: bridge_radius,
                orientation: orientation.to_string(),
                sweep_up: sweep_flag == 1,
                angle_deg,
                style: bridge_style.to_string(),
            });
        }
        path.push_str(&format!(" L {:.1} {:.1}", b[0], b[1]));
    }

    (path, bridges, crossing_count)
}

fn bridges_exist(v: &[Vec<(f64, [f64; 2])>]) -> bool {
    v.iter().any(|x| !x.is_empty())
}

// ============================================================================
// VCG/HCG-Spurzuweisung (Brückenminimierung + 0 Überlagerungen + Intervall-Packing)
// ============================================================================

fn point_near_custom_wp(pt: [f64; 2], wps: &[[f64; 2]]) -> bool {
    wps.iter()
        .any(|wp| (pt[0] - wp[0]).abs() < 1.5 && (pt[1] - wp[1]).abs() < 1.5)
}

#[derive(Clone, Copy)]
struct ConstrainedTrackItem {
    span_min: f64,
    span_max: f64,
    /// Endpunkt A auf der Spann-Achse + Richtung des angrenzenden senkrechten Segments (-1 = kleiner, +1 = größer)
    end_a_pos: f64,
    end_a_dir: i8,
    /// Endpunkt B auf der Spann-Achse + Richtung des angrenzenden senkrechten Segments (-1 = kleiner, +1 = größer)
    end_b_pos: f64,
    end_b_dir: i8,
    tie_key: usize,
}

/// Lösen des Vertical/Horizontal Constraint Graphs (VCG/HCG) via Kahn-Toposort + Intervall-Packing:
/// - Minimiert Brücken (0 Brücken bei azyklischem Präzedenzgraph)
/// - Verhindert Überlagerungen paralleler Segmente
/// - Wiederverwendet dieselbe Spurhöhe für disjunkte Intervalle
/// Rückgabe: (Spur-Index je Item, Anzahl belegter Spuren). Kleinerer Spur-Index = kleinere Zielkoordinate (Y bzw. X).
fn assign_vcg_tracks(items: &[ConstrainedTrackItem], interval_pad: f64) -> (Vec<usize>, usize) {
    let n = items.len();
    if n == 0 {
        return (Vec::new(), 0);
    }
    if n == 1 {
        return (vec![0], 1);
    }

    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut indeg: Vec<usize> = vec![0; n];

    let spans_overlap = |a: &ConstrainedTrackItem, b: &ConstrainedTrackItem| -> bool {
        a.span_min - interval_pad < b.span_max && a.span_max + interval_pad > b.span_min
    };

    let add_edge = |u: usize, v: usize, adj: &mut [Vec<usize>], indeg: &mut [usize]| {
        if u != v && !adj[u].contains(&v) {
            adj[u].push(v);
            indeg[v] += 1;
        }
    };

    // Präzedenzregeln: u -> v bedeutet "u muss kleinere Y/X-Koordinate als v haben (track[u] < track[v])"
    for i in 0..n {
        let ei = &items[i];
        for j in 0..n {
            if i == j {
                continue;
            }
            let ej = &items[j];
            if !spans_overlap(ei, ej) {
                continue;
            }
            for (end_pos, end_dir) in [(ej.end_a_pos, ej.end_a_dir), (ej.end_b_pos, ej.end_b_dir)] {
                if end_pos > ei.span_min + 2.0 && end_pos < ei.span_max - 2.0 {
                    if end_dir < 0 {
                        // Angrenzendes Segment von j läuft zu kleineren Koordinaten -> j muss vor i liegen (j -> i)
                        add_edge(j, i, &mut adj, &mut indeg);
                    } else if end_dir > 0 {
                        // Angrenzendes Segment von j läuft zu größeren Koordinaten -> i muss vor j liegen (i -> j)
                        add_edge(i, j, &mut adj, &mut indeg);
                    }
                }
            }
        }
    }

    // Kahn-Toposort (bei echtem Zyklus: kürzestes Intervall zuerst aufbrechen)
    let mut remaining: Vec<bool> = vec![true; n];
    let mut remaining_count = n;
    let mut topo_order: Vec<usize> = Vec::with_capacity(n);

    while remaining_count > 0 {
        let mut best_zero: Option<usize> = None;
        for idx in 0..n {
            if remaining[idx] && indeg[idx] == 0 {
                let replace = match best_zero {
                    None => true,
                    Some(cur) => {
                        items[idx].span_min < items[cur].span_min - 1e-6
                            || ((items[idx].span_min - items[cur].span_min).abs() <= 1e-6
                                && items[idx].tie_key < items[cur].tie_key)
                    }
                };
                if replace {
                    best_zero = Some(idx);
                }
            }
        }

        let pick = if let Some(z) = best_zero {
            z
        } else {
            // Zyklus: Knoten mit kleinster Intervallbreite zuerst
            let mut best_cyc = 0usize;
            let mut best_w = f64::INFINITY;
            for idx in 0..n {
                if !remaining[idx] {
                    continue;
                }
                let w = (items[idx].span_max - items[idx].span_min).abs();
                if w < best_w - 1e-6
                    || ((w - best_w).abs() <= 1e-6 && items[idx].tie_key < items[best_cyc].tie_key)
                {
                    best_w = w;
                    best_cyc = idx;
                }
            }
            best_cyc
        };

        remaining[pick] = false;
        remaining_count -= 1;
        topo_order.push(pick);
        for &nxt in &adj[pick] {
            indeg[nxt] = indeg[nxt].saturating_sub(1);
        }
    }

    // Präzedenz-respektierendes Intervall-Packing: disjunkte Intervalle teilen sich dieselbe Spur!
    let mut assigned: Vec<Option<usize>> = vec![None; n];
    let mut tracks: Vec<Vec<(f64, f64)>> = Vec::new();

    for &idx in &topo_order {
        let mut min_track = 0usize;
        for pred in 0..n {
            if let Some(pt) = assigned[pred] {
                if adj[pred].contains(&idx) && pt + 1 > min_track {
                    min_track = pt + 1;
                }
            }
        }

        let ei = &items[idx];
        let mut t = min_track;
        loop {
            while tracks.len() <= t {
                tracks.push(Vec::new());
            }
            let conflict = tracks[t].iter().any(|&(a, b)| {
                ei.span_min - interval_pad < b && ei.span_max + interval_pad > a
            });
            if !conflict {
                tracks[t].push((ei.span_min, ei.span_max));
                assigned[idx] = Some(t);
                break;
            }
            t += 1;
        }
    }

    let out: Vec<usize> = assigned.into_iter().map(|v| v.unwrap_or(0)).collect();
    let track_count = tracks.iter().filter(|tr| !tr.is_empty()).count().max(1);
    (out, track_count)
}

/// Berechnet vorab brückenminimierende Kanal-Zielhöhen (VCG) für Kanten im selben horizontalen Korridor.
/// Bei mehrstufigen teleskopierten Kanten, deren Korridor-Mitte auf einer Zwischenebene liegt, wird
/// automatisch der hindernisfreie zielnahe Horizontalkanal gewählt.
fn compute_vcg_preferred_lanes(
    edges: &[GlobalEdgeInputDto],
    sorted_ports: &[AssignedLegPorts],
    bus_entries: &[[f64; 2]],
    corridors: &[CorridorBounds],
    obstacles: &[ObstacleInfo],
    obstacle_grid: &SpatialGrid,
    line_spacing: f64,
    port_clearance: f64,
) -> Vec<Option<f64>> {
    let spacing = line_spacing.clamp(4.0, 24.0);
    let mut preferred: Vec<Option<f64>> = vec![None; edges.len()];
    let mut tmp_obs = Vec::new();
    let mut seen_obs = HashSet::new();

    struct ChanEdge {
        edge_idx: usize,
        p_stub: [f64; 2],
        bus: [f64; 2],
        y_min: f64,
        y_max: f64,
        mid_y: f64,
    }

    let mut cands: Vec<ChanEdge> = Vec::new();
    for i in 0..edges.len() {
        if !edges[i].custom_waypoints.is_empty() || sorted_ports[i].target_ports.is_empty() {
            continue;
        }
        let p = sorted_ports[i].parent_stub;
        let b = bus_entries[i];
        let corr = corridors[i];
        let mut y_min = p[1].min(b[1]);
        let mut y_max = p[1].max(b[1]);
        // Port-Freistellung: Horizontale Spuren außerhalb der unmittelbaren parent_stub-Zone halten
        if corr.max_y - corr.min_y >= port_clearance * 2.0 + 12.0 {
            let safe_lo = corr.min_y + port_clearance;
            let safe_hi = corr.max_y - port_clearance;
            if safe_hi > safe_lo + 4.0 {
                y_min = y_min.max(safe_lo);
                y_max = y_max.min(safe_hi);
            }
        }
        if y_max - y_min < 8.0 || (p[0] - b[0]).abs() < 1.0 {
            continue;
        }
        let mut mid_y = (y_min + y_max) * 0.5;
        // Bei mehrstufigen Kanten (großer vertikaler Korridor): prüfen ob mid_y Kacheln auf Zwischenebenen kreuzt;
        // falls ja, in den zielnahen Kanal nahe `bus_entry` legen!
        if y_max - y_min > 140.0 && !obstacles.is_empty() {
            let mut ig: HashSet<String> = edges[i].ignore_obstacle_ids.iter().cloned().collect();
            ig.insert(edges[i].parent_id.clone());
            for tid in &edges[i].target_ids {
                ig.insert(tid.clone());
            }
            let x_lo = p[0].min(b[0]);
            let x_hi = p[0].max(b[0]);
            obstacle_grid.query_aabb(
                segment_aabb([x_lo, mid_y], [x_hi, mid_y], 16.0),
                &mut tmp_obs,
                &mut seen_obs,
            );
            let mid_blocked = segment_hits_any_obstacle_info(
                [x_lo, mid_y],
                [x_hi, mid_y],
                obstacles,
                &tmp_obs,
                &ig,
            );
            if mid_blocked {
                let target_near = if (b[1] - y_min).abs() < (y_max - b[1]).abs() {
                    (y_min + port_clearance.min(18.0)).clamp(y_min + 2.0, y_max - 2.0)
                } else {
                    (y_max - port_clearance.min(18.0)).clamp(y_min + 2.0, y_max - 2.0)
                };
                y_min = (target_near - 18.0).max(y_min);
                y_max = (target_near + 18.0).min(y_max);
                mid_y = target_near;
            }
        }
        cands.push(ChanEdge {
            edge_idx: i,
            p_stub: p,
            bus: b,
            y_min,
            y_max,
            mid_y,
        });
    }

    cands.sort_by(|a, b| {
        a.mid_y
            .partial_cmp(&b.mid_y)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.edge_idx.cmp(&b.edge_idx))
    });

    // Kanten im selben horizontalen Generationen-/Sub-Zeilen-Kanal zusammenfassen
    let mut i = 0usize;
    while i < cands.len() {
        let mut j = i + 1;
        let mut group_y_min = cands[i].y_min;
        let mut group_y_max = cands[i].y_max;
        let anchor_mid = cands[i].mid_y;

        while j < cands.len() {
            let nxt = &cands[j];
            let overlap_y = group_y_max.min(nxt.y_max) - group_y_min.max(nxt.y_min);
            if (nxt.mid_y - anchor_mid).abs() <= 44.0 && overlap_y >= 12.0 {
                group_y_min = group_y_min.max(nxt.y_min);
                group_y_max = group_y_max.min(nxt.y_max);
                j += 1;
            } else {
                break;
            }
        }

        let slice = &cands[i..j];
        if slice.len() == 1 {
            preferred[slice[0].edge_idx] = Some(slice[0].mid_y);
        } else {
            let vcg_items: Vec<ConstrainedTrackItem> = slice
                .iter()
                .map(|ce| {
                    let dir_p = if ce.p_stub[1] < ce.mid_y { -1 } else { 1 };
                    let dir_b = if ce.bus[1] < ce.mid_y { -1 } else { 1 };
                    ConstrainedTrackItem {
                        span_min: ce.p_stub[0].min(ce.bus[0]),
                        span_max: ce.p_stub[0].max(ce.bus[0]),
                        end_a_pos: ce.p_stub[0],
                        end_a_dir: dir_p,
                        end_b_pos: ce.bus[0],
                        end_b_dir: dir_b,
                        tie_key: ce.edge_idx,
                    }
                })
                .collect();

            let (assigned, num_tracks) = assign_vcg_tracks(&vcg_items, 4.0);
            let corr_span = (group_y_max - group_y_min).max(8.0);
            let safe_margin = 4.0f64.min(corr_span * 0.15);
            let usable_span = (corr_span - safe_margin * 2.0).max(4.0);
            let step = if num_tracks <= 1 {
                0.0
            } else {
                spacing.min(usable_span / (num_tracks - 1) as f64).max(3.0)
            };
            let center_y = (group_y_min + group_y_max) * 0.5;
            let center_off = (num_tracks.saturating_sub(1)) as f64 * 0.5;

            for (ce, &track) in slice.iter().zip(assigned.iter()) {
                let ny = center_y + (track as f64 - center_off) * step;
                let clamped = ny.clamp(ce.y_min + 2.0, ce.y_max - 2.0);
                preferred[ce.edge_idx] = Some(clamped);
            }
        }
        i = j;
    }

    preferred
}

/// Post-Processing-Treppenglättung (Regel 2):
/// Fasst aufeinanderfolgende horizontale (oder vertikale) Teilsegmente derselben Kante mit einem
/// Mini-Versprung `< MIN_JOG_PX` (18 px) auf eine durchgehende Höhe/Spalte zusammen, sofern
/// dies kollisions-, knickzonen-, überlagerungs- und mehrkreuzungsfrei möglich ist.
fn flatten_mini_staircase_jogs(
    pts: &mut Vec<[f64; 2]>,
    pinned_indices: &HashSet<usize>,
    custom_waypoints: &[[f64; 2]],
    corridor: CorridorBounds,
    port_clearance: f64,
    obstacles: &[ObstacleInfo],
    obstacle_grid: &SpatialGrid,
    ignored: &HashSet<String>,
    placed_segs: &[PlacedSeg],
    placed_grid: &SpatialGrid,
) {
    let mut tmp_obs = Vec::new();
    let mut seen_obs = HashSet::new();
    let mut tmp_seg = Vec::new();
    let mut seen_seg = HashSet::new();
    let corr_h = corridor.max_y - corridor.min_y;
    let pref_lo = if corr_h >= port_clearance * 2.0 + 12.0 {
        corridor.min_y + port_clearance
    } else {
        corridor.min_y + 4.0
    };
    let pref_hi = if corr_h >= port_clearance * 2.0 + 12.0 {
        corridor.max_y - port_clearance
    } else {
        corridor.max_y - 4.0
    };

    let count_chain_cr_ov = |chain: &[[f64; 2]],
                             tmp_s: &mut Vec<usize>,
                             seen_s: &mut HashSet<usize>|
     -> (f64, f64) {
        let mut cr_sum = 0.0;
        let mut ov_sum = 0.0;
        for w in chain.windows(2) {
            let (c, o) = count_segment_crossings_and_overlaps(
                w[0],
                w[1],
                placed_segs,
                placed_grid,
                tmp_s,
                seen_s,
            );
            cr_sum += c;
            ov_sum += o;
        }
        (cr_sum, ov_sum)
    };

    for _pass in 0..8 {
        if pts.len() < 5 {
            break;
        }
        let mut changed = false;

        let mut i = 1usize;
        while i + 2 < pts.len() {
            let p_a = pts[i - 1];
            let p_b = pts[i];
            let p_c = pts[i + 1];
            let p_d = pts[i + 2];

            if point_near_custom_wp(p_b, custom_waypoints)
                || point_near_custom_wp(p_c, custom_waypoints)
            {
                i += 1;
                continue;
            }

            // Fall 1: H -> kurzer V (< MIN_JOG_PX) -> H
            let h1 = (p_a[1] - p_b[1]).abs() < 0.5 && (p_a[0] - p_b[0]).abs() > 1.0;
            let v_mid = (p_b[0] - p_c[0]).abs() < 0.5
                && (p_b[1] - p_c[1]).abs() > 0.5
                && (p_b[1] - p_c[1]).abs() < MIN_JOG_PX;
            let h2 = (p_c[1] - p_d[1]).abs() < 0.5 && (p_c[0] - p_d[0]).abs() > 1.0;

            if h1 && v_mid && h2 {
                let y1 = p_a[1];
                let y2 = p_c[1];
                let can_move_a = i >= 2
                    && !point_near_custom_wp(p_a, custom_waypoints)
                    && (pts[i - 2][0] - p_a[0]).abs() < 0.5;
                let can_move_d = i + 3 < pts.len()
                    && !point_near_custom_wp(p_d, custom_waypoints)
                    && (p_d[0] - pts[i + 3][0]).abs() < 0.5;

                // Kandidaten-Höhen sortiert: bevorzugt Höhe innerhalb der Port-Freistellungszone
                let mut candidates: Vec<f64> = Vec::with_capacity(2);
                let in_pref = |y: f64| y >= pref_lo - 0.5 && y <= pref_hi + 0.5;
                if in_pref(y1) && !in_pref(y2) {
                    if can_move_d {
                        candidates.push(y1);
                    }
                    if can_move_a {
                        candidates.push(y2);
                    }
                } else {
                    if can_move_a {
                        candidates.push(y2);
                    }
                    if can_move_d {
                        candidates.push(y1);
                    }
                }

                let orig_slice = &pts[(i - 1)..=(i + 2)];
                let (orig_cr, orig_ov) = count_chain_cr_ov(orig_slice, &mut tmp_seg, &mut seen_seg);

                let mut chosen_y: Option<f64> = None;
                for cand_y in candidates {
                    if cand_y < corridor.min_y + 2.0 || cand_y > corridor.max_y - 2.0 {
                        continue;
                    }
                    let na = [p_a[0], cand_y];
                    let nd = [p_d[0], cand_y];

                    // Horizontales zusammengeführtes Segment darf kein Hindernis / keine Knickzone treffen
                    obstacle_grid.query_aabb(
                        segment_aabb(na, nd, CARD_VERTICAL_CLEARANCE_PX + 8.0),
                        &mut tmp_obs,
                        &mut seen_obs,
                    );
                    let mut safe = !vertex_in_turn_forbidden_zone(na, obstacles, &tmp_obs, ignored)
                        && !vertex_in_turn_forbidden_zone(nd, obstacles, &tmp_obs, ignored);
                    if safe {
                        for &oid in &tmp_obs {
                            let obs = &obstacles[oid];
                            if !ignored.contains(&obs.id) && obs.obb.intersects_segment(na, nd) {
                                safe = false;
                                break;
                            }
                        }
                    }
                    if !safe {
                        continue;
                    }

                    // Verlängerte/verkürzte angrenzende Vertikale auf harte Hindernisse prüfen
                    if (cand_y - y1).abs() > 0.5 && i >= 2 {
                        let prev_v = pts[i - 2];
                        obstacle_grid.query_aabb(
                            segment_aabb(prev_v, na, 4.0),
                            &mut tmp_obs,
                            &mut seen_obs,
                        );
                        for &oid in &tmp_obs {
                            let obs = &obstacles[oid];
                            if !obs.is_card
                                && !ignored.contains(&obs.id)
                                && obs.obb.intersects_segment(prev_v, na)
                            {
                                safe = false;
                                break;
                            }
                        }
                    }
                    if safe && (cand_y - y2).abs() > 0.5 && i + 3 < pts.len() {
                        let next_v = pts[i + 3];
                        obstacle_grid.query_aabb(
                            segment_aabb(nd, next_v, 4.0),
                            &mut tmp_obs,
                            &mut seen_obs,
                        );
                        for &oid in &tmp_obs {
                            let obs = &obstacles[oid];
                            if !obs.is_card
                                && !ignored.contains(&obs.id)
                                && obs.obb.intersects_segment(nd, next_v)
                            {
                                safe = false;
                                break;
                            }
                        }
                    }
                    if !safe {
                        continue;
                    }

                    let (new_cr, new_ov) = count_chain_cr_ov(&[na, nd], &mut tmp_seg, &mut seen_seg);
                    if new_ov <= orig_ov + 0.01 && new_cr <= orig_cr + 0.01 {
                        chosen_y = Some(cand_y);
                        break;
                    }
                }

                if let Some(cy) = chosen_y {
                    pts[i - 1][1] = cy;
                    pts[i + 2][1] = cy;
                    pts.drain(i..=(i + 1));
                    changed = true;
                    break;
                }
            }

            // Fall 2: V -> kurzer H (< MIN_JOG_PX) -> V
            let v1 = (p_a[0] - p_b[0]).abs() < 0.5 && (p_a[1] - p_b[1]).abs() > 1.0;
            let h_mid = (p_b[1] - p_c[1]).abs() < 0.5
                && (p_b[0] - p_c[0]).abs() > 0.5
                && (p_b[0] - p_c[0]).abs() < MIN_JOG_PX;
            let v2 = (p_c[0] - p_d[0]).abs() < 0.5 && (p_c[1] - p_d[1]).abs() > 1.0;

            if v1 && h_mid && v2 {
                let x1 = p_a[0];
                let x2 = p_c[0];
                let can_move_a = i >= 2
                    && !point_near_custom_wp(p_a, custom_waypoints)
                    && (pts[i - 2][1] - p_a[1]).abs() < 0.5;
                let can_move_d = i + 3 < pts.len()
                    && !point_near_custom_wp(p_d, custom_waypoints)
                    && (p_d[1] - pts[i + 3][1]).abs() < 0.5;

                let mut candidates: Vec<f64> = Vec::with_capacity(2);
                if can_move_d {
                    candidates.push(x1);
                }
                if can_move_a {
                    candidates.push(x2);
                }

                let orig_slice = &pts[(i - 1)..=(i + 2)];
                let (orig_cr, orig_ov) = count_chain_cr_ov(orig_slice, &mut tmp_seg, &mut seen_seg);

                let mut chosen_x: Option<f64> = None;
                for cand_x in candidates {
                    if cand_x < corridor.min_x + 1.0 || cand_x > corridor.max_x - 1.0 {
                        continue;
                    }
                    let na = [cand_x, p_a[1]];
                    let nd = [cand_x, p_d[1]];
                    obstacle_grid.query_aabb(
                        segment_aabb(na, nd, CARD_VERTICAL_CLEARANCE_PX + 8.0),
                        &mut tmp_obs,
                        &mut seen_obs,
                    );
                    let mut safe = !vertex_in_turn_forbidden_zone(na, obstacles, &tmp_obs, ignored)
                        && !vertex_in_turn_forbidden_zone(nd, obstacles, &tmp_obs, ignored);
                    if safe {
                        for &oid in &tmp_obs {
                            let obs = &obstacles[oid];
                            if ignored.contains(&obs.id) {
                                continue;
                            }
                            if !obs.is_card && obs.obb.intersects_segment(na, nd) {
                                safe = false;
                                break;
                            }
                            if obs.is_card && obs.obb.intersects_segment(na, nd) {
                                // Regel 3c/3d: hinter Kachel nur mit Port-Sperrzone & Geradestrecke
                                let ab = obs.raw_aabb;
                                let near_port = obs
                                    .port_xs
                                    .iter()
                                    .any(|&px| (cand_x - px).abs() < CARD_PORT_EXCLUSION_PX);
                                let y_lo = na[1].min(nd[1]);
                                let y_hi = na[1].max(nd[1]);
                                if near_port
                                    || y_lo > ab[1] - CARD_VERTICAL_CLEARANCE_PX
                                    || y_hi < ab[3] + CARD_VERTICAL_CLEARANCE_PX
                                {
                                    safe = false;
                                    break;
                                }
                            }
                        }
                    }
                    if !safe {
                        continue;
                    }
                    let (new_cr, new_ov) = count_chain_cr_ov(&[na, nd], &mut tmp_seg, &mut seen_seg);
                    if new_ov <= orig_ov + 0.01 && new_cr <= orig_cr + 0.01 {
                        chosen_x = Some(cand_x);
                        break;
                    }
                }

                if let Some(cx) = chosen_x {
                    pts[i - 1][0] = cx;
                    pts[i + 2][0] = cx;
                    pts.drain(i..=(i + 1));
                    changed = true;
                    break;
                }
            }

            i += 1;
        }

        if !changed {
            break;
        }
    }

    // Abschließend kollineare Punkte bereinigen (Endpunkte & manuelle Wegpunkte bleiben erhalten)
    let mut final_pinned: HashSet<usize> = HashSet::new();
    if !pts.is_empty() {
        final_pinned.insert(0);
        final_pinned.insert(pts.len() - 1);
    }
    for (idx, pt) in pts.iter().enumerate() {
        if point_near_custom_wp(*pt, custom_waypoints) {
            final_pinned.insert(idx);
        }
    }
    let _ = pinned_indices;
    simplify_polyline(pts, &final_pinned);
}

/// Fächert überlappende horizontale und vertikale 90°-Segmente verschiedener Kanten per
/// VCG/HCG-Toposort + Intervall-Packing auf getrennte parallele Spuren im Abstand `line_spacing` auf.
/// Garantiert brückenminimierende Spurreihenfolge, Wiederverwendung disjunkter Spuren UND
/// Hindernis-/Korridor-Sicherheit (keine horizontalen Segmente oder Knicke in Kacheln!).
fn separate_overlapping_orthogonal_tracks(
    raw_polylines: &mut [Option<Vec<[f64; 2]>>],
    edges: &[GlobalEdgeInputDto],
    line_spacing: f64,
    obstacles: &[ObstacleInfo],
    obstacle_grid: &SpatialGrid,
    corridors: &[CorridorBounds],
) {
    let spacing = line_spacing.clamp(4.0, 24.0);
    let cluster_tol = (spacing * 0.85).max(3.0);
    let interval_pad = 4.0f64;
    let mut tmp_obs = Vec::new();
    let mut seen_obs = HashSet::new();

    #[derive(Clone, Copy)]
    struct SegTrackItem {
        edge_idx: usize,
        seg_idx: usize,
        axis_val: f64,
        vcg: ConstrainedTrackItem,
        safe_min: Option<f64>,
        safe_max: Option<f64>,
    }

    let build_ignored = |e_idx: usize| -> HashSet<String> {
        let edge = &edges[e_idx];
        let mut ig: HashSet<String> = edge.ignore_obstacle_ids.iter().cloned().collect();
        ig.insert(edge.parent_id.clone());
        for tid in &edge.target_ids {
            ig.insert(tid.clone());
        }
        ig
    };

    // --- 1. Horizontale Segmente (Y-Spuren mit VCG + Intervall-Packing auf X-Intervallen) ---
    let mut h_items: Vec<SegTrackItem> = Vec::new();
    for (e_idx, maybe_pts) in raw_polylines.iter().enumerate() {
        let Some(pts) = maybe_pts else { continue };
        if pts.len() < 4 {
            continue;
        }
        let wps = &edges[e_idx].custom_waypoints;
        for si in 1..(pts.len() - 2) {
            let a = pts[si];
            let b = pts[si + 1];
            if (a[1] - b[1]).abs() >= 0.5 || (a[0] - b[0]).abs() < 2.0 {
                continue;
            }
            if point_near_custom_wp(a, wps) || point_near_custom_wp(b, wps) {
                continue;
            }
            let prev = pts[si - 1];
            let next = pts[si + 2];
            let prev_v = (prev[0] - a[0]).abs() < 0.5;
            let next_v = (next[0] - b[0]).abs() < 0.5;
            if !prev_v || !next_v {
                continue;
            }
            let y_mid = (a[1] + b[1]) * 0.5;
            let dir_a: i8 = if prev[1] < y_mid - 0.5 {
                -1
            } else if prev[1] > y_mid + 0.5 {
                1
            } else {
                0
            };
            let dir_b: i8 = if next[1] < y_mid - 0.5 {
                -1
            } else if next[1] > y_mid + 0.5 {
                1
            } else {
                0
            };
            let mut safe_min = if dir_a < 0 && dir_b > 0 {
                Some(prev[1] + 2.5)
            } else if dir_b < 0 && dir_a > 0 {
                Some(next[1] + 2.5)
            } else {
                None
            };
            let mut safe_max = if dir_a < 0 && dir_b > 0 {
                Some(next[1] - 2.5)
            } else if dir_b < 0 && dir_a > 0 {
                Some(prev[1] - 2.5)
            } else {
                None
            };
            if let Some(corr) = corridors.get(e_idx) {
                safe_min = Some(safe_min.map_or(corr.min_y + 2.0, |v| v.max(corr.min_y + 2.0)));
                safe_max = Some(safe_max.map_or(corr.max_y - 2.0, |v| v.min(corr.max_y - 2.0)));
            }
            h_items.push(SegTrackItem {
                edge_idx: e_idx,
                seg_idx: si,
                axis_val: y_mid,
                vcg: ConstrainedTrackItem {
                    span_min: a[0].min(b[0]),
                    span_max: a[0].max(b[0]),
                    end_a_pos: a[0],
                    end_a_dir: dir_a,
                    end_b_pos: b[0],
                    end_b_dir: dir_b,
                    tie_key: e_idx,
                },
                safe_min,
                safe_max,
            });
        }
    }

    h_items.sort_by(|a, b| {
        a.axis_val
            .partial_cmp(&b.axis_val)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut i = 0usize;
    while i < h_items.len() {
        let mut j = i + 1;
        let anchor_val = h_items[i].axis_val;
        while j < h_items.len() && (h_items[j].axis_val - anchor_val).abs() < cluster_tol {
            j += 1;
        }
        if j - i >= 2 {
            let cluster = &h_items[i..j];
            let vcg_list: Vec<ConstrainedTrackItem> = cluster.iter().map(|c| c.vcg).collect();
            let (assigned, num_tracks) = assign_vcg_tracks(&vcg_list, interval_pad);

            if num_tracks > 1 {
                let base_y =
                    cluster.iter().map(|c| c.axis_val).sum::<f64>() / cluster.len() as f64;
                let center_offset = (num_tracks - 1) as f64 * 0.5;
                let manual_ys: Vec<f64> = cluster
                    .iter()
                    .filter(|c| {
                        edges[c.edge_idx].manual_lane_y.is_some()
                            || edges[c.edge_idx].lane_offset_delta.abs() >= 0.5
                    })
                    .map(|c| c.axis_val)
                    .collect();
                for (item, &track) in cluster.iter().zip(assigned.iter()) {
                    if edges[item.edge_idx].manual_lane_y.is_some()
                        || edges[item.edge_idx].lane_offset_delta.abs() >= 0.5
                    {
                        continue;
                    }
                    let mut ny = base_y + (track as f64 - center_offset) * spacing;
                    for &my in &manual_ys {
                        if (ny - my).abs() < spacing {
                            ny = if ny >= my { my + spacing } else { my - spacing };
                        }
                    }
                    if let (Some(lo), Some(hi)) = (item.safe_min, item.safe_max) {
                        if hi > lo {
                            ny = ny.clamp(lo, hi);
                        }
                    }
                    // Regel 3: Keine horizontalen Segmente oder 90°-Knicke in Kacheln verschieben!
                    let p0 = [item.vcg.end_a_pos, ny];
                    let p1 = [item.vcg.end_b_pos, ny];
                    let mut safe_to_apply = true;
                    if !obstacles.is_empty() {
                        let ig = build_ignored(item.edge_idx);
                        obstacle_grid.query_aabb(
                            segment_aabb(p0, p1, CARD_VERTICAL_CLEARANCE_PX + 8.0),
                            &mut tmp_obs,
                            &mut seen_obs,
                        );
                        if segment_hits_any_obstacle_info(p0, p1, obstacles, &tmp_obs, &ig)
                            || vertex_in_turn_forbidden_zone(p0, obstacles, &tmp_obs, &ig)
                            || vertex_in_turn_forbidden_zone(p1, obstacles, &tmp_obs, &ig)
                        {
                            safe_to_apply = false;
                        }
                    }
                    if safe_to_apply {
                        if let Some(pts) = raw_polylines[item.edge_idx].as_mut() {
                            pts[item.seg_idx][1] = ny;
                            pts[item.seg_idx + 1][1] = ny;
                        }
                    }
                }
            }
        }
        i = j;
    }

    // --- 2. Vertikale Segmente (X-Spuren mit HCG + Intervall-Packing auf Y-Intervallen) ---
    let mut v_items: Vec<SegTrackItem> = Vec::new();
    for (e_idx, maybe_pts) in raw_polylines.iter().enumerate() {
        let Some(pts) = maybe_pts else { continue };
        if pts.len() < 4 {
            continue;
        }
        let wps = &edges[e_idx].custom_waypoints;
        for si in 1..(pts.len() - 2) {
            let a = pts[si];
            let b = pts[si + 1];
            if (a[0] - b[0]).abs() >= 0.5 || (a[1] - b[1]).abs() < 2.0 {
                continue;
            }
            if point_near_custom_wp(a, wps) || point_near_custom_wp(b, wps) {
                continue;
            }
            let prev = pts[si - 1];
            let next = pts[si + 2];
            let prev_h = (prev[1] - a[1]).abs() < 0.5;
            let next_h = (next[1] - b[1]).abs() < 0.5;
            if !prev_h || !next_h {
                continue;
            }
            let x_mid = (a[0] + b[0]) * 0.5;
            let dir_a: i8 = if prev[0] < x_mid - 0.5 {
                -1
            } else if prev[0] > x_mid + 0.5 {
                1
            } else {
                0
            };
            let dir_b: i8 = if next[0] < x_mid - 0.5 {
                -1
            } else if next[0] > x_mid + 0.5 {
                1
            } else {
                0
            };
            let mut safe_min = if dir_a < 0 && dir_b > 0 {
                Some(prev[0] + 2.5)
            } else if dir_b < 0 && dir_a > 0 {
                Some(next[0] + 2.5)
            } else {
                None
            };
            let mut safe_max = if dir_a < 0 && dir_b > 0 {
                Some(next[0] - 2.5)
            } else if dir_b < 0 && dir_a > 0 {
                Some(prev[0] - 2.5)
            } else {
                None
            };
            if let Some(corr) = corridors.get(e_idx) {
                safe_min = Some(safe_min.map_or(corr.min_x, |v| v.max(corr.min_x)));
                safe_max = Some(safe_max.map_or(corr.max_x, |v| v.min(corr.max_x)));
            }
            v_items.push(SegTrackItem {
                edge_idx: e_idx,
                seg_idx: si,
                axis_val: x_mid,
                vcg: ConstrainedTrackItem {
                    span_min: a[1].min(b[1]),
                    span_max: a[1].max(b[1]),
                    end_a_pos: a[1],
                    end_a_dir: dir_a,
                    end_b_pos: b[1],
                    end_b_dir: dir_b,
                    tie_key: e_idx,
                },
                safe_min,
                safe_max,
            });
        }
    }

    v_items.sort_by(|a, b| {
        a.axis_val
            .partial_cmp(&b.axis_val)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut vi = 0usize;
    while vi < v_items.len() {
        let mut vj = vi + 1;
        let anchor_val = v_items[vi].axis_val;
        while vj < v_items.len() && (v_items[vj].axis_val - anchor_val).abs() < cluster_tol {
            vj += 1;
        }
        if vj - vi >= 2 {
            let cluster = &v_items[vi..vj];
            let vcg_list: Vec<ConstrainedTrackItem> = cluster.iter().map(|c| c.vcg).collect();
            let (assigned, num_tracks) = assign_vcg_tracks(&vcg_list, interval_pad);

            if num_tracks > 1 {
                let base_x =
                    cluster.iter().map(|c| c.axis_val).sum::<f64>() / cluster.len() as f64;
                let center_offset = (num_tracks - 1) as f64 * 0.5;
                for (item, &track) in cluster.iter().zip(assigned.iter()) {
                    let mut nx = base_x + (track as f64 - center_offset) * spacing;
                    if let (Some(lo), Some(hi)) = (item.safe_min, item.safe_max) {
                        if hi > lo {
                            nx = nx.clamp(lo, hi);
                        }
                    }
                    // Prüfen, ob Endpunkte durch X-Verschiebung in eine verbotene Subbaum-/Kachel-Knickzone geraten
                    let p0 = [nx, item.vcg.end_a_pos];
                    let p1 = [nx, item.vcg.end_b_pos];
                    let mut safe_to_apply = true;
                    if !obstacles.is_empty() {
                        let ig = build_ignored(item.edge_idx);
                        obstacle_grid.query_aabb(
                            segment_aabb(p0, p1, CARD_VERTICAL_CLEARANCE_PX + 8.0),
                            &mut tmp_obs,
                            &mut seen_obs,
                        );
                        if vertex_in_turn_forbidden_zone(p0, obstacles, &tmp_obs, &ig)
                            || vertex_in_turn_forbidden_zone(p1, obstacles, &tmp_obs, &ig)
                        {
                            safe_to_apply = false;
                        }
                        // Subbaum-Container bleiben harte Hindernisse
                        for &oid in &tmp_obs {
                            let obs = &obstacles[oid];
                            if !obs.is_card && !ig.contains(&obs.id) && obs.obb.intersects_segment(p0, p1) {
                                safe_to_apply = false;
                                break;
                            }
                        }
                    }
                    if safe_to_apply {
                        if let Some(pts) = raw_polylines[item.edge_idx].as_mut() {
                            pts[item.seg_idx][0] = nx;
                            pts[item.seg_idx + 1][0] = nx;
                        }
                    }
                }
            }
        }
        vi = vj;
    }
}

/// Zählt, wie viele Kanten-Kreuzungen eine Polyline gegenüber allen fremden Segmenten hat.
fn count_polyline_crossings(
    pts: &[[f64; 2]],
    edge_idx: usize,
    placed_segs: &[PlacedSeg],
    placed_grid: &SpatialGrid,
) -> (usize, usize) {
    let mut tmp_ids = Vec::new();
    let mut tmp_seen = HashSet::new();
    let mut cr_cnt = 0usize;
    let mut ov_cnt = 0usize;
    for win in pts.windows(2) {
        let a = win[0];
        let b = win[1];
        let len_a = dist2(a, b);
        if len_a < 1e-4 {
            continue;
        }
        let a_h = (a[1] - b[1]).abs() < 0.5 && (a[0] - b[0]).abs() > 1.0;
        let a_v = (a[0] - b[0]).abs() < 0.5 && (a[1] - b[1]).abs() > 1.0;
        placed_grid.query_aabb(segment_aabb(a, b, 4.0), &mut tmp_ids, &mut tmp_seen);
        for &sid in &tmp_ids {
            let os = &placed_segs[sid];
            if os.edge_idx == edge_idx {
                continue;
            }
            if let Some((t, u, _, _)) = segment_intersection_param(a, b, os.a, os.b) {
                let len_b = dist2(os.a, os.b);
                if t * len_a > 6.0 && (1.0 - t) * len_a > 6.0 && u * len_b > 5.0 && (1.0 - u) * len_b > 5.0 {
                    cr_cnt += 1;
                }
            } else if a_h && (os.a[1] - os.b[1]).abs() < 0.5 && (a[1] - os.a[1]).abs() < 2.5 {
                let ov = a[0].max(b[0]).min(os.a[0].max(os.b[0]))
                    - a[0].min(b[0]).max(os.a[0].min(os.b[0]));
                if ov > 2.0 {
                    ov_cnt += 1;
                }
            } else if a_v && (os.a[0] - os.b[0]).abs() < 0.5 && (a[0] - os.a[0]).abs() < 2.5 {
                let ov = a[1].max(b[1]).min(os.a[1].max(os.b[1]))
                    - a[1].min(b[1]).max(os.a[1].min(os.b[1]));
                if ov > 2.0 {
                    ov_cnt += 1;
                }
            }
        }
    }
    (cr_cnt, ov_cnt)
}

fn polyline_length(pts: &[[f64; 2]]) -> f64 {
    pts.windows(2).map(|w| dist2(w[0], w[1])).sum()
}

fn record_card_passes_for_polyline(
    pts: &[[f64; 2]],
    obstacles: &[ObstacleInfo],
    obstacle_grid: &SpatialGrid,
    ignored: &HashSet<String>,
    card_pass_counts: &mut [usize],
    delta: isize,
) {
    let mut tmp_obs = Vec::new();
    let mut seen_obs = HashSet::new();
    let mut hit_cards: HashSet<usize> = HashSet::new();
    for win in pts.windows(2) {
        let a = win[0];
        let b = win[1];
        if (a[0] - b[0]).abs() >= 0.5 || (a[1] - b[1]).abs() < 2.0 {
            continue;
        }
        let x = (a[0] + b[0]) * 0.5;
        let y_lo = a[1].min(b[1]);
        let y_hi = a[1].max(b[1]);
        obstacle_grid.query_aabb(segment_aabb(a, b, 4.0), &mut tmp_obs, &mut seen_obs);
        for &oid in &tmp_obs {
            let obs = &obstacles[oid];
            if !obs.is_card || ignored.contains(&obs.id) {
                continue;
            }
            let ab = obs.raw_aabb;
            let cy = (ab[1] + ab[3]) * 0.5;
            if x >= ab[0] - 1.5 && x <= ab[2] + 1.5 && y_lo <= cy && y_hi >= cy {
                hit_cards.insert(oid);
            }
        }
    }
    for oid in hit_cards {
        if delta > 0 {
            card_pass_counts[oid] = card_pass_counts[oid].saturating_add(delta as usize);
        } else {
            card_pass_counts[oid] = card_pass_counts[oid].saturating_sub((-delta) as usize);
        }
    }
}

// ============================================================================
// Haupt-Router-Pipeline
// ============================================================================

pub fn route_global_edges(request: &GlobalRoutingRequest) -> GlobalRoutingResult {
    let t0 = Instant::now();
    let pad = request.obstacle_padding_px.clamp(2.0, 48.0);
    let bridge_radius = request.bridge_radius.clamp(3.0, 14.0);
    let line_spacing = request.line_spacing_px.clamp(4.0, 24.0);
    let port_clearance = (pad + 6.0).max(18.0);

    let (mut sorted_ports, card_port_xs_map) = assign_sorted_ports(&request.edges, pad);

    let mut obstacles: Vec<ObstacleInfo> = Vec::with_capacity(request.obstacles.len());
    let mut obstacle_grid = SpatialGrid::new(220.0);

    for (idx, obs) in request.obstacles.iter().enumerate() {
        let eff_pad = if obs.padding > 0.0 { obs.padding } else { pad };
        let obb = Obb::from_center_half_rot(obs.center, obs.half_extents, obs.rotation_deg, eff_pad);
        let raw_obb = Obb::from_center_half_rot(obs.center, obs.half_extents, obs.rotation_deg, 0.0);
        let raw_aabb = raw_obb.world_aabb(0.0);
        let mut port_xs = vec![obs.center[0]];
        if let Some(real_ports) = card_port_xs_map.get(&obs.id) {
            port_xs.extend_from_slice(real_ports);
        }
        obstacle_grid.insert_aabb(idx, obb.world_aabb(CARD_VERTICAL_CLEARANCE_PX + 4.0));
        obstacles.push(ObstacleInfo {
            id: obs.id.clone(),
            is_card: obs.kind != "subtree",
            obb,
            raw_aabb,
            port_xs,
        });
    }

    // Strikte Korridorgrenzen je Kante (Regel 2b): vertikal exakt zwischen Eltern-Austritt & Kind-Eintritt,
    // horizontal eng an betroffenen Knoten (+ Subbaum-Ausweichraum, falls ein Subbaum den Korridor blockiert)
    let mut corridors: Vec<CorridorBounds> = Vec::with_capacity(request.edges.len());
    let mut tmp_obs_corr = Vec::new();
    let mut seen_obs_corr = HashSet::new();

    for (e_idx, edge) in request.edges.iter().enumerate() {
        let ports = &mut sorted_ports[e_idx];
        let p_face_y = ports.parent_port[1];
        let mut min_y = p_face_y;
        let mut max_y = p_face_y;
        let mut min_x = edge.parent_anchor.center[0] - edge.parent_anchor.half_extents[0];
        let mut max_x = edge.parent_anchor.center[0] + edge.parent_anchor.half_extents[0];

        for (s_idx, ta) in edge.target_anchors.iter().enumerate() {
            min_x = min_x.min(ta.center[0] - ta.half_extents[0]);
            max_x = max_x.max(ta.center[0] + ta.half_extents[0]);
            if let Some(tp) = ports.target_ports.get(s_idx) {
                min_y = min_y.min(tp.0[1]).min(tp.2.y);
                max_y = max_y.max(tp.0[1]).max(tp.2.y);
            }
        }
        for &wp in &edge.custom_waypoints {
            min_x = min_x.min(wp[0]);
            max_x = max_x.max(wp[0]);
        }

        // Stubs strikt im vertikalen Korridor halten (verhindert Überschwingen bei engem Band-Abstand)
        if max_y - min_y >= 4.0 {
            let safe_lo = min_y + 2.0;
            let safe_hi = max_y - 2.0;
            if safe_hi > safe_lo {
                ports.parent_stub[1] = ports.parent_stub[1].clamp(safe_lo, safe_hi);
                for tp in &mut ports.target_ports {
                    tp.1[1] = tp.1[1].clamp(safe_lo, safe_hi);
                }
            }
        }

        let inner_x_pad = pad.min(12.0);
        let mut corr_min_x = min_x - inner_x_pad;
        let mut corr_max_x = max_x + inner_x_pad;

        // Falls ein harter Subbaum-Container mitten im Korridor blockiert, X-Korridor exakt auf dessen Rand erweitern
        obstacle_grid.query_aabb(
            [corr_min_x, min_y, corr_max_x, max_y],
            &mut tmp_obs_corr,
            &mut seen_obs_corr,
        );
        for &oid in &tmp_obs_corr {
            let obs = &obstacles[oid];
            if !obs.is_card && !edge.ignore_obstacle_ids.contains(&obs.id) {
                let ab = obs.obb.world_aabb(6.0);
                corr_min_x = corr_min_x.min(ab[0]);
                corr_max_x = corr_max_x.max(ab[2]);
            }
        }

        corridors.push(CorridorBounds {
            min_x: corr_min_x,
            max_x: corr_max_x,
            min_y,
            max_y,
        });
    }

    // Bus-Zielpunkte & Zweig-Segmente vorab bestimmen:
    // Regel 4: Optimaler Sammelschienen-Anker per clamp(parent_port_x, min_child_x, max_child_x)!
    let mut bus_entries: Vec<[f64; 2]> = Vec::with_capacity(request.edges.len());
    let mut precomputed_branches: Vec<Vec<Vec<[f64; 2]>>> = Vec::with_capacity(request.edges.len());
    let mut multi_bus_meta: Vec<(usize, f64, f64, f64, f64)> = Vec::new(); // (e_idx, min_cx, max_cx, bus_y, dir_toward_parent)

    for (e_idx, edge) in request.edges.iter().enumerate() {
        let ports = &sorted_ports[e_idx];
        let corr = corridors[e_idx];
        if ports.target_ports.is_empty() {
            bus_entries.push(ports.parent_stub);
            precomputed_branches.push(Vec::new());
        } else if ports.target_ports.len() == 1 {
            bus_entries.push(ports.target_ports[0].1);
            precomputed_branches.push(Vec::new());
        } else {
            let min_cx = ports
                .target_ports
                .iter()
                .map(|t| t.0[0])
                .fold(f64::INFINITY, f64::min);
            let max_cx = ports
                .target_ports
                .iter()
                .map(|t| t.0[0])
                .fold(f64::NEG_INFINITY, f64::max);
            let bus_x = ports.parent_port[0].clamp(min_cx, max_cx);

            let dir_toward_parent = if edge.growth_direction == "top_down" {
                -1.0
            } else {
                1.0
            };
            let raw_bus_y = if dir_toward_parent > 0.0 {
                ports
                    .target_ports
                    .iter()
                    .map(|t| t.1[1])
                    .fold(f64::NEG_INFINITY, f64::max)
            } else {
                ports
                    .target_ports
                    .iter()
                    .map(|t| t.1[1])
                    .fold(f64::INFINITY, f64::min)
            };
            let mut bus_y = if corr.max_y - corr.min_y >= 6.0 {
                raw_bus_y.clamp(corr.min_y + 3.0, corr.max_y - 3.0)
            } else {
                raw_bus_y
            };
            // Manuelle Sammelschienen-Höhe (manual_bus_y / bus_offset_delta) – auch bei seitlich versetztem Elternteil!
            // Abwärtskompatibel: bei geradem Mehrkind-Stamm wirkt manual_lane_y / lane_offset_delta als Fallback.
            let straight_multi_trunk = (ports.parent_port[0] - bus_x).abs() < 1.0;
            let has_explicit_bus =
                edge.manual_bus_y.is_some() || edge.bus_offset_delta.abs() >= 0.5;
            let has_straight_lane_as_bus = !has_explicit_bus
                && edge.custom_waypoints.is_empty()
                && straight_multi_trunk
                && (edge.manual_lane_y.is_some() || edge.lane_offset_delta.abs() >= 0.5);
            let has_manual_bus = has_explicit_bus || has_straight_lane_as_bus;
            if has_manual_bus {
                let target_bus_y = if let Some(mby) = edge.manual_bus_y {
                    mby
                } else if edge.bus_offset_delta.abs() >= 0.5 {
                    bus_y + edge.bus_offset_delta
                } else if let Some(my) = edge.manual_lane_y {
                    my
                } else {
                    bus_y + edge.lane_offset_delta
                };
                bus_y = if corr.max_y - corr.min_y >= 12.0 {
                    target_bus_y.clamp(corr.min_y + 6.0, corr.max_y - 6.0)
                } else {
                    target_bus_y
                };
            }
            let bus_pt = [bus_x, bus_y];
            bus_entries.push(bus_pt);
            precomputed_branches.push(Vec::new());
            if !has_manual_bus {
                multi_bus_meta.push((e_idx, min_cx, max_cx, bus_y, dir_toward_parent));
            }
        }
    }

    // Regel 1b: Überlappende Mehrkind-Sammelschienen (bus_y) um mindestens line_spacing_px trennen!
    if multi_bus_meta.len() >= 2 {
        multi_bus_meta.sort_by(|a, b| a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal));
        let bus_tol = (line_spacing * 0.85).max(3.0);
        let mut bi = 0usize;
        while bi < multi_bus_meta.len() {
            let mut bj = bi + 1;
            let anchor_y = multi_bus_meta[bi].3;
            while bj < multi_bus_meta.len() && (multi_bus_meta[bj].3 - anchor_y).abs() < bus_tol {
                bj += 1;
            }
            if bj - bi >= 2 {
                let cluster = &multi_bus_meta[bi..bj];
                let vcg_items: Vec<ConstrainedTrackItem> = cluster
                    .iter()
                    .map(|&(e_idx, min_cx, max_cx, _, dir_p)| {
                        let p_dir: i8 = if dir_p > 0.0 { 1 } else { -1 };
                        let c_dir: i8 = -p_dir;
                        let bus_x = bus_entries[e_idx][0];
                        ConstrainedTrackItem {
                            span_min: min_cx,
                            span_max: max_cx,
                            end_a_pos: bus_x,
                            end_a_dir: p_dir,
                            end_b_pos: (min_cx + max_cx) * 0.5,
                            end_b_dir: c_dir,
                            tie_key: e_idx,
                        }
                    })
                    .collect();
                let (assigned, num_tracks) = assign_vcg_tracks(&vcg_items, 4.0);
                if num_tracks > 1 {
                    for (&(e_idx, _, _, orig_y, dir_p), &track) in cluster.iter().zip(assigned.iter()) {
                        let shift = if dir_p > 0.0 {
                            (track as f64) * line_spacing
                        } else {
                            -((num_tracks - 1 - track) as f64) * line_spacing
                        };
                        let corr = corridors[e_idx];
                        let next_y = (orig_y + shift).clamp(corr.min_y + 3.0, corr.max_y - 3.0);
                        bus_entries[e_idx][1] = next_y;
                    }
                }
            }
            bi = bj;
        }
    }

    // Zweig-Segmente finalisieren (1 gemeinsamer horizontaler Sammelbalken + je 1 vertikaler Abzweig pro Kind)
    for (e_idx, _edge) in request.edges.iter().enumerate() {
        let ports = &sorted_ports[e_idx];
        if ports.target_ports.len() > 1 {
            let bus_y = bus_entries[e_idx][1];
            let min_cx = ports
                .target_ports
                .iter()
                .map(|t| t.0[0])
                .fold(f64::INFINITY, f64::min);
            let max_cx = ports
                .target_ports
                .iter()
                .map(|t| t.0[0])
                .fold(f64::NEG_INFINITY, f64::max);
            let mut branches: Vec<Vec<[f64; 2]>> = Vec::with_capacity(ports.target_ports.len() + 1);
            branches.push(vec![[min_cx, bus_y], [max_cx, bus_y]]);
            for tp in &ports.target_ports {
                branches.push(vec![[tp.0[0], bus_y], tp.0]);
            }
            precomputed_branches[e_idx] = branches;
        }
    }

    // Brückenminimierende VCG-Kanal-Zielhöhen vorab berechnen (0 Brücken in azyklischen Kanälen!)
    let vcg_preferred_lanes = compute_vcg_preferred_lanes(
        &request.edges,
        &sorted_ports,
        &bus_entries,
        &corridors,
        &obstacles,
        &obstacle_grid,
        line_spacing,
        port_clearance,
    );

    // Kanten-Indizes für Routing-Reihenfolge: manuell gepinnte & kurze direkte Kanten zuerst
    let mut edge_order: Vec<usize> = (0..request.edges.len()).collect();
    edge_order.sort_by(|&a, &b| {
        let pa = request.edges[a].is_pinned;
        let pb = request.edges[b].is_pinned;
        if pa != pb {
            return pb.cmp(&pa);
        }
        let da = sorted_ports[a]
            .target_ports
            .first()
            .map(|tp| dist2(sorted_ports[a].parent_stub, tp.1))
            .unwrap_or(0.0);
        let db = sorted_ports[b]
            .target_ports
            .first()
            .map(|tp| dist2(sorted_ports[b].parent_stub, tp.1))
            .unwrap_or(0.0);
        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut placed_segs: Vec<PlacedSeg> = Vec::new();
    let mut placed_grid = SpatialGrid::new(160.0);
    let mut raw_polylines: Vec<Option<Vec<[f64; 2]>>> = vec![None; request.edges.len()];
    let mut branch_segs_by_edge: Vec<Vec<Vec<[f64; 2]>>> = vec![Vec::new(); request.edges.len()];
    let mut card_pass_counts: Vec<usize> = vec![0; obstacles.len()];

    let build_ignored_for_edge = |edge: &GlobalEdgeInputDto| -> HashSet<String> {
        let mut ignored: HashSet<String> = edge.ignore_obstacle_ids.iter().cloned().collect();
        ignored.insert(edge.parent_id.clone());
        for tid in &edge.target_ids {
            ignored.insert(tid.clone());
        }
        ignored
    };

    // Hilfsfunktion: Routet eine einzelne Kante (Stamm inkl. optionaler Wegpunkte)
    let route_edge_trunk = |e_idx: usize,
                            pref_lane: Option<f64>,
                            placed_segs: &[PlacedSeg],
                            placed_grid: &SpatialGrid,
                            card_pass_counts: &[usize]|
     -> Vec<[f64; 2]> {
        let edge = &request.edges[e_idx];
        let ports = &sorted_ports[e_idx];
        if ports.target_ports.is_empty() {
            return vec![ports.parent_port, ports.parent_stub];
        }
        let ignored = build_ignored_for_edge(edge);
        let corr = corridors[e_idx];
        let bus_entry = bus_entries[e_idx];

        let mut chain_targets: Vec<[f64; 2]> = Vec::with_capacity(edge.custom_waypoints.len() + 2);
        for &wp in &edge.custom_waypoints {
            // Manuelle Wegpunkte sanft im zulässigen vertikalen Korridor halten
            let cy = if corr.max_y - corr.min_y >= 8.0 {
                wp[1].clamp(corr.min_y + 4.0, corr.max_y - 4.0)
            } else {
                wp[1]
            };
            chain_targets.push([wp[0], cy]);
        }
        chain_targets.push(bus_entry);

        let mut trunk_pts: Vec<[f64; 2]> = Vec::new();
        trunk_pts.push(ports.parent_port);
        trunk_pts.push(ports.parent_stub);

        // Ursache 1 behoben: parent_stub (Index 1) NICHT pinnen, damit simplify_polyline
        // kollineare vertikale Segmente nahtlos verschmilzt und keine 18-px-Brücken-Totzone entsteht!
        let mut pinned_indices: HashSet<usize> = HashSet::new();
        pinned_indices.insert(0);

        let straight_multi_trunk =
            ports.target_ports.len() > 1 && (ports.parent_port[0] - bus_entry[0]).abs() < 1.0;
        let manual_lane_locked = edge.custom_waypoints.is_empty()
            && !straight_multi_trunk
            && (edge.manual_lane_y.is_some() || edge.lane_offset_delta.abs() >= 0.5);
        let desired_lane_y = if !edge.custom_waypoints.is_empty() {
            None
        } else if manual_lane_locked {
            let raw_y = if let Some(my) = edge.manual_lane_y {
                my
            } else {
                let base_y =
                    pref_lane.unwrap_or_else(|| (ports.parent_stub[1] + bus_entry[1]) * 0.5);
                base_y + edge.lane_offset_delta
            };
            if corr.max_y - corr.min_y >= 12.0 {
                Some(raw_y.clamp(corr.min_y + 6.0, corr.max_y - 6.0))
            } else {
                Some(raw_y)
            }
        } else {
            pref_lane.map(|py| {
                let lo = ports.parent_stub[1].min(bus_entry[1]);
                let hi = ports.parent_stub[1].max(bus_entry[1]);
                if hi > lo + 1.0 {
                    py.clamp(lo, hi)
                } else {
                    py
                }
            })
        };

        let mut cur = ports.parent_stub;
        for (c_idx, &next_target) in chain_targets.iter().enumerate() {
            let leg_pref = if edge.custom_waypoints.is_empty() && c_idx == 0 {
                desired_lane_y
            } else {
                None
            };
            let leg_manual_locked =
                (manual_lane_locked && c_idx == 0) || !edge.custom_waypoints.is_empty();
            let sub_leg = route_single_segment_astar(
                cur,
                next_target,
                true,
                leg_pref,
                leg_manual_locked,
                port_clearance,
                corr,
                line_spacing,
                &obstacles,
                &obstacle_grid,
                &ignored,
                placed_segs,
                placed_grid,
                card_pass_counts,
                request.crossing_penalty,
                request.turn_penalty,
            );
            for pt in sub_leg.into_iter().skip(1) {
                trunk_pts.push(pt);
            }
            if c_idx < edge.custom_waypoints.len() {
                pinned_indices.insert(trunk_pts.len().saturating_sub(1));
            }
            cur = next_target;
        }

        if ports.target_ports.len() == 1 {
            trunk_pts.push(ports.target_ports[0].0);
            pinned_indices.insert(trunk_pts.len().saturating_sub(1));
        }

        simplify_polyline(&mut trunk_pts, &pinned_indices);
        if !manual_lane_locked {
            flatten_mini_staircase_jogs(
                &mut trunk_pts,
                &pinned_indices,
                &edge.custom_waypoints,
                corr,
                port_clearance,
                &obstacles,
                &obstacle_grid,
                &ignored,
                placed_segs,
                placed_grid,
            );
        }
        trunk_pts
    };

    // --- Durchlauf 1: Erstes globales Routing ---
    for &e_idx in &edge_order {
        let edge = &request.edges[e_idx];
        let ignored = build_ignored_for_edge(edge);
        let branch_segments = std::mem::take(&mut precomputed_branches[e_idx]);
        let trunk_pts = route_edge_trunk(
            e_idx,
            vcg_preferred_lanes[e_idx],
            &placed_segs,
            &placed_grid,
            &card_pass_counts,
        );

        record_card_passes_for_polyline(
            &trunk_pts,
            &obstacles,
            &obstacle_grid,
            &ignored,
            &mut card_pass_counts,
            1,
        );

        for win in trunk_pts.windows(2) {
            let seg_idx = placed_segs.len();
            let ps = PlacedSeg {
                edge_idx: e_idx,
                a: win[0],
                b: win[1],
            };
            placed_grid.insert_aabb(seg_idx, segment_aabb(ps.a, ps.b, 4.0));
            placed_segs.push(ps);
        }
        for br in &branch_segments {
            for win in br.windows(2) {
                let seg_idx = placed_segs.len();
                let ps = PlacedSeg {
                    edge_idx: e_idx,
                    a: win[0],
                    b: win[1],
                };
                placed_grid.insert_aabb(seg_idx, segment_aabb(ps.a, ps.b, 4.0));
                placed_segs.push(ps);
            }
        }

        branch_segs_by_edge[e_idx] = branch_segments;
        raw_polylines[e_idx] = Some(trunk_pts);
    }

    // --- Durchlauf 2 (Regel 1a): Rip-up & Reroute für unfixierte Kanten mit verbliebenen Brücken ---
    if request.crossing_penalty > 1.0 && request.edges.len() >= 2 {
        let mut reroute_candidates: Vec<(usize, usize)> = Vec::new();
        for (e_idx, edge) in request.edges.iter().enumerate() {
            let has_manual_lane =
                edge.manual_lane_y.is_some() || edge.lane_offset_delta.abs() >= 0.5;
            if edge.is_pinned || !edge.custom_waypoints.is_empty() || has_manual_lane {
                continue;
            }
            if let Some(pts) = raw_polylines[e_idx].as_deref() {
                let (cr, _) = count_polyline_crossings(pts, e_idx, &placed_segs, &placed_grid);
                if cr > 0 {
                    reroute_candidates.push((e_idx, cr));
                }
            }
        }
        reroute_candidates.sort_by(|a, b| b.1.cmp(&a.1));
        reroute_candidates.truncate(20);

        for (e_idx, _initial_cr) in reroute_candidates {
            let Some(old_pts) = raw_polylines[e_idx].clone() else {
                continue;
            };
            let ignored = build_ignored_for_edge(&request.edges[e_idx]);

            // Aktuellen Spatial-Index ohne diese Kante aufbauen
            let mut other_segs: Vec<PlacedSeg> = Vec::with_capacity(placed_segs.len());
            let mut other_grid = SpatialGrid::new(160.0);
            for (oe, maybe_pts) in raw_polylines.iter().enumerate() {
                if oe == e_idx {
                    continue;
                }
                if let Some(pts) = maybe_pts {
                    for win in pts.windows(2) {
                        let id = other_segs.len();
                        other_grid.insert_aabb(id, segment_aabb(win[0], win[1], 4.0));
                        other_segs.push(PlacedSeg {
                            edge_idx: oe,
                            a: win[0],
                            b: win[1],
                        });
                    }
                }
                for br in &branch_segs_by_edge[oe] {
                    for win in br.windows(2) {
                        let id = other_segs.len();
                        other_grid.insert_aabb(id, segment_aabb(win[0], win[1], 4.0));
                        other_segs.push(PlacedSeg {
                            edge_idx: oe,
                            a: win[0],
                            b: win[1],
                        });
                    }
                }
            }

            let (old_cr, old_ov) = count_polyline_crossings(&old_pts, e_idx, &other_segs, &other_grid);
            if old_cr == 0 {
                continue;
            }
            record_card_passes_for_polyline(
                &old_pts,
                &obstacles,
                &obstacle_grid,
                &ignored,
                &mut card_pass_counts,
                -1,
            );
            let new_pts = route_edge_trunk(e_idx, None, &other_segs, &other_grid, &card_pass_counts);
            let (new_cr, new_ov) = count_polyline_crossings(&new_pts, e_idx, &other_segs, &other_grid);

            let improved = new_cr < old_cr
                || (new_cr == old_cr && new_ov < old_ov)
                || (new_cr == old_cr
                    && new_ov == old_ov
                    && polyline_length(&new_pts) + 2.0 < polyline_length(&old_pts));
            if improved {
                record_card_passes_for_polyline(
                    &new_pts,
                    &obstacles,
                    &obstacle_grid,
                    &ignored,
                    &mut card_pass_counts,
                    1,
                );
                raw_polylines[e_idx] = Some(new_pts);
            } else {
                record_card_passes_for_polyline(
                    &old_pts,
                    &obstacles,
                    &obstacle_grid,
                    &ignored,
                    &mut card_pass_counts,
                    1,
                );
            }
        }
    }

    // Hindernis- & Korridor-sichere VCG/HCG Spur-Trennung (Regel 1b & 3e)
    separate_overlapping_orthogonal_tracks(
        &mut raw_polylines,
        &request.edges,
        line_spacing,
        &obstacles,
        &obstacle_grid,
        &corridors,
    );

    // Auto-Align (Snap-to-Align) innerhalb derselben Kante:
    // Unterschreitet |trunk_y - bus_y| die Schwelle EDGE_ALIGN_SNAP_PX (10 px), werden Stamm und
    // Mehrkind-Sammelschiene auf eine gerade Linie ausgerichtet, sofern Korridor, Hindernisse
    // und der Mindestabstand line_spacing zu überlappenden fremden Kanten gewahrt bleiben!
    {
        let mut tmp_obs_al = Vec::new();
        let mut seen_obs_al = HashSet::new();

        for e_idx in 0..request.edges.len() {
            let ports = &sorted_ports[e_idx];
            if ports.target_ports.len() <= 1 || branch_segs_by_edge[e_idx].is_empty() {
                continue;
            }
            let edge = &request.edges[e_idx];
            if !edge.custom_waypoints.is_empty() {
                continue;
            }
            let has_manual_trunk =
                edge.manual_lane_y.is_some() || edge.lane_offset_delta.abs() >= 0.5;
            let has_manual_bus =
                edge.manual_bus_y.is_some() || edge.bus_offset_delta.abs() >= 0.5;
            if has_manual_trunk && has_manual_bus {
                // Nutzer hat beide Höhen explizit getrennt gesetzt (z.B. per Alt-Override)
                continue;
            }

            let Some(pts_snapshot) = raw_polylines[e_idx].clone() else {
                continue;
            };
            let n = pts_snapshot.len();
            if n < 4 {
                continue;
            }
            let bus_y = bus_entries[e_idx][1];
            let p_end = pts_snapshot[n - 1];
            let p_bend = pts_snapshot[n - 2];
            let p_prev = pts_snapshot[n - 3];

            // Letztes Segment muss ein kurzer vertikaler Versprung (0.5..=EDGE_ALIGN_SNAP_PX) in den Bus sein,
            // davor eine horizontale Stammlinie
            let short_vert_into_bus = (p_bend[0] - p_end[0]).abs() < 0.5
                && (p_end[1] - bus_y).abs() < 0.5
                && (p_bend[1] - bus_y).abs() > 0.5
                && (p_bend[1] - bus_y).abs() <= EDGE_ALIGN_SNAP_PX;
            let prev_is_horiz =
                (p_prev[1] - p_bend[1]).abs() < 0.5 && (p_prev[0] - p_bend[0]).abs() > 1.0;
            if !short_vert_into_bus || !prev_is_horiz {
                continue;
            }

            let trunk_y = p_bend[1];
            let corr = corridors[e_idx];
            let ignored = build_ignored_for_edge(edge);
            let min_cx = ports
                .target_ports
                .iter()
                .map(|t| t.0[0])
                .fold(f64::INFINITY, f64::min);
            let max_cx = ports
                .target_ports
                .iter()
                .map(|t| t.0[0])
                .fold(f64::NEG_INFINITY, f64::max);

            let candidates: Vec<f64> = if has_manual_bus {
                vec![bus_y]
            } else if has_manual_trunk {
                vec![trunk_y]
            } else {
                vec![bus_y, trunk_y]
            };

            let overlaps_foreign_horizontal = |cand_y: f64, span_lo: f64, span_hi: f64| -> bool {
                for oe in 0..request.edges.len() {
                    if oe == e_idx {
                        continue;
                    }
                    if let Some(opts) = raw_polylines[oe].as_deref() {
                        for w in opts.windows(2) {
                            if (w[0][1] - w[1][1]).abs() < 0.5 && (w[0][0] - w[1][0]).abs() > 1.0 {
                                let oy = (w[0][1] + w[1][1]) * 0.5;
                                let o_lo = w[0][0].min(w[1][0]);
                                let o_hi = w[0][0].max(w[1][0]);
                                if (oy - cand_y).abs() < line_spacing - 0.5
                                    && span_hi.min(o_hi) > span_lo.max(o_lo) - 2.0
                                {
                                    return true;
                                }
                            }
                        }
                    }
                    for br in &branch_segs_by_edge[oe] {
                        for w in br.windows(2) {
                            if (w[0][1] - w[1][1]).abs() < 0.5 && (w[0][0] - w[1][0]).abs() > 1.0 {
                                let oy = (w[0][1] + w[1][1]) * 0.5;
                                let o_lo = w[0][0].min(w[1][0]);
                                let o_hi = w[0][0].max(w[1][0]);
                                if (oy - cand_y).abs() < line_spacing - 0.5
                                    && span_hi.min(o_hi) > span_lo.max(o_lo) - 2.0
                                {
                                    return true;
                                }
                            }
                        }
                    }
                }
                false
            };

            let mut aligned_y: Option<f64> = None;
            for cand_y in candidates {
                if corr.max_y - corr.min_y >= 6.0
                    && (cand_y < corr.min_y + 3.0 || cand_y > corr.max_y - 3.0)
                {
                    continue;
                }
                let trunk_lo = p_prev[0].min(p_bend[0]);
                let trunk_hi = p_prev[0].max(p_bend[0]);
                let comb_lo = trunk_lo.min(min_cx);
                let comb_hi = trunk_hi.max(max_cx);
                let pa = [comb_lo, cand_y];
                let pb = [comb_hi, cand_y];

                obstacle_grid.query_aabb(
                    segment_aabb(pa, pb, CARD_VERTICAL_CLEARANCE_PX + 8.0),
                    &mut tmp_obs_al,
                    &mut seen_obs_al,
                );
                let blocked_obs = segment_hits_any_obstacle_info(
                    pa,
                    pb,
                    &obstacles,
                    &tmp_obs_al,
                    &ignored,
                ) || vertex_in_turn_forbidden_zone(
                    [p_prev[0], cand_y],
                    &obstacles,
                    &tmp_obs_al,
                    &ignored,
                ) || vertex_in_turn_forbidden_zone(
                    [p_bend[0], cand_y],
                    &obstacles,
                    &tmp_obs_al,
                    &ignored,
                );
                if blocked_obs {
                    continue;
                }
                // Überlagerungsverbot gegenüber fremden parallelen Kanten!
                if overlaps_foreign_horizontal(cand_y, comb_lo, comb_hi) {
                    continue;
                }

                aligned_y = Some(cand_y);
                break;
            }

            if let Some(ay) = aligned_y {
                let mut next_pts = pts_snapshot;
                next_pts[n - 3][1] = ay;
                next_pts[n - 2][1] = ay;
                next_pts.pop(); // kurzen vertikalen Versprung entfernen -> p_bend ist neuer Endpunkt am Bus!
                let mut pins = HashSet::new();
                pins.insert(0);
                if !next_pts.is_empty() {
                    pins.insert(next_pts.len() - 1);
                }
                simplify_polyline(&mut next_pts, &pins);
                raw_polylines[e_idx] = Some(next_pts);
                bus_entries[e_idx][1] = ay;

                let mut next_branches: Vec<Vec<[f64; 2]>> =
                    Vec::with_capacity(ports.target_ports.len() + 1);
                next_branches.push(vec![[min_cx, ay], [max_cx, ay]]);
                for tp in &ports.target_ports {
                    next_branches.push(vec![[tp.0[0], ay], tp.0]);
                }
                branch_segs_by_edge[e_idx] = next_branches;
            }
        }
    }

    // Spatial-Index aus den finalen, spurgetrennten Polylines + Sammelschienen für exakte 2D-Brücken neu aufbauen
    placed_segs.clear();
    placed_grid = SpatialGrid::new(160.0);
    for (e_idx, maybe_pts) in raw_polylines.iter().enumerate() {
        if let Some(pts) = maybe_pts {
            for win in pts.windows(2) {
                let seg_idx = placed_segs.len();
                let ps = PlacedSeg {
                    edge_idx: e_idx,
                    a: win[0],
                    b: win[1],
                };
                placed_grid.insert_aabb(seg_idx, segment_aabb(ps.a, ps.b, 4.0));
                placed_segs.push(ps);
            }
        }
        for br in &branch_segs_by_edge[e_idx] {
            for win in br.windows(2) {
                let seg_idx = placed_segs.len();
                let ps = PlacedSeg {
                    edge_idx: e_idx,
                    a: win[0],
                    b: win[1],
                };
                placed_grid.insert_aabb(seg_idx, segment_aabb(ps.a, ps.b, 4.0));
                placed_segs.push(ps);
            }
        }
    }

    // Finale 2D-Brücken-Erzeugung (Regel 1c: horizontale Linien inkl. Sammelschienen zeichnen Brücken) & SVG-Serialisierung
    let mut routed_edges = Vec::with_capacity(request.edges.len());
    let mut total_crossings = 0usize;
    let mut total_bridges = 0usize;

    for (e_idx, edge) in request.edges.iter().enumerate() {
        let ports = &sorted_ports[e_idx];
        let ignored = build_ignored_for_edge(edge);
        let trunk_pts = raw_polylines[e_idx]
            .clone()
            .unwrap_or_else(|| vec![ports.parent_port]);

        let (trunk_path, mut bridge_arcs, mut cr_cnt) = render_polyline_with_bridges(
            &trunk_pts,
            e_idx,
            &placed_segs,
            &placed_grid,
            &obstacles,
            &obstacle_grid,
            &ignored,
            request.enable_bridges,
            &request.bridge_style,
            bridge_radius,
            &edge.routing_style,
        );

        let mut branch_path = String::new();
        if ports.target_ports.len() > 1 && trunk_pts.len() >= 2 {
            let bus_y = bus_entries[e_idx][1];
            let min_cx = ports
                .target_ports
                .iter()
                .map(|t| t.0[0])
                .fold(f64::INFINITY, f64::min);
            let max_cx = ports
                .target_ports
                .iter()
                .map(|t| t.0[0])
                .fold(f64::NEG_INFINITY, f64::max);
            // Gemeinsamer horizontaler Sammelbalken inkl. Brückenerkennung gegen kreuzende Vertikallinien
            let bus_pts = [[min_cx, bus_y], [max_cx, bus_y]];
            let (bus_svg, bus_bridges, bus_cr) = render_polyline_with_bridges(
                &bus_pts,
                e_idx,
                &placed_segs,
                &placed_grid,
                &obstacles,
                &obstacle_grid,
                &ignored,
                request.enable_bridges,
                &request.bridge_style,
                bridge_radius,
                &edge.routing_style,
            );
            cr_cnt += bus_cr;
            bridge_arcs.extend(bus_bridges);
            if !bus_svg.is_empty() {
                branch_path.push_str(&bus_svg);
                branch_path.push(' ');
            }
            for tp in &ports.target_ports {
                branch_path.push_str(&format!(
                    "M {:.1} {:.1} L {:.1} {:.1} ",
                    tp.0[0], bus_y, tp.0[0], tp.0[1]
                ));
            }
        }
        total_crossings += cr_cnt;
        total_bridges += bridge_arcs.len();

        let branch_path = branch_path.trim().to_string();
        let svg_path = if branch_path.is_empty() {
            trunk_path.clone()
        } else {
            format!("{} {}", trunk_path, branch_path)
        };

        routed_edges.push(RoutedGlobalEdgeDto {
            edge_key: edge.edge_key.clone(),
            svg_path,
            trunk_path,
            branch_path,
            polyline_points: trunk_pts,
            parent_port: ports.parent_port,
            parent_anchor: ports.parent_anchor.clone(),
            child_arrows: ports
                .target_ports
                .iter()
                .map(|tp| tp.2.clone())
                .collect(),
            bridge_arcs,
            crossing_count: cr_cnt,
        });
    }

    GlobalRoutingResult {
        document_id: request.document_id.clone(),
        edges: routed_edges,
        total_crossings,
        total_bridges,
        elapsed_ms: t0.elapsed().as_millis() as u64,
    }
}

// ============================================================================
// Unit Tests (Stufe 4)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design_repo::{self, EdgeWaypointRuleDto};

    #[test]
    fn test_astar_routes_around_rotated_subtree_obb_without_penetration() {
        let blocking_obb = RoutingObstacleDto {
            id: "blocker_sub".to_string(),
            kind: "subtree".to_string(),
            center: [300.0, 250.0],
            half_extents: [110.0, 75.0],
            rotation_deg: 28.0,
            padding: 12.0,
        };
        let edge = GlobalEdgeInputDto {
            edge_key: "I1-->sub_target".to_string(),
            parent_id: "I1".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [300.0, 450.0],
                half_extents: [85.0, 35.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["I_sub".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [300.0, 50.0],
                half_extents: [85.0, 35.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_rt".to_string(),
            obstacles: vec![blocking_obb.clone()],
            edges: vec![edge],
            obstacle_padding_px: 12.0,
            crossing_penalty: 240.0,
            turn_penalty: 24.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });

        assert_eq!(res.edges.len(), 1);
        let poly = &res.edges[0].polyline_points;
        assert!(
            poly.len() > 2,
            "Pfad muss wegen gedrehtem Subbaum-Hindernis Umwegpunkte enthalten: {:?}",
            poly
        );

        let obb_check = Obb::from_center_half_rot(
            blocking_obb.center,
            blocking_obb.half_extents,
            blocking_obb.rotation_deg,
            4.0,
        );
        for win in poly.windows(2) {
            assert!(
                !obb_check.intersects_segment(win[0], win[1]),
                "Geroutetes Segment {:?}->{:?} schneidet blockierenden gedrehten Subbaum-OBB!",
                win[0],
                win[1]
            );
        }
    }

    #[test]
    fn test_angular_port_sorting_prevents_boundary_self_crossing() {
        let parent_anchor = PortAnchorObbDto {
            center: [400.0, 400.0],
            half_extents: [90.0, 35.0],
            rotation_deg: 0.0,
        };
        // Eingangsreihenfolge bewusst über Kreuz (rechts zuerst, links zuletzt)
        let e_right = GlobalEdgeInputDto {
            edge_key: "I1-->right".to_string(),
            parent_id: "I1".to_string(),
            parent_anchor: parent_anchor.clone(),
            target_ids: vec!["C_right".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [650.0, 120.0],
                half_extents: [75.0, 32.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "organic_bezier".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };
        let e_left = GlobalEdgeInputDto {
            edge_key: "I1-->left".to_string(),
            parent_id: "I1".to_string(),
            parent_anchor,
            target_ids: vec!["C_left".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [150.0, 120.0],
                half_extents: [75.0, 32.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "organic_bezier".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_ports".to_string(),
            obstacles: Vec::new(),
            edges: vec![e_right, e_left],
            obstacle_padding_px: 12.0,
            crossing_penalty: 240.0,
            turn_penalty: 24.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });

        let r_out = res.edges.iter().find(|e| e.edge_key == "I1-->right").unwrap();
        let l_out = res.edges.iter().find(|e| e.edge_key == "I1-->left").unwrap();
        assert!(
            (l_out.parent_port[0] - 400.0).abs() < 0.5 && (r_out.parent_port[0] - 400.0).abs() < 0.5,
            "Beide ausgehenden Eltern-Ports ({}, {}) müssen stets exakt mittig bei x=400 liegen!",
            l_out.parent_port[0],
            r_out.parent_port[0]
        );
        assert_eq!(res.total_crossings, 0);
    }

    #[test]
    fn test_generalized_2d_bridge_detection_on_oblique_segments_and_pinned_waypoints() {
        // Zwei schräge Kanten kreuzen sich im Zentrum [300, 260]; Kante B besitzt gepinnten Waypoint [360, 290]
        let e_a = GlobalEdgeInputDto {
            edge_key: "P1-->C2".to_string(),
            parent_id: "P1".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [120.0, 420.0],
                half_extents: [70.0, 30.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["C2".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [480.0, 100.0],
                half_extents: [70.0, 30.0],
                rotation_deg: 20.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "organic_bezier".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: true,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };
        let e_b = GlobalEdgeInputDto {
            edge_key: "P2-->C1".to_string(),
            parent_id: "P2".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [480.0, 420.0],
                half_extents: [70.0, 30.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["C1".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [120.0, 100.0],
                half_extents: [70.0, 30.0],
                rotation_deg: -20.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(), // gerade Liniensegmente für Brücken-Rendering
            custom_waypoints: vec![[360.0, 290.0]],
            is_pinned: true,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res_arc = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_bridge".to_string(),
            obstacles: Vec::new(),
            edges: vec![e_a.clone(), e_b.clone()],
            obstacle_padding_px: 12.0,
            crossing_penalty: 0.0, // Erzwinge echte Kreuzung statt Umweg für Brücken-Test
            turn_penalty: 0.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });

        assert!(res_arc.total_crossings >= 1);
        assert!(res_arc.total_bridges >= 1);
        let routed_b = res_arc.edges.iter().find(|e| e.edge_key == "P2-->C1").unwrap();
        assert!(
            routed_b
                .polyline_points
                .iter()
                .any(|p| (p[0] - 360.0).abs() < 1.0 && (p[1] - 290.0).abs() < 1.0),
            "Gepinnter manueller Waypoint [360, 290] ging verloren: {:?}",
            routed_b.polyline_points
        );
        assert!(
            res_arc
                .edges
                .iter()
                .any(|e| !e.bridge_arcs.is_empty() && e.svg_path.contains(" A ")),
            "Horizontale 2D-Brücke fehlt im SVG-Pfad: {:?}",
            res_arc
                .edges
                .iter()
                .map(|e| (&e.edge_key, &e.svg_path))
                .collect::<Vec<_>>()
        );
        assert!(
            res_arc
                .edges
                .iter()
                .flat_map(|e| &e.bridge_arcs)
                .all(|b| b.orientation == "horizontal"),
            "Bei 90°-Kreuzungen darf ausschließlich die horizontale Linie die Brücke zeichnen!"
        );

        let res_gap = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_bridge".to_string(),
            obstacles: Vec::new(),
            edges: vec![e_a, e_b],
            obstacle_padding_px: 12.0,
            crossing_penalty: 0.0,
            turn_penalty: 0.0,
            enable_bridges: true,
            bridge_style: "gap".to_string(),
            bridge_radius: 6.0,
            line_spacing_px: 8.0,
        });
        assert!(
            res_gap.edges.iter().any(|e| e.svg_path.contains(" M ")),
            "Gap-Unterbrechung fehlt in allen Kanten!"
        );

        // SQLite Persistenz für custom_waypoints_json + is_pinned prüfen
        let mut conn = crate::db::init_in_memory_database().unwrap();
        conn.execute_batch(
            "INSERT INTO individuals (id, xref_id, given_name, surname, sex, json_data)
             VALUES ('P2', 'P2', 'Test', 'Ahn', 'M', '{}');
             INSERT INTO design_documents (id, name, root_person_id, document_kind, growth_direction, lineage_policy, routing_style, enable_line_bridges, card_density_profile, card_config_json, created_at, updated_at)
             VALUES ('doc_wp', 'Waypoints', 'P2', 'master', 'bottom_up', 'patrilinear', 'orthogonal_bus', 1, 'standard', '{}', '2026-01-01', '2026-01-01');",
        )
        .unwrap();
        let saved = design_repo::upsert_edge_waypoint(
            &mut conn,
            "doc_wp",
            EdgeWaypointRuleDto {
                edge_key: "P2-->C1".to_string(),
                parent_person_id: "P2".to_string(),
                lane_offset_delta: 0.0,
                vertical_channel_delta_x: 0.0,
                bus_offset_delta: 0.0,
                custom_waypoints: vec![[360.0, 290.0]],
                is_pinned: true,
            },
        )
        .unwrap();
        assert!(saved.is_pinned);
        let reloaded = design_repo::load_design_document(&conn, "doc_wp").unwrap();
        assert_eq!(reloaded.edge_waypoints.len(), 1);
        assert_eq!(reloaded.edge_waypoints[0].custom_waypoints, vec![[360.0, 290.0]]);
        assert!(reloaded.edge_waypoints[0].is_pinned);
    }

    #[test]
    fn test_spatial_index_routes_with_1800_obstacles_fast() {
        let mut obstacles = Vec::with_capacity(1800);
        for row in 0..30 {
            for col in 0..60 {
                obstacles.push(RoutingObstacleDto {
                    id: format!("N_{}_{}", row, col),
                    kind: "card".to_string(),
                    center: [col as f64 * 210.0, row as f64 * 140.0],
                    half_extents: [82.0, 34.0],
                    rotation_deg: ((row + col) % 3) as f64 * 5.0,
                    padding: 10.0,
                });
            }
        }
        let mut edges = Vec::new();
        for i in 0..40 {
            let x = (i as f64 * 240.0) + 105.0;
            edges.push(GlobalEdgeInputDto {
                edge_key: format!("E_{}", i),
                parent_id: format!("P_{}", i),
                parent_anchor: PortAnchorObbDto {
                    center: [x, 1200.0],
                    half_extents: [82.0, 34.0],
                    rotation_deg: 0.0,
                },
                target_ids: vec![format!("T_{}", i)],
                target_anchors: vec![PortAnchorObbDto {
                    center: [x + 315.0, 200.0],
                    half_extents: [82.0, 34.0],
                    rotation_deg: 12.0,
                }],
                growth_direction: "bottom_up".to_string(),
                routing_style: "orthogonal_bus".to_string(),
                custom_waypoints: Vec::new(),
                is_pinned: false,
                ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
            });
        }

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_1800".to_string(),
            obstacles,
            edges,
            obstacle_padding_px: 10.0,
            crossing_penalty: 240.0,
            turn_penalty: 24.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });
        assert_eq!(res.edges.len(), 40);
        assert!(
            res.elapsed_ms < 2000,
            "Routing dauerte zu lange: {} ms",
            res.elapsed_ms
        );
    }

    #[test]
    fn test_crossing_penalty_prefers_crossing_free_detour() {
        // Kante 1 liegt horizontal/diagonal mittig bei y=250. Kante 2 verläuft senkrecht und kann
        // um eine kleine Karte herum außen geleitet werden, wenn crossing_penalty hoch ist.
        let base_edge = GlobalEdgeInputDto {
            edge_key: "B1".to_string(),
            parent_id: "BP".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [220.0, 250.0],
                half_extents: [30.0, 20.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["BT".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [380.0, 250.0],
                half_extents: [30.0, 20.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: true,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };
        let blocker = RoutingObstacleDto {
            id: "BP".to_string(),
            kind: "card".to_string(),
            center: [220.0, 250.0],
            half_extents: [30.0, 20.0],
            rotation_deg: 0.0,
            padding: 12.0,
        };
        let blocker2 = RoutingObstacleDto {
            id: "BT".to_string(),
            kind: "card".to_string(),
            center: [380.0, 250.0],
            half_extents: [30.0, 20.0],
            rotation_deg: 0.0,
            padding: 12.0,
        };
        let cross_candidate = GlobalEdgeInputDto {
            edge_key: "V2".to_string(),
            parent_id: "VP".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [160.0, 420.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["VT".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [440.0, 80.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_pen".to_string(),
            obstacles: vec![blocker, blocker2],
            edges: vec![base_edge, cross_candidate],
            obstacle_padding_px: 12.0,
            crossing_penalty: 800.0,
            turn_penalty: 10.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });
        assert_eq!(res.total_crossings, 0, "A* sollte die bestehende Kante umgehen");
    }

    #[test]
    fn test_astar_strictly_orthogonal_90_degree_segments() {
        let blocker = RoutingObstacleDto {
            id: "OBS_MID".to_string(),
            kind: "card".to_string(),
            center: [260.0, 260.0],
            half_extents: [75.0, 40.0],
            rotation_deg: 15.0,
            padding: 12.0,
        };
        let edge = GlobalEdgeInputDto {
            edge_key: "P_ORTHO-->C_ORTHO".to_string(),
            parent_id: "P_ORTHO".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [180.0, 480.0],
                half_extents: [70.0, 30.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["C_ORTHO".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [360.0, 80.0],
                half_extents: [70.0, 30.0],
                rotation_deg: -18.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "organic_bezier".to_string(), // selbst bei Alt-Wert strikt 90°!
            custom_waypoints: vec![[310.0, 330.0]],
            is_pinned: true,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_ortho90".to_string(),
            obstacles: vec![blocker.clone()],
            edges: vec![edge],
            obstacle_padding_px: 12.0,
            crossing_penalty: 240.0,
            turn_penalty: 24.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });

        let routed = &res.edges[0];
        assert!(routed.polyline_points.len() >= 3);
        assert!(
            !routed.svg_path.contains(" Q "),
            "Keine Bezier-Kurven erlaubt: {}",
            routed.svg_path
        );
        for w in routed.polyline_points.windows(2) {
            let dx = (w[1][0] - w[0][0]).abs();
            let dy = (w[1][1] - w[0][1]).abs();
            assert!(
                dx < 1e-2 || dy < 1e-2,
                "Schräges Segment gefunden ({:?} -> {:?}), erwartet strikte 90°-Winkel!",
                w[0],
                w[1]
            );
        }
        let obb = Obb::from_center_half_rot(
            blocker.center,
            blocker.half_extents,
            blocker.rotation_deg,
            0.0,
        );
        for w in routed.polyline_points.windows(2) {
            assert!(
                !obb.intersects_segment(w[0], w[1]),
                "Orthogonale Kante schneidet Hindernis OBB: {:?} -> {:?}",
                w[0],
                w[1]
            );
        }
    }

    #[test]
    fn test_multi_child_branch_paths_strictly_orthogonal_for_varied_card_heights() {
        // 4 Kinder in derselben Geschwistergruppe: 2 kürzere links, 2 höhere rechts (analog Screenshot)
        let edge = GlobalEdgeInputDto {
            edge_key: "P_MULTI-->GRP_4".to_string(),
            parent_id: "P_MULTI".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [500.0, 420.0],
                half_extents: [85.0, 35.0],
                rotation_deg: 0.0,
            },
            target_ids: vec![
                "C1".to_string(),
                "C2".to_string(),
                "C3".to_string(),
                "C4".to_string(),
            ],
            target_anchors: vec![
                PortAnchorObbDto {
                    center: [120.0, 128.0],
                    half_extents: [85.0, 28.0],
                    rotation_deg: 0.0,
                },
                PortAnchorObbDto {
                    center: [310.0, 128.0],
                    half_extents: [85.0, 28.0],
                    rotation_deg: 0.0,
                },
                PortAnchorObbDto {
                    center: [500.0, 148.0],
                    half_extents: [85.0, 48.0],
                    rotation_deg: 0.0,
                },
                PortAnchorObbDto {
                    center: [690.0, 148.0],
                    half_extents: [85.0, 48.0],
                    rotation_deg: 0.0,
                },
            ],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_multi_ortho".to_string(),
            obstacles: Vec::new(),
            edges: vec![edge],
            obstacle_padding_px: 12.0,
            crossing_penalty: 240.0,
            turn_penalty: 24.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });

        let routed = &res.edges[0];
        assert!(!routed.branch_path.is_empty());
        // Parse alle M/L Segmente im branch_path und prüfe strikte 90°-Winkel
        let tokens: Vec<&str> = routed.branch_path.split_whitespace().collect();
        let mut i = 0;
        let mut cur: Option<[f64; 2]> = None;
        while i < tokens.len() {
            match tokens[i] {
                "M" => {
                    let x: f64 = tokens[i + 1].parse().unwrap();
                    let y: f64 = tokens[i + 2].parse().unwrap();
                    cur = Some([x, y]);
                    i += 3;
                }
                "L" => {
                    let x: f64 = tokens[i + 1].parse().unwrap();
                    let y: f64 = tokens[i + 2].parse().unwrap();
                    if let Some(prev) = cur {
                        let dx = (x - prev[0]).abs();
                        let dy = (y - prev[1]).abs();
                        assert!(
                            dx < 0.15 || dy < 0.15,
                            "Schräges Branch-Segment gefunden ({:?} -> [{}, {}]) in {}",
                            prev,
                            x,
                            y,
                            routed.branch_path
                        );
                    }
                    cur = Some([x, y]);
                    i += 3;
                }
                _ => {
                    i += 1;
                }
            }
        }
    }

    #[test]
    fn test_left_edge_track_separation_prevents_overlap_and_reuses_disjoint_lanes() {
        // 3 horizontale Z-Kanten im selben Y-Korridor (y_mid ≈ 250):
        // E1 (x=100 -> 340) und E2 (x=200 -> 440) überlappen in X -> müssen >= 10 px getrennt sein!
        // E3 (x=620 -> 820) liegt räumlich getrennt rechts -> darf Spur 0 (selbe Y-Höhe wie E1) wiederverwenden!
        let mk_edge = |key: &str, px: f64, cx: f64| GlobalEdgeInputDto {
            edge_key: key.to_string(),
            parent_id: format!("P_{}", key),
            parent_anchor: PortAnchorObbDto {
                center: [px, 400.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            },
            target_ids: vec![format!("C_{}", key)],
            target_anchors: vec![PortAnchorObbDto {
                center: [cx, 100.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_left_edge".to_string(),
            obstacles: Vec::new(),
            edges: vec![
                mk_edge("E1", 100.0, 340.0),
                mk_edge("E2", 200.0, 440.0),
                mk_edge("E3", 620.0, 820.0),
            ],
            obstacle_padding_px: 10.0,
            crossing_penalty: 0.0,
            turn_penalty: 10.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 10.0,
        });

        let horiz_y = |key: &str| -> f64 {
            let e = res.edges.iter().find(|x| x.edge_key == key).unwrap();
            e.polyline_points
                .windows(2)
                .find(|w| (w[0][1] - w[1][1]).abs() < 0.5 && (w[0][0] - w[1][0]).abs() > 20.0)
                .map(|w| w[0][1])
                .expect("Horizontales Segment fehlt")
        };

        let y1 = horiz_y("E1");
        let y2 = horiz_y("E2");
        let y3 = horiz_y("E3");

        assert!(
            (y1 - y2).abs() >= 9.9,
            "Überlappende Spuren E1 ({}) und E2 ({}) müssen mind. 10 px getrennt sein!",
            y1,
            y2
        );
        assert!(
            (y3 - y1).abs() < 0.5 || (y3 - y2).abs() < 0.5,
            "Disjunkte Spur E3 ({}) sollte eine Spurhöhe von E1 ({}) oder E2 ({}) wiederverwenden!",
            y3,
            y1,
            y2
        );
    }

    #[test]
    fn test_vertical_parallel_tracks_separated_by_configured_spacing() {
        // 2 parallele vertikale innere Segmente auf derselben X-Koordinate durch denselben Y-Abschnitt
        let mut raw_polys: Vec<Option<Vec<[f64; 2]>>> = vec![
            Some(vec![
                [100.0, 500.0],
                [50.0, 500.0],
                [50.0, 100.0],
                [120.0, 100.0],
            ]),
            Some(vec![
                [140.0, 480.0],
                [50.0, 480.0],
                [50.0, 120.0],
                [160.0, 120.0],
            ]),
        ];
        let dummy_edge = |k: &str| GlobalEdgeInputDto {
            edge_key: k.to_string(),
            parent_id: "P".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [100.0, 500.0],
                half_extents: [20.0, 20.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["C".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [120.0, 100.0],
                half_extents: [20.0, 20.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };
        let edges = vec![dummy_edge("V1"), dummy_edge("V2")];

        let empty_grid = SpatialGrid::new(220.0);
        separate_overlapping_orthogonal_tracks(
            &mut raw_polys,
            &edges,
            12.0,
            &[],
            &empty_grid,
            &[],
        );
        let x1 = raw_polys[0].as_ref().unwrap()[1][0];
        let x2 = raw_polys[1].as_ref().unwrap()[1][0];
        assert!(
            (x1 - x2).abs() >= 11.9,
            "Parallele vertikale Außen-Spuren müssen >= 12 px Abstand haben: x1={}, x2={}",
            x1,
            x2
        );
        // Äußere Klammer V1 ([100, 500]) muss weiter links liegen als innere Klammer V2 ([120, 480]) -> 0 Kreuzungen!
        assert!(
            x1 < x2,
            "Äußere Klammer V1 (x1={}) muss links von innerer Klammer V2 (x2={}) liegen für 0 Brücken!",
            x1,
            x2
        );
    }

    #[test]
    fn test_vcg_left_and_right_shifting_channels_produce_zero_bridges_in_bottom_up_and_top_down() {
        for growth_dir in ["bottom_up", "top_down"] {
            let (p_y, c_y) = if growth_dir == "bottom_up" {
                (500.0, 120.0)
            } else {
                (120.0, 500.0)
            };

            // Testfall A: 3 Zweige nach LINKS verschoben (früher 6 Brücken durch naives Left-Edge!)
            // Testfall B: 3 Zweige nach RECHTS verschoben
            let cases: [(&str, [(f64, f64); 3]); 2] = [
                ("shift_left", [(400.0, 100.0), (520.0, 220.0), (640.0, 340.0)]),
                ("shift_right", [(100.0, 400.0), (220.0, 520.0), (340.0, 640.0)]),
            ];

            for (case_name, pairs) in cases {
                let mut edges = Vec::new();
                for (idx, (px, cx)) in pairs.iter().enumerate() {
                    edges.push(GlobalEdgeInputDto {
                        edge_key: format!("E{}", idx + 1),
                        parent_id: format!("P{}", idx + 1),
                        parent_anchor: PortAnchorObbDto {
                            center: [*px, p_y],
                            half_extents: [45.0, 28.0],
                            rotation_deg: 0.0,
                        },
                        target_ids: vec![format!("C{}", idx + 1)],
                        target_anchors: vec![PortAnchorObbDto {
                            center: [*cx, c_y],
                            half_extents: [45.0, 28.0],
                            rotation_deg: 0.0,
                        }],
                        growth_direction: growth_dir.to_string(),
                        routing_style: "orthogonal_bus".to_string(),
                        custom_waypoints: Vec::new(),
                        is_pinned: false,
                        ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
                    });
                }

                let req = GlobalRoutingRequest {
                    document_id: format!("vcg_{}_{}", growth_dir, case_name),
                    obstacles: Vec::new(),
                    edges,
                    obstacle_padding_px: 10.0,
                    crossing_penalty: 1600.0,
                    turn_penalty: 24.0,
                    enable_bridges: true,
                    bridge_style: "arc".to_string(),
                    bridge_radius: 5.5,
                    line_spacing_px: 10.0,
                };

                let res = route_global_edges(&req);
                assert_eq!(
                    res.total_bridges, 0,
                    "VCG muss für {}/{} 0 Brücken erzeugen, bekam aber {} Brücken ({} Kreuzungen)!",
                    growth_dir, case_name, res.total_bridges, res.total_crossings
                );

                // Außerdem müssen alle 3 horizontalen Spuren mind. 10 px getrennt sein
                let mut ys: Vec<f64> = res
                    .edges
                    .iter()
                    .map(|e| {
                        e.polyline_points
                            .windows(2)
                            .find(|w| (w[0][1] - w[1][1]).abs() < 0.5 && (w[0][0] - w[1][0]).abs() > 20.0)
                            .map(|w| w[0][1])
                            .expect("Horizontales Segment erwartet")
                    })
                    .collect();
                ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
                for w in ys.windows(2) {
                    assert!(
                        (w[1] - w[0]).abs() >= 9.9,
                        "Spuren für {}/{} überlappen sich: {:?}",
                        growth_dir,
                        case_name,
                        ys
                    );
                }
            }
        }
    }

    #[test]
    fn test_only_facing_horizontal_ports_and_strict_corridor_bounds() {
        for growth_dir in ["bottom_up", "top_down"] {
            let (p_y, c_y) = if growth_dir == "bottom_up" {
                (400.0, 260.0)
            } else {
                (260.0, 400.0)
            };
            // Stark lateral versetztes Kind (früher wäre hier ein seitlicher Port gewählt worden!)
            let edge = GlobalEdgeInputDto {
                edge_key: "LAT".to_string(),
                parent_id: "P_LAT".to_string(),
                parent_anchor: PortAnchorObbDto {
                    center: [200.0, p_y],
                    half_extents: [75.0, 30.0],
                    rotation_deg: 0.0,
                },
                target_ids: vec!["C_LAT".to_string()],
                target_anchors: vec![PortAnchorObbDto {
                    center: [780.0, c_y],
                    half_extents: [75.0, 30.0],
                    rotation_deg: 0.0,
                }],
                growth_direction: growth_dir.to_string(),
                routing_style: "orthogonal_bus".to_string(),
                custom_waypoints: Vec::new(),
                is_pinned: false,
                ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
            };

            let res = route_global_edges(&GlobalRoutingRequest {
                document_id: format!("corridor_{}", growth_dir),
                obstacles: Vec::new(),
                edges: vec![edge],
                obstacle_padding_px: 12.0,
                crossing_penalty: 1600.0,
                turn_penalty: 24.0,
                enable_bridges: true,
                bridge_style: "arc".to_string(),
                bridge_radius: 5.5,
                line_spacing_px: 8.0,
            });
            let out = &res.edges[0];
            let expected_py = if growth_dir == "bottom_up" {
                p_y - 30.0
            } else {
                p_y + 30.0
            };
            let expected_cy = if growth_dir == "bottom_up" {
                c_y + 30.0
            } else {
                c_y - 30.0
            };
            assert!(
                (out.parent_port[1] - expected_py).abs() < 0.5,
                "Eltern-Port ({:?}) muss strikt auf zugewandter horizontaler Kante y={} liegen!",
                out.parent_port,
                expected_py
            );
            assert!(
                (out.child_arrows[0].y - expected_cy).abs() < 0.5,
                "Kind-Port ({:?}) muss strikt auf zugewandter horizontaler Kante y={} liegen!",
                out.child_arrows[0],
                expected_cy
            );

            let corr_min_y = expected_py.min(expected_cy) - 0.5;
            let corr_max_y = expected_py.max(expected_cy) + 0.5;
            let corr_min_x = 200.0 - 75.0 - 12.5;
            let corr_max_x = 780.0 + 75.0 + 12.5;
            for pt in &out.polyline_points {
                assert!(
                    pt[1] >= corr_min_y && pt[1] <= corr_max_y,
                    "Punkt {:?} verlässt den vertikalen Korridor [{}, {}]!",
                    pt,
                    corr_min_y,
                    corr_max_y
                );
                assert!(
                    pt[0] >= corr_min_x && pt[0] <= corr_max_x,
                    "Punkt {:?} verlässt den horizontalen Korridor [{}, {}]!",
                    pt,
                    corr_min_x,
                    corr_max_x
                );
            }
        }
    }

    #[test]
    fn test_vertical_pass_behind_card_enforces_straight_clearance_port_exclusion_and_forbids_horizontal_or_corners() {
        // Breite fremde Kachel genau im vertikalen Korridor zwischen Parent (x=300, y=500) und Child (x=300, y=100).
        // Die fremde Kachel hat reale Anschlüsse in der Mitte (x=300). Die Durchgangslinie darf vertikal
        // hinter der Kachel verlaufen, muss aber die Mittelachse/Port-Sperrzone (x=300 ± 12 px) meiden,
        // darf KEIN horizontales Segment und KEINEN Knick innerhalb der Kachel + 10 px vertikal platzieren!
        let foreign_card = RoutingObstacleDto {
            id: "FOREIGN_MID".to_string(),
            kind: "card".to_string(),
            center: [300.0, 300.0],
            half_extents: [140.0, 32.0], // x: 160..440, y: 268..332
            rotation_deg: 0.0,
            padding: 12.0,
        };
        let edge = GlobalEdgeInputDto {
            edge_key: "P-->C".to_string(),
            parent_id: "P".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [300.0, 500.0],
                half_extents: [70.0, 28.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["C".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [300.0, 100.0],
                half_extents: [70.0, 28.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_card_pass".to_string(),
            obstacles: vec![foreign_card],
            edges: vec![edge],
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 24.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });
        let poly = &res.edges[0].polyline_points;
        assert!(poly.len() >= 2);

        // 1. KEIN horizontales Segment darf die Kachel (x: 160..440, y: 268..332) schneiden
        for w in poly.windows(2) {
            let is_horiz = (w[0][1] - w[1][1]).abs() < 0.5 && (w[0][0] - w[1][0]).abs() > 1.0;
            if is_horiz {
                let y = w[0][1];
                let x0 = w[0][0].min(w[1][0]);
                let x1 = w[0][0].max(w[1][0]);
                let overlaps_card_x = x1 > 160.0 && x0 < 440.0;
                assert!(
                    !(overlaps_card_x && y > 268.0 - 9.5 && y < 332.0 + 9.5),
                    "Horizontales Segment {:?}->{:?} verletzt Kachel-/10px-Sperrzone!",
                    w[0],
                    w[1]
                );
            }
        }

        // 2. KEIN 90°-Knickpunkt innerhalb der Kachel + 10 px vertikal
        for i in 1..(poly.len() - 1) {
            let pt = poly[i];
            let in_card_x = pt[0] >= 158.0 && pt[0] <= 442.0;
            let in_card_y_clear = pt[1] > 268.0 - 9.5 && pt[1] < 332.0 + 9.5;
            assert!(
                !(in_card_x && in_card_y_clear),
                "Knickpunkt {:?} liegt verbotenerweise in Kachel oder < 10 px am Kachelrand! Polyline: {:?}",
                pt,
                poly
            );
        }

        // 3. Falls ein vertikales Segment hinter der Kachel durchläuft, muss es die Port-Sperrzone (x=300 ± 12 px) meiden!
        for w in poly.windows(2) {
            let is_vert = (w[0][0] - w[1][0]).abs() < 0.5 && (w[0][1] - w[1][1]).abs() > 1.0;
            if is_vert {
                let x = w[0][0];
                let y0 = w[0][1].min(w[1][1]);
                let y1 = w[0][1].max(w[1][1]);
                if x >= 160.0 && x <= 440.0 && y0 < 300.0 && y1 > 300.0 {
                    assert!(
                        (x - 300.0).abs() >= 11.5,
                        "Vertikale Durchgangslinie bei x={} verletzt Mittelachsen-/Port-Sperrzone (300 ± 12 px)!",
                        x
                    );
                }
            }
        }
    }

    #[test]
    fn test_horizontal_bridge_convention_and_bus_bar_overlap_separation() {
        // 1. Erzwungene 90°-Kreuzung (Vertikale E1 kreuzt Horizontale E2):
        //    STETS muss die horizontale Linie (E2) die Brücke zeichnen, NIEMALS die vertikale (E1)!
        let e_vert = GlobalEdgeInputDto {
            edge_key: "VERT".to_string(),
            parent_id: "PV".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [300.0, 500.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["CV".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [300.0, 100.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: true,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };
        let e_horiz_cross = GlobalEdgeInputDto {
            edge_key: "HORIZ".to_string(),
            parent_id: "PH".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [120.0, 420.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["CH".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [480.0, 180.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: true,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_h_bridge".to_string(),
            obstacles: Vec::new(),
            edges: vec![e_horiz_cross, e_vert], // HORIZ steht bewusst VOR VERT!
            obstacle_padding_px: 10.0,
            crossing_penalty: 0.0,
            turn_penalty: 10.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });
        let out_v = res.edges.iter().find(|e| e.edge_key == "VERT").unwrap();
        let out_h = res.edges.iter().find(|e| e.edge_key == "HORIZ").unwrap();
        assert_eq!(
            out_v.bridge_arcs.len(),
            0,
            "Vertikale Linie darf bei 90°-Kreuzung NIEMALS die Brücke zeichnen!"
        );
        assert!(
            !out_h.bridge_arcs.is_empty()
                && out_h.bridge_arcs.iter().all(|b| b.orientation == "horizontal"),
            "Horizontale Linie muss die 90°-Brücke zeichnen: {:?}",
            out_h.bridge_arcs
        );

        // 2. Zwei überlappende Mehrkind-Sammelschienen auf identischer Kind-Y-Ebene müssen >= line_spacing_px getrennt sein!
        let bus_a = GlobalEdgeInputDto {
            edge_key: "BUS_A".to_string(),
            parent_id: "PA".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [200.0, 420.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["CA1".to_string(), "CA2".to_string()],
            target_anchors: vec![
                PortAnchorObbDto {
                    center: [100.0, 120.0],
                    half_extents: [35.0, 25.0],
                    rotation_deg: 0.0,
                },
                PortAnchorObbDto {
                    center: [360.0, 120.0],
                    half_extents: [35.0, 25.0],
                    rotation_deg: 0.0,
                },
            ],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };
        let bus_b = GlobalEdgeInputDto {
            edge_key: "BUS_B".to_string(),
            parent_id: "PB".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [320.0, 420.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["CB1".to_string(), "CB2".to_string()],
            target_anchors: vec![
                PortAnchorObbDto {
                    center: [220.0, 120.0],
                    half_extents: [35.0, 25.0],
                    rotation_deg: 0.0,
                },
                PortAnchorObbDto {
                    center: [480.0, 120.0],
                    half_extents: [35.0, 25.0],
                    rotation_deg: 0.0,
                },
            ],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };
        let res_bus = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_bus_sep".to_string(),
            obstacles: Vec::new(),
            edges: vec![bus_a, bus_b],
            obstacle_padding_px: 10.0,
            crossing_penalty: 1600.0,
            turn_penalty: 24.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 10.0,
        });
        let y_a = res_bus
            .edges
            .iter()
            .find(|e| e.edge_key == "BUS_A")
            .unwrap()
            .polyline_points
            .last()
            .unwrap()[1];
        let y_b = res_bus
            .edges
            .iter()
            .find(|e| e.edge_key == "BUS_B")
            .unwrap()
            .polyline_points
            .last()
            .unwrap()[1];
        assert!(
            (y_a - y_b).abs() >= 9.9,
            "Überlappende Sammelschienen BUS_A (y={}) und BUS_B (y={}) müssen >= 10 px getrennt sein!",
            y_a,
            y_b
        );
    }

    #[test]
    fn test_optimal_bus_anchor_clamps_parent_x_within_children() {
        // Parent bei x=150 liegt innerhalb der Kinder [100, 300, 500] -> optimaler Bus-Anker = 150 (gerade senkrecht!),
        // NICHT avg_x = 300!
        let e_inside = GlobalEdgeInputDto {
            edge_key: "CLAMP_IN".to_string(),
            parent_id: "P1".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [150.0, 400.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["C1".to_string(), "C2".to_string(), "C3".to_string()],
            target_anchors: vec![
                PortAnchorObbDto {
                    center: [100.0, 120.0],
                    half_extents: [35.0, 25.0],
                    rotation_deg: 0.0,
                },
                PortAnchorObbDto {
                    center: [300.0, 120.0],
                    half_extents: [35.0, 25.0],
                    rotation_deg: 0.0,
                },
                PortAnchorObbDto {
                    center: [500.0, 120.0],
                    half_extents: [35.0, 25.0],
                    rotation_deg: 0.0,
                },
            ],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };
        // Parent bei x=50 liegt links der Kinder [200, 400] -> Bus-Anker klemmt auf min_child_x = 200!
        let e_left = GlobalEdgeInputDto {
            edge_key: "CLAMP_LEFT".to_string(),
            parent_id: "P2".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [50.0, 400.0],
                half_extents: [40.0, 25.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["D1".to_string(), "D2".to_string()],
            target_anchors: vec![
                PortAnchorObbDto {
                    center: [200.0, 120.0],
                    half_extents: [35.0, 25.0],
                    rotation_deg: 0.0,
                },
                PortAnchorObbDto {
                    center: [400.0, 120.0],
                    half_extents: [35.0, 25.0],
                    rotation_deg: 0.0,
                },
            ],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_clamp".to_string(),
            obstacles: Vec::new(),
            edges: vec![e_inside, e_left],
            obstacle_padding_px: 10.0,
            crossing_penalty: 1600.0,
            turn_penalty: 24.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });

        let out_in = res.edges.iter().find(|e| e.edge_key == "CLAMP_IN").unwrap();
        let bus_in = *out_in.polyline_points.last().unwrap();
        assert!(
            (bus_in[0] - 150.0).abs() < 0.5,
            "Bus-Anker bei Parent innerhalb Kind-Spanne muss x=150 sein (nicht avg=300), war {:?}",
            bus_in
        );
        // Direkt senkrechter Stamm ohne horizontalen Versprung!
        assert!(
            out_in.polyline_points.iter().all(|p| (p[0] - 150.0).abs() < 0.5),
            "Stamm muss bei x=150 direkt senkrecht verlaufen: {:?}",
            out_in.polyline_points
        );

        let out_left = res.edges.iter().find(|e| e.edge_key == "CLAMP_LEFT").unwrap();
        let bus_left = *out_left.polyline_points.last().unwrap();
        assert!(
            (bus_left[0] - 200.0).abs() < 0.5,
            "Bus-Anker links der Kinder muss auf min_child_x=200 klemmen, war {:?}",
            bus_left
        );
    }

    #[test]
    fn test_mixed_subtree_and_sibling_connects_all_children_with_centered_parent_anchor() {
        // Reproduziert den Screenshot-Fall: Elternknoten (x=200, y=420) hat 2 Kinder —
        // Kind 1 (links, eingehängter Subbaum, höher verschoben y=140) und Kind 2 (rechts, normal y=180).
        // Beide Kinder müssen vollständig über die gemeinsame Sammelschiene verbunden sein,
        // und der Eltern-Anknüpfpunkt muss exakt mittig (x=200, y=390) sitzen!
        let edge = GlobalEdgeInputDto {
            edge_key: "P_MIX-->G_MIX".to_string(),
            parent_id: "P_MIX".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [200.0, 420.0],
                half_extents: [80.0, 30.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["C_SUB".to_string(), "C_SIB".to_string()],
            target_anchors: vec![
                PortAnchorObbDto {
                    center: [180.0, 140.0],
                    half_extents: [80.0, 30.0],
                    rotation_deg: 0.0,
                },
                PortAnchorObbDto {
                    center: [460.0, 180.0],
                    half_extents: [80.0, 30.0],
                    rotation_deg: 0.0,
                },
            ],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: false,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        };

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_mix_sub".to_string(),
            obstacles: Vec::new(),
            edges: vec![edge],
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 24.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });
        let out = &res.edges[0];
        assert!(
            (out.parent_port[0] - 200.0).abs() < 0.5 && (out.parent_anchor.x - 200.0).abs() < 0.5,
            "Ausgehender Eltern-Anknüpfpunkt muss exakt mittig bei x=200 liegen: port={:?}, anchor={:?}",
            out.parent_port,
            out.parent_anchor
        );
        assert_eq!(out.child_arrows.len(), 2);
        // Sammelschiene muss beide Kinder (x=180 und x=460) horizontal verbinden!
        assert!(
            out.branch_path.contains("180.0") && out.branch_path.contains("460.0"),
            "Gemeinsame Sammelschiene muss beide Geschwisterkinder verbinden: {}",
            out.branch_path
        );
    }

    #[test]
    fn test_horizontal_line_crossing_four_verticals_at_parent_stub_and_bus_draws_all_four_bridges() {
        // Anforderung (a): 1 horizontale Linie (bewusst edge_idx = 0!) kreuzt 4 vertikale Linien
        // exakt auf parent_stub-Höhe (y = 356, 14 px über Eltern-Oberkante y = 370).
        // Durch die unpinned parent_stub-Verschmelzung und deterministische Horizontal-Regel
        // müssen ALLE 4 Brücken vollständig erkannt und auf der horizontalen Linie gezeichnet werden!
        let mut edges: Vec<GlobalEdgeInputDto> = Vec::new();
        let mut obstacles: Vec<RoutingObstacleDto> = Vec::new();

        // Kante 0 (Horizontal): x=80 -> x=580 auf manueller Spur y=356 (exakt parent_stub-Höhe!)
        edges.push(GlobalEdgeInputDto {
            edge_key: "H_CROSS".to_string(),
            parent_id: "PH".to_string(),
            parent_anchor: PortAnchorObbDto {
                center: [80.0, 400.0],
                half_extents: [30.0, 30.0],
                rotation_deg: 0.0,
            },
            target_ids: vec!["CH".to_string()],
            target_anchors: vec![PortAnchorObbDto {
                center: [580.0, 200.0],
                half_extents: [30.0, 30.0],
                rotation_deg: 0.0,
            }],
            growth_direction: "bottom_up".to_string(),
            routing_style: "orthogonal_bus".to_string(),
            custom_waypoints: Vec::new(),
            is_pinned: true,
            ignore_obstacle_ids: Vec::new(),
            lane_offset_delta: 0.0,
            manual_lane_y: Some(356.0),
            bus_offset_delta: 0.0,
            manual_bus_y: None,
        });
        obstacles.push(RoutingObstacleDto {
            id: "PH".to_string(),
            kind: "card".to_string(),
            center: [80.0, 400.0],
            half_extents: [30.0, 30.0],
            rotation_deg: 0.0,
            padding: 12.0,
        });
        obstacles.push(RoutingObstacleDto {
            id: "CH".to_string(),
            kind: "card".to_string(),
            center: [580.0, 200.0],
            half_extents: [30.0, 30.0],
            rotation_deg: 0.0,
            padding: 12.0,
        });

        // 4 rein vertikale Kanten bei x = 180, 280, 380, 480 (Eltern-Oberkante y=370 -> parent_stub=356!)
        for (idx, &vx) in [180.0, 280.0, 380.0, 480.0].iter().enumerate() {
            let pid = format!("PV_{}", idx);
            let cid = format!("CV_{}", idx);
            edges.push(GlobalEdgeInputDto {
                edge_key: format!("V_{}", idx),
                parent_id: pid.clone(),
                parent_anchor: PortAnchorObbDto {
                    center: [vx, 400.0],
                    half_extents: [30.0, 30.0],
                    rotation_deg: 0.0,
                },
                target_ids: vec![cid.clone()],
                target_anchors: vec![PortAnchorObbDto {
                    center: [vx, 200.0],
                    half_extents: [30.0, 30.0],
                    rotation_deg: 0.0,
                }],
                growth_direction: "bottom_up".to_string(),
                routing_style: "orthogonal_bus".to_string(),
                custom_waypoints: Vec::new(),
                is_pinned: true,
                ignore_obstacle_ids: Vec::new(),
                lane_offset_delta: 0.0,
                manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
            });
            obstacles.push(RoutingObstacleDto {
                id: pid,
                kind: "card".to_string(),
                center: [vx, 400.0],
                half_extents: [30.0, 30.0],
                rotation_deg: 0.0,
                padding: 12.0,
            });
            obstacles.push(RoutingObstacleDto {
                id: cid,
                kind: "card".to_string(),
                center: [vx, 200.0],
                half_extents: [30.0, 30.0],
                rotation_deg: 0.0,
                padding: 12.0,
            });
        }

        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_4_bridges_stub".to_string(),
            obstacles,
            edges,
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 120.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });

        let h_edge = res.edges.iter().find(|e| e.edge_key == "H_CROSS").unwrap();
        assert_eq!(
            h_edge.bridge_arcs.len(),
            4,
            "Horizontale Kante auf parent_stub-Höhe muss alle 4 Brücken zeichnen (nicht verschlucken!), erhalten: {:?}",
            h_edge.bridge_arcs
        );
        assert!(
            h_edge.bridge_arcs.iter().all(|b| b.orientation == "horizontal"),
            "Alle 4 Brücken müssen horizontal orientiert sein: {:?}",
            h_edge.bridge_arcs
        );
        assert_eq!(
            h_edge.svg_path.matches(" A ").count(),
            4,
            "SVG-Pfad muss exakt 4 Brückenbögen enthalten: {}",
            h_edge.svg_path
        );
        for idx in 0..4 {
            let v = res.edges.iter().find(|e| e.edge_key == format!("V_{}", idx)).unwrap();
            assert!(
                v.bridge_arcs.is_empty(),
                "Vertikale Kante V_{} darf keine Brücke zeichnen: {:?}",
                idx,
                v.bridge_arcs
            );
        }

        // Teil 2: Mehrkind-Sammelschiene (branch_path) kreuzt 2 vertikale Kanten -> beide Brücken auf branch_path!
        let bus_res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_bus_2_bridges".to_string(),
            obstacles: Vec::new(),
            edges: vec![
                GlobalEdgeInputDto {
                    edge_key: "MULTI_BUS".to_string(),
                    parent_id: "PM".to_string(),
                    parent_anchor: PortAnchorObbDto {
                        center: [300.0, 420.0],
                        half_extents: [30.0, 30.0],
                        rotation_deg: 0.0,
                    },
                    target_ids: vec!["CM1".to_string(), "CM2".to_string()],
                    target_anchors: vec![
                        PortAnchorObbDto {
                            center: [100.0, 200.0],
                            half_extents: [30.0, 30.0],
                            rotation_deg: 0.0,
                        },
                        PortAnchorObbDto {
                            center: [500.0, 200.0],
                            half_extents: [30.0, 30.0],
                            rotation_deg: 0.0,
                        },
                    ],
                    growth_direction: "bottom_up".to_string(),
                    routing_style: "orthogonal_bus".to_string(),
                    custom_waypoints: Vec::new(),
                    is_pinned: true,
                    ignore_obstacle_ids: Vec::new(),
                    lane_offset_delta: 0.0,
                    manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
                },
                GlobalEdgeInputDto {
                    edge_key: "V_BUS_1".to_string(),
                    parent_id: "PVB1".to_string(),
                    parent_anchor: PortAnchorObbDto {
                        center: [220.0, 420.0],
                        half_extents: [25.0, 30.0],
                        rotation_deg: 0.0,
                    },
                    target_ids: vec!["CVB1".to_string()],
                    target_anchors: vec![PortAnchorObbDto {
                        center: [220.0, 140.0],
                        half_extents: [25.0, 30.0],
                        rotation_deg: 0.0,
                    }],
                    growth_direction: "bottom_up".to_string(),
                    routing_style: "orthogonal_bus".to_string(),
                    custom_waypoints: Vec::new(),
                    is_pinned: true,
                    ignore_obstacle_ids: Vec::new(),
                    lane_offset_delta: 0.0,
                    manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
                },
                GlobalEdgeInputDto {
                    edge_key: "V_BUS_2".to_string(),
                    parent_id: "PVB2".to_string(),
                    parent_anchor: PortAnchorObbDto {
                        center: [380.0, 420.0],
                        half_extents: [25.0, 30.0],
                        rotation_deg: 0.0,
                    },
                    target_ids: vec!["CVB2".to_string()],
                    target_anchors: vec![PortAnchorObbDto {
                        center: [380.0, 140.0],
                        half_extents: [25.0, 30.0],
                        rotation_deg: 0.0,
                    }],
                    growth_direction: "bottom_up".to_string(),
                    routing_style: "orthogonal_bus".to_string(),
                    custom_waypoints: Vec::new(),
                    is_pinned: true,
                    ignore_obstacle_ids: Vec::new(),
                    lane_offset_delta: 0.0,
                    manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
                },
            ],
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 120.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });
        let multi = bus_res.edges.iter().find(|e| e.edge_key == "MULTI_BUS").unwrap();
        assert_eq!(
            multi.bridge_arcs.len(),
            2,
            "Mehrkind-Sammelschiene (branch_path) muss beide Kreuzungen überbrücken: {:?}",
            multi.bridge_arcs
        );
        assert_eq!(
            multi.branch_path.matches(" A ").count(),
            2,
            "branch_path muss beide Sprungbögen enthalten: {}",
            multi.branch_path
        );
    }

    #[test]
    fn test_turn_penalty_port_clearance_and_min_jog_eliminate_micro_staircases() {
        // Anforderung (b):
        // 1) Post-Processing-Treppenglättung kollabiert einen 8-px-Mini-Versprung (< MIN_JOG_PX = 18)
        let mut stair = vec![
            [100.0, 400.0],
            [100.0, 320.0],
            [240.0, 320.0],
            [240.0, 312.0], // 8 px Mini-Versprung!
            [400.0, 312.0],
            [400.0, 220.0],
        ];
        let corr = CorridorBounds {
            min_x: 60.0,
            max_x: 440.0,
            min_y: 220.0,
            max_y: 400.0,
        };
        let empty_grid = SpatialGrid::new(160.0);
        let empty_set: HashSet<String> = HashSet::new();
        let empty_pins: HashSet<usize> = HashSet::new();
        flatten_mini_staircase_jogs(
            &mut stair,
            &empty_pins,
            &[],
            corr,
            18.0,
            &[],
            &empty_grid,
            &empty_set,
            &[],
            &empty_grid,
        );
        assert_eq!(
            stair.len(),
            4,
            "8-px-Mini-Treppe muss zu einem sauberen 4-Punkt-Z-Pfad geglättet werden: {:?}",
            stair
        );

        // 2) Globales Routing hält horizontale Spuren außerhalb der parent_stub-Port-Freistellungszone (>= 18 px)
        //    und produziert keine Mini-Versprünge (< 18 px).
        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_port_clearance".to_string(),
            obstacles: vec![
                RoutingObstacleDto {
                    id: "P_A".to_string(),
                    kind: "card".to_string(),
                    center: [120.0, 430.0],
                    half_extents: [60.0, 30.0],
                    rotation_deg: 0.0,
                    padding: 12.0,
                },
                RoutingObstacleDto {
                    id: "P_NEIGHBOR".to_string(),
                    kind: "card".to_string(),
                    center: [280.0, 430.0],
                    half_extents: [60.0, 30.0],
                    rotation_deg: 0.0,
                    padding: 12.0,
                },
                RoutingObstacleDto {
                    id: "C_A".to_string(),
                    kind: "card".to_string(),
                    center: [440.0, 210.0],
                    half_extents: [60.0, 30.0],
                    rotation_deg: 0.0,
                    padding: 12.0,
                },
            ],
            edges: vec![GlobalEdgeInputDto {
                edge_key: "E_CLEAR".to_string(),
                parent_id: "P_A".to_string(),
                parent_anchor: PortAnchorObbDto {
                    center: [120.0, 430.0],
                    half_extents: [60.0, 30.0],
                    rotation_deg: 0.0,
                },
                target_ids: vec!["C_A".to_string()],
                target_anchors: vec![PortAnchorObbDto {
                    center: [440.0, 210.0],
                    half_extents: [60.0, 30.0],
                    rotation_deg: 0.0,
                }],
                growth_direction: "bottom_up".to_string(),
                routing_style: "orthogonal_bus".to_string(),
                custom_waypoints: Vec::new(),
                is_pinned: false,
                ignore_obstacle_ids: Vec::new(),
                lane_offset_delta: 0.0,
                manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
            }],
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 120.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });
        let out = &res.edges[0];
        assert_eq!(
            out.polyline_points.len(),
            4,
            "Kante im freien Kanal muss ein knickarmer 4-Punkt-Z-Pfad ohne Treppe sein: {:?}",
            out.polyline_points
        );
        // Eltern-Oberkante = 400, Kind-Unterkante = 240 -> Port-Freistellung >= 18 px => y in [258, 382]
        let horiz_y = out.polyline_points[1][1];
        assert!(
            horiz_y >= 258.0 - 0.5 && horiz_y <= 382.0 + 0.5,
            "Horizontale Spur ({:.1}) muss außerhalb der 18-px-Port-Freistellungszone [258, 382] liegen!",
            horiz_y
        );
    }

    #[test]
    fn test_manual_lane_offset_and_manual_lane_y_shift_global_edge_without_extra_kinks() {
        // Anforderung (e): Manuelle Linienhöhe (lane_offset_delta / manual_lane_y) verschiebt
        // das horizontale Segment im globalen A*-Router exakt & ohne zusätzliche Knicke.
        let make_req = |delta: f64, manual_y: Option<f64>| GlobalRoutingRequest {
            document_id: "doc_manual_lane".to_string(),
            obstacles: Vec::new(),
            edges: vec![GlobalEdgeInputDto {
                edge_key: "E_MAN".to_string(),
                parent_id: "P1".to_string(),
                parent_anchor: PortAnchorObbDto {
                    center: [120.0, 440.0],
                    half_extents: [60.0, 30.0],
                    rotation_deg: 0.0,
                },
                target_ids: vec!["C1".to_string()],
                target_anchors: vec![PortAnchorObbDto {
                    center: [420.0, 200.0],
                    half_extents: [60.0, 30.0],
                    rotation_deg: 0.0,
                }],
                growth_direction: "bottom_up".to_string(),
                routing_style: "orthogonal_bus".to_string(),
                custom_waypoints: Vec::new(),
                is_pinned: delta.abs() > 0.1 || manual_y.is_some(),
                ignore_obstacle_ids: Vec::new(),
                lane_offset_delta: delta,
                manual_lane_y: manual_y,
                bus_offset_delta: 0.0,
                manual_bus_y: None,
            }],
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 120.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        };

        let base_res = route_global_edges(&make_req(0.0, None));
        let base_pts = &base_res.edges[0].polyline_points;
        assert_eq!(base_pts.len(), 4);
        let base_y = base_pts[1][1];

        // 1. Relativer Versatz lane_offset_delta = -28 px
        let delta_res = route_global_edges(&make_req(-28.0, None));
        let delta_pts = &delta_res.edges[0].polyline_points;
        assert_eq!(
            delta_pts.len(),
            4,
            "Manuelle lane_offset_delta darf keine Extraknicke erzeugen: {:?}",
            delta_pts
        );
        assert!(
            (delta_pts[1][1] - (base_y - 28.0)).abs() < 0.5
                && (delta_pts[2][1] - (base_y - 28.0)).abs() < 0.5,
            "Erwartete verschobene Höhe {:.1}, erhalten {:?}",
            base_y - 28.0,
            delta_pts
        );

        // 2. Direkte Zielhöhe manual_lane_y = 285.0
        let direct_res = route_global_edges(&make_req(0.0, Some(285.0)));
        let direct_pts = &direct_res.edges[0].polyline_points;
        assert_eq!(
            direct_pts.len(),
            4,
            "manual_lane_y muss einen knickfreien 4-Punkt-Z-Pfad liefern: {:?}",
            direct_pts
        );
        assert!(
            (direct_pts[1][1] - 285.0).abs() < 0.5 && (direct_pts[2][1] - 285.0).abs() < 0.5,
            "Erwartete direkte Höhe 285.0, erhalten {:?}",
            direct_pts
        );

        // 3. Mehrkind-Kante mit geradem Stamm: lane_offset_delta = -20 verschiebt Sammelschiene bus_y direkt
        let make_multi = |delta: f64| GlobalRoutingRequest {
            document_id: "doc_manual_bus".to_string(),
            obstacles: Vec::new(),
            edges: vec![GlobalEdgeInputDto {
                edge_key: "E_MBUS".to_string(),
                parent_id: "PM".to_string(),
                parent_anchor: PortAnchorObbDto {
                    center: [260.0, 440.0],
                    half_extents: [60.0, 30.0],
                    rotation_deg: 0.0,
                },
                target_ids: vec!["CM1".to_string(), "CM2".to_string()],
                target_anchors: vec![
                    PortAnchorObbDto {
                        center: [120.0, 200.0],
                        half_extents: [50.0, 30.0],
                        rotation_deg: 0.0,
                    },
                    PortAnchorObbDto {
                        center: [400.0, 200.0],
                        half_extents: [50.0, 30.0],
                        rotation_deg: 0.0,
                    },
                ],
                growth_direction: "bottom_up".to_string(),
                routing_style: "orthogonal_bus".to_string(),
                custom_waypoints: Vec::new(),
                is_pinned: delta.abs() > 0.1,
                ignore_obstacle_ids: Vec::new(),
                lane_offset_delta: delta,
                manual_lane_y: None,
            bus_offset_delta: 0.0,
            manual_bus_y: None,
            }],
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 120.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        };
        let mb_base = route_global_edges(&make_multi(0.0));
        let mb_shift = route_global_edges(&make_multi(30.0));
        let y0 = mb_base.edges[0].polyline_points.last().unwrap()[1];
        let y1 = mb_shift.edges[0].polyline_points.last().unwrap()[1];
        assert!(
            (y1 - (y0 + 30.0)).abs() < 0.5,
            "Sammelschiene bus_y muss sich um +30 px verschieben (war {:.1} -> {:.1})",
            y0,
            y1
        );
    }

    #[test]
    fn test_auto_align_merges_trunk_and_multi_child_bus_when_offset_within_snap() {
        // Anforderung 3a: Seitlich versetztes Elternteil (x=80, Oberkante y=340) mit 2 Kindern
        // (x=280 und x=480, Unterkante y=240 -> bus_y = 254).
        // Ohne Auto-Align ergäbe ein Stamm bei y=260 einen 6-px-Versprung (<= EDGE_ALIGN_SNAP_PX = 10).
        // Durch Auto-Align verschmelzen Stamm und Sammelschiene auf exakt eine gerade Linie!
        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_align_trunk_bus".to_string(),
            obstacles: Vec::new(),
            edges: vec![GlobalEdgeInputDto {
                edge_key: "E_ALIGN".to_string(),
                parent_id: "P_SIDE".to_string(),
                parent_anchor: PortAnchorObbDto {
                    center: [80.0, 370.0],
                    half_extents: [50.0, 30.0],
                    rotation_deg: 0.0,
                },
                target_ids: vec!["C1".to_string(), "C2".to_string()],
                target_anchors: vec![
                    PortAnchorObbDto {
                        center: [280.0, 210.0],
                        half_extents: [50.0, 30.0],
                        rotation_deg: 0.0,
                    },
                    PortAnchorObbDto {
                        center: [480.0, 210.0],
                        half_extents: [50.0, 30.0],
                        rotation_deg: 0.0,
                    },
                ],
                growth_direction: "bottom_up".to_string(),
                routing_style: "orthogonal_bus".to_string(),
                custom_waypoints: Vec::new(),
                is_pinned: false,
                ignore_obstacle_ids: Vec::new(),
                lane_offset_delta: 0.0,
                // Trunk liegt 6 px unterhalb von bus_y (254 + 6 = 260 <= 10 px Snap-Schwelle)
                manual_lane_y: Some(260.0),
                bus_offset_delta: 0.0,
                manual_bus_y: None,
            }],
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 120.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        });

        let out = &res.edges[0];
        let pts = &out.polyline_points;
        assert_eq!(
            pts.len(),
            3,
            "Stamm und Sammelschiene müssen zu einer geraden Linie ohne Mini-Versprung (3 Punkte: Port -> Ecke -> Bus-Anker) verschmelzen: {:?}",
            pts
        );
        let y_aligned = pts[1][1];
        assert!(
            (pts[2][1] - y_aligned).abs() < 0.5,
            "Horizontale Stammlinie und Bus-Eintritt müssen exakt auf derselben Y-Höhe liegen: {:?}",
            pts
        );
        // Auch branch_path muss exakt auf derselben Y-Höhe liegen
        let expected_y_str = format!("{:.1}", y_aligned);
        assert!(
            out.branch_path.contains(&expected_y_str),
            "Sammelschiene branch_path muss ebenfalls auf y={} liegen: {}",
            expected_y_str,
            out.branch_path
        );
    }

    #[test]
    fn test_manual_bus_y_shifts_multi_child_bus_with_laterally_offset_parent() {
        // Anforderung 3b: Manuelle Sammelschienen-Höhe (manual_bus_y & bus_offset_delta) funktioniert
        // auch bei seitlich versetztem Elternteil!
        let make_req = |bus_delta: f64, manual_bus: Option<f64>| GlobalRoutingRequest {
            document_id: "doc_manual_bus_side".to_string(),
            obstacles: Vec::new(),
            edges: vec![GlobalEdgeInputDto {
                edge_key: "E_BUS_SIDE".to_string(),
                parent_id: "P_LEFT".to_string(),
                parent_anchor: PortAnchorObbDto {
                    center: [80.0, 440.0],
                    half_extents: [50.0, 30.0],
                    rotation_deg: 0.0,
                },
                target_ids: vec!["C1".to_string(), "C2".to_string()],
                target_anchors: vec![
                    PortAnchorObbDto {
                        center: [280.0, 200.0],
                        half_extents: [50.0, 30.0],
                        rotation_deg: 0.0,
                    },
                    PortAnchorObbDto {
                        center: [480.0, 200.0],
                        half_extents: [50.0, 30.0],
                        rotation_deg: 0.0,
                    },
                ],
                growth_direction: "bottom_up".to_string(),
                routing_style: "orthogonal_bus".to_string(),
                custom_waypoints: Vec::new(),
                is_pinned: true,
                ignore_obstacle_ids: Vec::new(),
                lane_offset_delta: 0.0,
                manual_lane_y: None,
                bus_offset_delta: bus_delta,
                manual_bus_y: manual_bus,
            }],
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 120.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 8.0,
        };

        // 1) Direkte manual_bus_y = 305.0 (im Korridor [230, 410])
        let res_direct = route_global_edges(&make_req(0.0, Some(305.0)));
        let out_direct = &res_direct.edges[0];
        let end_pt = *out_direct.polyline_points.last().unwrap();
        assert!(
            (end_pt[1] - 305.0).abs() < 0.5,
            "Bus-Eintritt muss bei manual_bus_y=305.0 liegen, erhalten {:?}",
            end_pt
        );
        assert!(
            out_direct.branch_path.contains("305.0"),
            "branch_path muss die manuelle Sammelschienen-Höhe 305.0 nutzen: {}",
            out_direct.branch_path
        );

        // 2) Relatives bus_offset_delta = +40.0
        let res_base = route_global_edges(&make_req(0.0, None));
        let base_bus_y = res_base.edges[0].polyline_points.last().unwrap()[1];
        let res_delta = route_global_edges(&make_req(40.0, None));
        let shifted_bus_y = res_delta.edges[0].polyline_points.last().unwrap()[1];
        assert!(
            (shifted_bus_y - (base_bus_y + 40.0)).abs() < 0.5,
            "bus_offset_delta=+40 muss bus_y um +40 px verschieben (war {:.1} -> {:.1})",
            base_bus_y,
            shifted_bus_y
        );
    }

    #[test]
    fn test_auto_align_never_merges_overlapping_foreign_edges_preserves_line_spacing() {
        // Anforderung 3c: Zwei überlappende horizontale Kanten im selben X-Bereich dürfen niemals
        // durch Auto-Align auf dieselbe Y-Höhe verschmolzen werden – Mindestabstand line_spacing_px = 10 px bleibt gewahrt!
        let res = route_global_edges(&GlobalRoutingRequest {
            document_id: "doc_no_merge_overlap".to_string(),
            obstacles: Vec::new(),
            edges: vec![
                // Kante 1: Mehrkind-Kante, Stamm bei y=260, Bus bei y=254 (6 px Differenz <= 10 px)
                GlobalEdgeInputDto {
                    edge_key: "E_MULTI".to_string(),
                    parent_id: "P1".to_string(),
                    parent_anchor: PortAnchorObbDto {
                        center: [80.0, 420.0],
                        half_extents: [40.0, 30.0],
                        rotation_deg: 0.0,
                    },
                    target_ids: vec!["C1A".to_string(), "C1B".to_string()],
                    target_anchors: vec![
                        PortAnchorObbDto {
                            center: [280.0, 210.0],
                            half_extents: [40.0, 30.0],
                            rotation_deg: 0.0,
                        },
                        PortAnchorObbDto {
                            center: [480.0, 210.0],
                            half_extents: [40.0, 30.0],
                            rotation_deg: 0.0,
                        },
                    ],
                    growth_direction: "bottom_up".to_string(),
                    routing_style: "orthogonal_bus".to_string(),
                    custom_waypoints: Vec::new(),
                    is_pinned: false,
                    ignore_obstacle_ids: Vec::new(),
                    lane_offset_delta: 0.0,
                    manual_lane_y: Some(264.0),
                    bus_offset_delta: 0.0,
                    manual_bus_y: None,
                },
                // Kante 2 (Fremdkante): überlappend im X-Bereich [120, 440] auf exakt y=264.0
                // bzw. exakt auf der Ziel-Höhe y=254.0, sodass Auto-Align dorthin blockiert ist!
                GlobalEdgeInputDto {
                    edge_key: "E_FOREIGN".to_string(),
                    parent_id: "P2".to_string(),
                    parent_anchor: PortAnchorObbDto {
                        center: [120.0, 420.0],
                        half_extents: [40.0, 30.0],
                        rotation_deg: 0.0,
                    },
                    target_ids: vec!["C2".to_string()],
                    target_anchors: vec![PortAnchorObbDto {
                        center: [440.0, 210.0],
                        half_extents: [40.0, 30.0],
                        rotation_deg: 0.0,
                    }],
                    growth_direction: "bottom_up".to_string(),
                    routing_style: "orthogonal_bus".to_string(),
                    custom_waypoints: Vec::new(),
                    is_pinned: true,
                    ignore_obstacle_ids: Vec::new(),
                    lane_offset_delta: 0.0,
                    manual_lane_y: Some(274.0),
                    bus_offset_delta: 0.0,
                    manual_bus_y: None,
                },
            ],
            obstacle_padding_px: 12.0,
            crossing_penalty: 1600.0,
            turn_penalty: 120.0,
            enable_bridges: true,
            bridge_style: "arc".to_string(),
            bridge_radius: 5.5,
            line_spacing_px: 10.0,
        });

        let e_multi = res.edges.iter().find(|e| e.edge_key == "E_MULTI").unwrap();
        let e_foreign = res.edges.iter().find(|e| e.edge_key == "E_FOREIGN").unwrap();

        let horiz_ys = |pts: &[[f64; 2]]| -> Vec<(f64, f64, f64)> {
            pts.windows(2)
                .filter(|w| (w[0][1] - w[1][1]).abs() < 0.5 && (w[0][0] - w[1][0]).abs() > 2.0)
                .map(|w| (w[0][1], w[0][0].min(w[1][0]), w[0][0].max(w[1][0])))
                .collect()
        };

        let multi_hs = horiz_ys(&e_multi.polyline_points);
        let foreign_hs = horiz_ys(&e_foreign.polyline_points);
        assert!(!multi_hs.is_empty() && !foreign_hs.is_empty());

        for &(y1, a1, b1) in &multi_hs {
            for &(y2, a2, b2) in &foreign_hs {
                let overlaps_x = b1.min(b2) > a1.max(a2) - 2.0;
                if overlaps_x {
                    assert!(
                        (y1 - y2).abs() >= 10.0 - 0.5,
                        "Überlappende fremde Horizontalsegmente dürfen niemals < line_spacing (10 px) Abstand haben: y1={:.1} ([{:.0},{:.0}]) vs y2={:.1} ([{:.0},{:.0}])",
                        y1,
                        a1,
                        b1,
                        y2,
                        a2,
                        b2
                    );
                }
            }
        }
    }
}
