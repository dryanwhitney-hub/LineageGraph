#!/usr/bin/env python3
"""
LineageGraph Zero-PII AI Layout Reference Optimizer (Stufe 1)

Optimiert eine aus LineageGraph exportierte `.lgai.json`-Datei für große
Stammbäume (300-1.000+ Kacheln) innerhalb einer oder mehrerer unterschiedlich
großer Baum-Silhouetten (oder vorgegebener Außenformen).

Regeln:
  - Alle Kacheln bleiben aufrecht (0°).
  - Strikte Einhaltung der Außenkontur (0 Out-of-Bounds).
  - Kollisionsfrei mit Mindestabstand (0 Overlaps).
  - Kreuzungsarme Sortierung (Barycenter-Sweep) + orthogonale Edge-Waypoints.
  - Geringe Abstände zu direkten Nachfahren.
  - Gepinnte Elemente (`isPinned: true`) bleiben unverändert.

Empfohlene Abhängigkeiten:
  pip install shapely networkx numpy scipy
(Läuft im Fallback-Modus auch nur mit Python-Standardbibliothek, für komplexe
SVG-Konturen wird `shapely` empfohlen.)
"""

from __future__ import annotations

import argparse
import json
import math
from collections import defaultdict
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

try:
    from shapely.geometry import LineString, Polygon, box as shapely_box
    HAS_SHAPELY = True
except ImportError:
    HAS_SHAPELY = False


# =============================================================================
# Geometrie-Hilfsfunktionen (Polygon-Silhouetten, Schnitte, Containment)
# =============================================================================


def make_tree_silhouette_norm(
    u_min: float,
    u_max: float,
    v_min: float,
    v_max: float,
    crown_samples: int = 36,
) -> List[List[float]]:
    """Erzeugt eine organische Baum-Silhouette (Stamm unten, runde Krone oben)
    in normierten Koordinaten [u, v] in [0, 1]."""
    u_mid = (u_min + u_max) * 0.5
    w = max(0.06, u_max - u_min)
    h = max(0.10, v_max - v_min)

    trunk_half_w = w * 0.14
    trunk_top_v = v_min + h * 0.78
    crown_cy = v_min + h * 0.42
    crown_rx = w * 0.48
    crown_ry = h * 0.41

    pts: List[List[float]] = [
        [round(u_mid - trunk_half_w, 5), round(v_max, 5)],
        [round(u_mid - trunk_half_w * 0.85, 5), round(trunk_top_v, 5)],
    ]

    # Kronenbogen im Uhrzeigersinn von links-unten über oben nach rechts-unten
    start_deg = 148.0
    end_deg = 392.0  # = +32°
    for i in range(crown_samples + 1):
        t = i / crown_samples
        deg = start_deg + (end_deg - start_deg) * t
        rad = math.radians(deg)
        # Leichte organische Kronen-Welligkeit
        lobe = 1.0 + 0.045 * math.sin(t * math.pi * 5.0)
        u = u_mid + crown_rx * lobe * math.cos(rad)
        v = crown_cy + crown_ry * lobe * math.sin(rad)
        u = max(u_min, min(u_max, u))
        v = max(v_min, min(v_max, v))
        pts.append([round(u, 5), round(v, 5)])

    pts.append([round(u_mid + trunk_half_w * 0.85, 5), round(trunk_top_v, 5)])
    pts.append([round(u_mid + trunk_half_w, 5), round(v_max, 5)])
    return pts


def shape_to_world_polygon(shape: Dict[str, Any], canvas: Dict[str, float]) -> List[Tuple[float, float]]:
    kind = shape.get("kind")
    cx0 = float(canvas.get("x", 0.0))
    cy0 = float(canvas.get("y", 0.0))
    cw = float(canvas.get("width", 1600.0))
    ch = float(canvas.get("height", 1200.0))

    if kind == "polygon":
        return [(cx0 + p[0] * cw, cy0 + p[1] * ch) for p in shape.get("points", [])]

    if kind == "circle_sector":
        wcx = cx0 + float(shape["cx"]) * cw
        wcy = cy0 + float(shape["cy"]) * ch
        base = min(cw, ch)
        r_out = max(4.0, float(shape["outer_radius"]) * base)
        steps = 48
        return [
            (wcx + r_out * math.cos(2.0 * math.pi * i / steps),
             wcy + r_out * math.sin(2.0 * math.pi * i / steps))
            for i in range(steps)
        ]

    # Fallback für svg_path: M/L-Stützpunkte extrahieren
    d = str(shape.get("d", ""))
    vb = shape.get("view_box") or [0.0, 0.0, 1.0, 1.0]
    vx, vy, vw, vh = [float(x) for x in vb]
    vw = vw if vw > 0 else 1.0
    vh = vh if vh > 0 else 1.0
    nums: List[float] = []
    buf = ""
    for ch_c in d:
        if ch_c.isdigit() or ch_c in ".+-eE":
            buf += ch_c
        else:
            if buf:
                try:
                    nums.append(float(buf))
                except ValueError:
                    pass
                buf = ""
    if buf:
        try:
            nums.append(float(buf))
        except ValueError:
            pass
    pts = []
    for i in range(0, len(nums) - 1, 2):
        u = (nums[i] - vx) / vw
        v = (nums[i + 1] - vy) / vh
        pts.append((cx0 + u * cw, cy0 + v * ch))
    return pts


def point_in_polygon(px: float, py: float, poly: List[Tuple[float, float]]) -> bool:
    if len(poly) < 3:
        return True
    inside = False
    j = len(poly) - 1
    for i in range(len(poly)):
        xi, yi = poly[i]
        xj, yj = poly[j]
        if ((yi > py) != (yj > py)) and (px < (xj - xi) * (py - yi) / ((yj - yi) + 1e-12) + xi):
            inside = not inside
        j = i
    return inside


def horizontal_span_at_y(poly: List[Tuple[float, float]], y: float) -> Optional[Tuple[float, float]]:
    """Berechnet das breiteste horizontale Intervall [x_left, x_right] innerhalb des Polygons bei Höhe y."""
    xs: List[float] = []
    n = len(poly)
    for i in range(n):
        x1, y1 = poly[i]
        x2, y2 = poly[(i + 1) % n]
        if (y1 <= y < y2) or (y2 <= y < y1):
            t = (y - y1) / ((y2 - y1) + 1e-12)
            xs.append(x1 + t * (x2 - x1))
    if len(xs) < 2:
        return None
    xs.sort()
    best_span: Optional[Tuple[float, float]] = None
    best_w = -1.0
    for i in range(0, len(xs) - 1, 2):
        w = xs[i + 1] - xs[i]
        if w > best_w:
            best_w = w
            best_span = (xs[i], xs[i + 1])
    return best_span


def safe_chord_for_band(
    poly: List[Tuple[float, float]], y_top: float, y_bot: float, margin: float
) -> Optional[Tuple[float, float]]:
    """Schnittmenge der horizontalen Spannen am oberen, mittleren und unteren Rand einer Zeile."""
    spans = []
    for y in (y_top + 1.0, (y_top + y_bot) * 0.5, y_bot - 1.0):
        sp = horizontal_span_at_y(poly, y)
        if sp is None:
            return None
        spans.append(sp)
    x_left = max(s[0] for s in spans) + margin
    x_right = min(s[1] for s in spans) - margin
    if x_right <= x_left:
        return None
    return (x_left, x_right)


def rect_inside_poly(x: float, y: float, w: float, h: float, poly: List[Tuple[float, float]]) -> bool:
    if HAS_SHAPELY and len(poly) >= 3:
        p = Polygon(poly)
        if not p.is_valid:
            p = p.buffer(0)
        return p.contains(shapely_box(x + 0.5, y + 0.5, x + w - 0.5, y + h - 0.5))
    return all(
        point_in_polygon(cx, cy, poly)
        for cx, cy in ((x + 0.5, y + 0.5), (x + w - 0.5, y + 0.5),
                       (x + w - 0.5, y + h - 0.5), (x + 0.5, y + h - 0.5))
    )


def segments_cross(a1: Tuple[float, float], a2: Tuple[float, float],
                   b1: Tuple[float, float], b2: Tuple[float, float]) -> bool:
    if (abs(a1[0] - b1[0]) < 1.0 and abs(a1[1] - b1[1]) < 1.0) or \
       (abs(a1[0] - b2[0]) < 1.0 and abs(a1[1] - b2[1]) < 1.0) or \
       (abs(a2[0] - b1[0]) < 1.0 and abs(a2[1] - b1[1]) < 1.0) or \
       (abs(a2[0] - b2[0]) < 1.0 and abs(a2[1] - b2[1]) < 1.0):
        return False

    def orient(p, q, r):
        return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])

    return (orient(a1, a2, b1) * orient(a1, a2, b2) < -1e-6) and \
           (orient(b1, b2, a1) * orient(b1, b2, a2) < -1e-6)


# =============================================================================
# Kern-Optimierung
# =============================================================================


def optimize_envelope(envelope: Dict[str, Any], force_generate_trees: bool = False) -> Dict[str, Any]:
    rules = envelope.get("rules", {})
    gap = max(6.0, float(rules.get("minCardGapPx", 10.0)))
    respect_pins = bool(rules.get("respectPinnedElements", True))
    rigid_subtrees = bool(rules.get("treatSubtreesAsRigidBlocks", False))
    scale_range = rules.get("allowedSubtreeScaleRange", [0.75, 1.15])
    min_scale = max(0.35, float(scale_range[0]))
    max_scale = min(1.5, float(scale_range[1]))

    canvas = dict(envelope.get("canvas", {"x": 0, "y": 0, "width": 2400, "height": 1800, "growthDirection": "bottom_up"}))
    growth = canvas.get("growthDirection", "bottom_up")

    nodes = envelope.get("nodes", [])
    groups = envelope.get("groups", [])
    subtrees = envelope.get("subtrees", [])
    edges = envelope.get("edges", [])

    node_by_id = {n["id"]: n for n in nodes}
    group_by_id = {g["id"]: g for g in groups}
    subtree_by_id = {s["id"]: s for s in subtrees}
    master_st_id = next((s["id"] for s in subtrees if s.get("displayMode") == "master"), "st1")

    def resolve_subtree_local_box(st_id: str) -> Tuple[float, float, float, float, float, float]:
        st = subtree_by_id.get(st_id)
        if st and st.get("localBox"):
            lb = st["localBox"]
            if float(lb.get("w", 0)) > 1.0 and float(lb.get("h", 0)) > 1.0:
                piv = st.get("pivot") or [float(lb["x"]) + float(lb["w"]) * 0.5, float(lb["y"]) + float(lb["h"]) * 0.5]
                return (float(lb["x"]), float(lb["y"]), float(lb["w"]), float(lb["h"]), float(piv[0]), float(piv[1]))
        st_nodes = [n for n in nodes if n["ownerSubtreeId"] == st_id]
        if st_nodes:
            min_x = min(float(n["currentPos"]["x"]) for n in st_nodes)
            min_y = min(float(n["currentPos"]["y"]) for n in st_nodes)
            max_x = max(float(n["currentPos"]["x"]) + float(n["w"]) * float(n["currentPos"].get("scale", 1.0)) for n in st_nodes)
            max_y = max(float(n["currentPos"]["y"]) + float(n["h"]) * float(n["currentPos"].get("scale", 1.0)) for n in st_nodes)
            w, h = max(1.0, max_x - min_x), max(1.0, max_y - min_y)
            return (min_x, min_y, w, h, min_x + w * 0.5, min_y + h * 0.5)
        return (0.0, 0.0, 260.0, 180.0, 130.0, 90.0)

    # Subtree-Partitionierung ermitteln (entweder mehrere Stämme oder ein Gesamtbaum)
    owner_groups: Dict[str, List[Dict[str, Any]]] = defaultdict(list)
    for g in groups:
        owner_groups[g["ownerSubtreeId"]].append(g)

    active_subtree_ids = [
        st["id"] for st in subtrees
        if owner_groups.get(st["id"]) or (rigid_subtrees and st.get("displayMode") != "master" and st.get("localBox"))
    ]
    if not active_subtree_ids and groups:
        active_subtree_ids = sorted(owner_groups.keys())

    # Außenformen vorbereiten (vorhandene nutzen oder proportionale Baum-Silhouetten erzeugen)
    existing_shapes = envelope.get("outerShapes", [])
    outer_shapes_out: List[Dict[str, Any]] = []

    if existing_shapes and not force_generate_trees:
        outer_shapes_out = json.loads(json.dumps(existing_shapes))
    else:
        # Pro Stamm eine proportional zur Personenanzahl bzw. Blockgröße bemessene Baum-Silhouette erzeugen
        weights = []
        total_area_needed = 0.0
        for st_id in active_subtree_ids:
            if rigid_subtrees and st_id != master_st_id:
                _, _, bw, bh, _, _ = resolve_subtree_local_box(st_id)
                area = max((bw + gap * 4.0) * (bh + gap * 4.0) * 1.85, 80000.0)
            else:
                st_nodes = [n for n in nodes if n["ownerSubtreeId"] == st_id]
                area = sum((n["w"] + gap) * (n["h"] + gap) for n in st_nodes)
            total_area_needed += max(area, 40000.0)
            weights.append(math.sqrt(max(area, 40000.0)))

        # Sicherstellen, dass die Canvas-Fläche groß genug für 0 Overlaps bei ~65% Füllgrad ist
        min_canvas_area = total_area_needed / 0.42
        cur_area = float(canvas["width"]) * float(canvas["height"])
        if cur_area < min_canvas_area:
            factor = math.sqrt(min_canvas_area / max(1.0, cur_area))
            canvas["width"] = round(float(canvas["width"]) * factor, 1)
            canvas["height"] = round(float(canvas["height"]) * factor, 1)
            envelope["canvas"] = canvas

        total_w = sum(weights) or 1.0
        n_trees = max(1, len(active_subtree_ids))
        pad_u = 0.03
        usable_u = 1.0 - pad_u * (n_trees + 1)
        cursor_u = pad_u

        for idx, st_id in enumerate(active_subtree_ids):
            frac = weights[idx] / total_w
            span_u = max(0.14, usable_u * frac)
            u_min = cursor_u
            u_max = min(0.98, u_min + span_u)
            cursor_u = u_max + pad_u

            # Unterschiedliche Baumhöhen proportional zum Anteil (kleinere Stämme etwas kompakter)
            height_ratio = 0.65 + 0.30 * (weights[idx] / max(weights))
            v_max = 0.96
            v_min = max(0.04, v_max - height_ratio)

            poly_norm = make_tree_silhouette_norm(u_min, u_max, v_min, v_max)
            outer_shapes_out.append({
                "id": f"z_tree_{idx + 1}",
                "assignedSubtreeIds": [st_id],
                "targetFillRatio": 0.68,
                "shape": {"kind": "polygon", "points": poly_norm},
            })

    # Mapping Subtree -> Zielform
    shape_by_id = {z["id"]: z for z in outer_shapes_out}
    zone_for_subtree: Dict[str, Dict[str, Any]] = {}
    for z in outer_shapes_out:
        for st_id in z.get("assignedSubtreeIds", []):
            zone_for_subtree[st_id] = z
    for idx, st_id in enumerate(active_subtree_ids):
        if st_id not in zone_for_subtree and outer_shapes_out:
            zone_for_subtree[st_id] = outer_shapes_out[idx % len(outer_shapes_out)]

    # Platzierungs-Ergebnisse sammeln
    subtree_placements: List[Dict[str, Any]] = []
    group_placements: List[Dict[str, Any]] = []
    node_placements: List[Dict[str, Any]] = []
    node_final_box: Dict[str, Tuple[float, float, float, float]] = {}

    for n in nodes:
        if n.get("isPinned") and respect_pins:
            sc = max(0.1, float(n["currentPos"].get("scale", 1.0)))
            node_final_box[n["id"]] = (
                float(n["currentPos"]["x"]),
                float(n["currentPos"]["y"]),
                float(n["w"]) * sc,
                float(n["h"]) * sc,
            )

    # Jeden Stamm einzeln in seine zugewiesene Baum-Silhouette packen
    for st_id in active_subtree_ids:
        z = zone_for_subtree.get(st_id)
        if not z:
            continue
        poly = shape_to_world_polygon(z["shape"], canvas)
        if len(poly) < 3:
            continue

        ys = [p[1] for p in poly]
        poly_min_y, poly_max_y = min(ys), max(ys)

        # Starre Subtree-Blöcke ausschließlich über subtreePlacements bewegen/skalieren
        if rigid_subtrees and st_id != master_st_id:
            st_spec = subtree_by_id.get(st_id, {})
            lb_x, lb_y, lb_w, lb_h, piv_x, piv_y = resolve_subtree_local_box(st_id)
            if st_spec.get("isPinned") and respect_pins:
                cur_x = float(st_spec.get("currentX", 0.0))
                cur_y = float(st_spec.get("currentY", 0.0))
                cur_sc = max(0.1, float(st_spec.get("currentScale", 1.0)))
                for n in nodes:
                    if n["ownerSubtreeId"] == st_id:
                        wx = piv_x + cur_x + (float(n["currentPos"]["x"]) - piv_x) * cur_sc
                        wy = piv_y + cur_y + (float(n["currentPos"]["y"]) - piv_y) * cur_sc
                        nsc = float(n["currentPos"].get("scale", 1.0)) * cur_sc
                        node_final_box[n["id"]] = (wx, wy, float(n["w"]) * nsc, float(n["h"]) * nsc)
                continue

            lcx, lcy = lb_x + lb_w * 0.5, lb_y + lb_h * 0.5
            xs = [p[0] for p in poly]
            poly_min_x, poly_max_x = min(xs), max(xs)
            chosen: Optional[Tuple[float, float, float]] = None
            for step in range(13):
                t = step / 12.0
                s = max(0.3, min(max_scale, max(min_scale, min(max_scale, 1.0)) * (1.0 - t) + min_scale * t))
                sw, sh = lb_w * s, lb_h * s
                for si in range(37):
                    frac_y = si / 36.0
                    y_top = poly_min_y + gap + frac_y * max(0.0, poly_max_y - poly_min_y - sh - gap * 2.0)
                    y_bot = y_top + sh
                    if y_bot > poly_max_y - gap:
                        continue
                    chord = safe_chord_for_band(poly, y_top, y_bot, margin=gap)
                    if chord and (chord[1] - chord[0]) >= sw:
                        chosen = ((chord[0] + chord[1]) * 0.5, y_top + sh * 0.5, s)
                        break
                if chosen is not None:
                    break

            if chosen is None:
                fit_s = max(0.3, min(max_scale, min((poly_max_x - poly_min_x - gap * 2.0) / max(1.0, lb_w),
                                                    (poly_max_y - poly_min_y - gap * 2.0) / max(1.0, lb_h))))
                target_cx, target_cy, final_scale = (poly_min_x + poly_max_x) * 0.5, (poly_min_y + poly_max_y) * 0.5, fit_s
            else:
                target_cx, target_cy, final_scale = chosen

            tx = target_cx - piv_x - (lcx - piv_x) * final_scale
            ty = target_cy - piv_y - (lcy - piv_y) * final_scale
            subtree_placements.append({
                "id": st_id,
                "targetZoneId": z["id"],
                "x": round(tx, 2),
                "y": round(ty, 2),
                "scale": round(final_scale, 3),
                "rotationDeg": 0.0,
            })
            for n in nodes:
                if n["ownerSubtreeId"] == st_id:
                    wx = piv_x + tx + (float(n["currentPos"]["x"]) - piv_x) * final_scale
                    wy = piv_y + ty + (float(n["currentPos"]["y"]) - piv_y) * final_scale
                    nsc = float(n["currentPos"].get("scale", 1.0)) * final_scale
                    node_final_box[n["id"]] = (wx, wy, float(n["w"]) * nsc, float(n["h"]) * nsc)
            continue

        st_groups = owner_groups[st_id]
        by_level: Dict[int, List[Dict[str, Any]]] = defaultdict(list)
        for g in st_groups:
            by_level[int(g["level"])].append(g)

        levels_sorted = sorted(by_level.keys())
        # Barycenter-Sortierung je Ebene für minimale Kreuzungen
        node_order_x: Dict[str, float] = {}

        # Versuchsschleife über moderaten Skalierungsfaktor, bis alles kollisionsfrei in die Kontur passt
        placed_for_st = False
        chosen_scale = 1.0
        for candidate_scale in [1.0, 0.94, 0.88, 0.82, min_scale]:
            chosen_scale = max(min_scale, min(max_scale, candidate_scale))
            temp_group_placements: List[Dict[str, Any]] = []
            temp_node_placements: List[Dict[str, Any]] = []
            temp_boxes: Dict[str, Tuple[float, float, float, float]] = {}
            node_order_x.clear()

            # Vertikaler Cursor abhängig von Wuchsrichtung
            pad_y = gap * 1.4
            cursor_y = (poly_max_y - pad_y) if growth == "bottom_up" else (poly_min_y + pad_y)
            all_fit = True

            for lvl in levels_sorted:
                lvl_groups = list(by_level[lvl])

                def parent_barycenter(grp: Dict[str, Any]) -> float:
                    p_id = grp.get("anchorParentNodeId")
                    if p_id and p_id in node_order_x:
                        return node_order_x[p_id]
                    return float(grp["currentBox"]["x"])

                lvl_groups.sort(key=parent_barycenter)

                # Gruppen dieser Ebene in horizontale Zeilen innerhalb des aktuellen Polygon-Querschnitts packen
                pending = list(lvl_groups)
                while pending:
                    # Maximale Zeilenhöhe schätzen
                    first_members = [node_by_id[mid] for mid in pending[0]["memberNodeIds"] if mid in node_by_id]
                    row_h = max((float(m["h"]) * chosen_scale for m in first_members), default=70.0)

                    # Passenden vertikalen Streifen suchen, der breit genug ist
                    found_band = None
                    step_y = max(8.0, gap)
                    search_y = cursor_y
                    for _ in range(260):
                        y_top = (search_y - row_h) if growth == "bottom_up" else search_y
                        y_bot = search_y if growth == "bottom_up" else (search_y + row_h)
                        if y_top < poly_min_y + 4.0 or y_bot > poly_max_y - 4.0:
                            break
                        chord = safe_chord_for_band(poly, y_top, y_bot, margin=gap)
                        if chord and (chord[1] - chord[0]) >= (min((float(m["w"]) for m in first_members), default=120.0) * chosen_scale):
                            found_band = (y_top, y_bot, chord[0], chord[1])
                            break
                        search_y = (search_y - step_y) if growth == "bottom_up" else (search_y + step_y)

                    if found_band is None:
                        all_fit = False
                        break

                    y_top, y_bot, x_left, x_right = found_band
                    avail_w = x_right - x_left

                    # So viele Gruppen (bzw. Karten der ersten Gruppe) wie möglich in diese Zeile packen
                    row_items: List[Tuple[Dict[str, Any], List[Dict[str, Any]]]] = []
                    used_w = 0.0
                    next_pending: List[Dict[str, Any]] = []

                    for idx_g, grp in enumerate(pending):
                        members = [node_by_id[mid] for mid in grp["memberNodeIds"] if mid in node_by_id]
                        if not members:
                            continue
                        grp_w = sum(float(m["w"]) * chosen_scale for m in members) + gap * max(0, len(members) - 1)
                        extra_gap = (gap * 1.4) if row_items else 0.0
                        if used_w + extra_gap + grp_w <= avail_w:
                            row_items.append((grp, members))
                            used_w += extra_gap + grp_w
                        elif not row_items:
                            # Einzelne Gruppe ist breiter als die aktuelle Kronenbreite -> in Sub-Zeile umbrechen
                            chunk: List[Dict[str, Any]] = []
                            cw_acc = 0.0
                            for m in members:
                                mw = float(m["w"]) * chosen_scale
                                if chunk and cw_acc + gap + mw > avail_w:
                                    break
                                chunk.append(m)
                                cw_acc += (gap if chunk[:-1] else 0.0) + mw
                            if not chunk:
                                all_fit = False
                                break
                            row_items.append((grp, chunk))
                            used_w = cw_acc
                            rem_ids = [m["id"] for m in members[len(chunk):]]
                            if rem_ids:
                                virtual_grp = dict(grp)
                                virtual_grp["memberNodeIds"] = rem_ids
                                virtual_grp["_continuation"] = True
                                next_pending.append(virtual_grp)
                            next_pending.extend(pending[idx_g + 1:])
                            break
                        else:
                            next_pending.extend(pending[idx_g:])
                            break

                    if not all_fit or not row_items:
                        all_fit = False
                        break

                    # Horizontal zentrieren & sanft zum Eltern-Barycenter ziehen (geringe Nachfahren-Abstände)
                    parent_xs = [
                        node_order_x[g["anchorParentNodeId"]]
                        for g, _ in row_items
                        if g.get("anchorParentNodeId") in node_order_x
                    ]
                    desired_center = (sum(parent_xs) / len(parent_xs)) if parent_xs else (x_left + x_right) * 0.5
                    start_x = max(x_left, min(x_right - used_w, desired_center - used_w * 0.5))

                    cur_x = start_x
                    actual_row_h = row_h
                    for grp, members in row_items:
                        g_start_x = cur_x
                        for m in members:
                            mw = float(m["w"]) * chosen_scale
                            mh = float(m["h"]) * chosen_scale
                            actual_row_h = max(actual_row_h, mh)
                            if not (m.get("isPinned") and respect_pins):
                                temp_node_placements.append({
                                    "id": m["id"],
                                    "x": round(cur_x, 2),
                                    "y": round(y_top, 2),
                                    "scale": round(chosen_scale, 3),
                                    "rotationDeg": 0.0,
                                })
                                temp_boxes[m["id"]] = (cur_x, y_top, mw, mh)
                                node_order_x[m["id"]] = cur_x + mw * 0.5
                            else:
                                bx = node_final_box.get(m["id"])
                                if bx:
                                    node_order_x[m["id"]] = bx[0] + bx[2] * 0.5
                            cur_x += mw + gap

                        if not grp.get("_continuation") and not (grp.get("isPinned") and respect_pins):
                            temp_group_placements.append({
                                "id": grp["id"],
                                "targetZoneId": z["id"],
                                "x": round(g_start_x, 2),
                                "y": round(y_top, 2),
                                "maxColumnsPerRow": len(members) if len(members) < len(group_by_id[grp["id"]]["memberNodeIds"]) else None,
                                "detachFromLevelBand": True,
                                "scale": round(chosen_scale, 3),
                                "rotationDeg": 0.0,
                            })
                        cur_x += gap * 0.4

                    cursor_y = (y_top - gap * 2.2) if growth == "bottom_up" else (y_top + actual_row_h + gap * 2.2)
                    pending = next_pending

                if not all_fit:
                    break

            if all_fit:
                group_placements.extend(temp_group_placements)
                node_placements.extend(temp_node_placements)
                node_final_box.update(temp_boxes)
                placed_for_st = True
                break

        if not placed_for_st:
            print(f"[Warnung] Stamm {st_id}: Außenform '{z['id']}' war selbst bei Skalierung {chosen_scale:.2f} knapp. Bitte Fläche vergrößern oder --generate-trees nutzen.")

    # Kreuzungsarme orthogonale Edge-Waypoints berechnen (interne Kanten starrer Subtrees unberührt lassen)
    edge_waypoints: List[Dict[str, Any]] = []
    lane_counter_by_band: Dict[int, int] = defaultdict(int)
    for e in edges:
        if e.get("isPinned") and respect_pins:
            continue
        grp = group_by_id.get(e["toGroupId"])
        if not grp:
            continue
        if rigid_subtrees:
            from_node = node_by_id.get(e["fromNodeId"])
            if from_node and from_node["ownerSubtreeId"] != master_st_id and grp["ownerSubtreeId"] != master_st_id:
                continue
        p_box = node_final_box.get(e["fromNodeId"])
        if not p_box:
            continue
        child_boxes = [node_final_box[mid] for mid in grp["memberNodeIds"] if mid in node_final_box]
        if not child_boxes:
            continue

        px = p_box[0] + p_box[2] * 0.5
        py = p_box[1] if growth == "bottom_up" else (p_box[1] + p_box[3])
        cx = sum(b[0] + b[2] * 0.5 for b in child_boxes) / len(child_boxes)
        cy = (max(b[1] + b[3] for b in child_boxes) if growth == "bottom_up" else min(b[1] for b in child_boxes))

        band_key = int(round((py + cy) * 0.5 / 24.0))
        lane_idx = lane_counter_by_band[band_key]
        lane_counter_by_band[band_key] += 1
        lane_offset = ((lane_idx % 5) - 2) * 5.0
        mid_y = (py + cy) * 0.5 + lane_offset

        edge_waypoints.append({
            "id": e["id"],
            "waypoints": [
                [round(px, 2), round(py, 2)],
                [round(px, 2), round(mid_y, 2)],
                [round(cx, 2), round(mid_y, 2)],
                [round(cx, 2), round(cy, 2)],
            ],
        })

    envelope["solution"] = {
        "outerShapes": outer_shapes_out,
        "subtreePlacements": subtree_placements,
        "groupPlacements": group_placements,
        "nodePlacements": node_placements,
        "edgeWaypoints": edge_waypoints,
        "background": envelope.get("solution", {}).get("background"),
    }
    return envelope


# =============================================================================
# Qualitätsmetriken & Wireframe-Kontroll-SVG
# =============================================================================


def evaluate_solution(envelope: Dict[str, Any]) -> Dict[str, Any]:
    canvas = envelope["canvas"]
    sol = envelope.get("solution", {})
    shapes = sol.get("outerShapes") or envelope.get("outerShapes") or []
    polys = [shape_to_world_polygon(z["shape"], canvas) for z in shapes]

    node_by_id = {n["id"]: n for n in envelope.get("nodes", [])}
    placed_map = {p["id"]: p for p in sol.get("nodePlacements", [])}
    st_spec_map = {s["id"]: s for s in envelope.get("subtrees", [])}
    st_place_map = {p["id"]: p for p in sol.get("subtreePlacements", [])}
    boxes: List[Tuple[str, float, float, float, float]] = []
    for n in envelope.get("nodes", []):
        p = placed_map.get(n["id"])
        if p:
            nx, ny, sc = float(p["x"]), float(p["y"]), float(p.get("scale", 1.0))
        else:
            nx, ny, sc = float(n["currentPos"]["x"]), float(n["currentPos"]["y"]), float(n["currentPos"].get("scale", 1.0))
        sp = st_place_map.get(n.get("ownerSubtreeId"))
        if sp:
            st = st_spec_map.get(n.get("ownerSubtreeId"), {})
            piv = st.get("pivot") or [nx, ny]
            st_sc = max(0.1, float(sp.get("scale", 1.0)))
            nx = float(piv[0]) + float(sp["x"]) + (nx - float(piv[0])) * st_sc
            ny = float(piv[1]) + float(sp["y"]) + (ny - float(piv[1])) * st_sc
            sc *= st_sc
        boxes.append((n["id"], nx, ny, float(n["w"]) * sc, float(n["h"]) * sc))

    overlaps = 0
    for i in range(len(boxes)):
        _, x1, y1, w1, h1 = boxes[i]
        for j in range(i + 1, len(boxes)):
            _, x2, y2, w2, h2 = boxes[j]
            if min(x1 + w1, x2 + w2) - max(x1, x2) > 0.5 and min(y1 + h1, y2 + h2) - max(y1, y2) > 0.5:
                overlaps += 1

    oob = 0
    if polys:
        for _, x, y, w, h in boxes:
            if not any(rect_inside_poly(x, y, w, h, poly) for poly in polys if len(poly) >= 3):
                oob += 1

    wps = [ew.get("waypoints", []) for ew in sol.get("edgeWaypoints", []) if len(ew.get("waypoints", [])) >= 2]
    crossings = 0
    for i in range(len(wps)):
        for j in range(i + 1, len(wps)):
            hit = False
            for si in range(len(wps[i]) - 1):
                for sj in range(len(wps[j]) - 1):
                    if segments_cross(tuple(wps[i][si]), tuple(wps[i][si + 1]),
                                      tuple(wps[j][sj]), tuple(wps[j][sj + 1])):
                        crossings += 1
                        hit = True
                        break
                if hit:
                    break

    return {
        "nodes": len(boxes),
        "outerShapes": len(shapes),
        "overlaps": overlaps,
        "outOfBounds": oob,
        "edgeCrossings": crossings,
    }


def write_preview_svg(envelope: Dict[str, Any], svg_path: Path) -> None:
    canvas = envelope["canvas"]
    sol = envelope.get("solution", {})
    shapes = sol.get("outerShapes") or envelope.get("outerShapes") or []
    placed_map = {p["id"]: p for p in sol.get("nodePlacements", [])}

    vx = float(canvas["x"]) - 40
    vy = float(canvas["y"]) - 40
    vw = float(canvas["width"]) + 80
    vh = float(canvas["height"]) + 80

    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{int(vw)}" height="{int(vh)}" viewBox="{vx:.1f} {vy:.1f} {vw:.1f} {vh:.1f}">',
        f'  <rect x="{vx:.1f}" y="{vy:.1f}" width="{vw:.1f}" height="{vh:.1f}" fill="#ffffff" />',
    ]
    for z in shapes:
        pts = shape_to_world_polygon(z["shape"], canvas)
        if pts:
            d = "M " + " L ".join(f"{x:.1f} {y:.1f}" for x, y in pts) + " Z"
            lines.append(f'  <path id="{z["id"]}" d="{d}" fill="rgba(34,197,94,0.10)" stroke="#16a34a" stroke-width="2.5" />')

    for ew in sol.get("edgeWaypoints", []):
        pts = " ".join(f"{p[0]:.1f},{p[1]:.1f}" for p in ew.get("waypoints", []))
        if pts:
            lines.append(f'  <polyline points="{pts}" fill="none" stroke="#64748b" stroke-width="1.3" />')

    for n in envelope.get("nodes", []):
        p = placed_map.get(n["id"])
        x = float(p["x"]) if p else float(n["currentPos"]["x"])
        y = float(p["y"]) if p else float(n["currentPos"]["y"])
        sc = float(p.get("scale", 1.0)) if p else float(n["currentPos"].get("scale", 1.0))
        w = float(n["w"]) * sc
        h = float(n["h"]) * sc
        fill = "#fef3c7" if n.get("isPinned") else "#e2e8f0"
        lines.append(f'  <rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="4" fill="{fill}" stroke="#334155" stroke-width="1.2" />')
        lines.append(f'  <text x="{x + w / 2:.1f}" y="{y + h / 2 + 4:.1f}" text-anchor="middle" font-family="monospace" font-size="10" fill="#0f172a">{n["id"]}</text>')

    lines.append("</svg>")
    svg_path.write_text("\n".join(lines), encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser(description="LineageGraph Zero-PII Layout Optimizer (.lgai.json)")
    parser.add_argument("input_json", type=Path, help="Pfad zur exportierten .lgai.json")
    parser.add_argument("-o", "--output", type=Path, default=None, help="Ausgabe-JSON (Standard: überschreibt Eingabe)")
    parser.add_argument("--generate-trees", action="store_true", help="Neue Baum-Silhouetten pro Stamm erzeugen")
    parser.add_argument("--preview-svg", type=Path, default=None, help="Pfad für Kontroll-Wireframe-SVG")
    args = parser.parse_args()

    envelope = json.loads(args.input_json.read_text(encoding="utf-8"))
    optimized = optimize_envelope(envelope, force_generate_trees=args.generate_trees)
    metrics = evaluate_solution(optimized)

    out_path = args.output or args.input_json
    out_path.write_text(json.dumps(optimized, indent=2, ensure_ascii=False), encoding="utf-8")

    svg_path = args.preview_svg or out_path.with_suffix(".preview.svg")
    write_preview_svg(optimized, svg_path)

    print(f"[OK] Optimiertes Layout geschrieben nach: {out_path}")
    print(f"[OK] Kontroll-SVG geschrieben nach:       {svg_path}")
    print(
        f"[Metriken] Kacheln={metrics['nodes']} · Außenformen={metrics['outerShapes']} · "
        f"Überlappungen={metrics['overlaps']} · Außerhalb={metrics['outOfBounds']} · "
        f"Kreuzungen≈{metrics['edgeCrossings']}"
    )


if __name__ == "__main__":
    main()
