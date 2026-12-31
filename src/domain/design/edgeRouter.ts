import { applyAffineToPoint, IDENTITY_AFFINE, isIdentityAffine } from './affineTransform';
import type {
  DesignTreeBundle,
  EdgeWaypointRule,
  GrowthDirection,
  RoutedGlobalEdgeCacheEntry,
  RoutingStyle,
  SceneBridgeArc,
  SceneConnectorEdge,
  SceneLevelBand,
  ScenePersonCard,
  SceneSiblingGroup,
} from './sceneTypes';
import type { ContourLayoutOutput } from './contourLayoutEngine';

export const EDGE_ALIGN_SNAP_PX = 10;

export interface DraggableEdgeSegment {
  id: string;
  kind: 'trunk' | 'bus' | 'poly_segment';
  axis: 'y' | 'x';
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  segIndex?: number;
}

export interface SegmentSnapResult {
  snappedCoord: number;
  snapped: boolean;
  guideAxis: 'y' | 'x';
  guideCoord: number;
  guideSpanMin: number;
  guideSpanMax: number;
  snapKind: 'same_edge' | 'foreign_disjoint' | 'foreign_parallel';
}

export interface SegmentRect {
  edgeKey: string;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
}

export interface GlobalRoutingObstaclePayload {
  id: string;
  kind: 'card' | 'subtree';
  center: [number, number];
  half_extents: [number, number];
  rotation_deg: number;
  padding: number;
}

export interface GlobalEdgeInputPayload {
  edge_key: string;
  parent_id: string;
  parent_anchor: {
    center: [number, number];
    half_extents: [number, number];
    rotation_deg: number;
  };
  target_ids: string[];
  target_anchors: {
    center: [number, number];
    half_extents: [number, number];
    rotation_deg: number;
  }[];
  growth_direction: string;
  routing_style: string;
  custom_waypoints: [number, number][];
  is_pinned: boolean;
  ignore_obstacle_ids: string[];
  lane_offset_delta: number;
  manual_lane_y: number | null;
  bus_offset_delta: number;
  manual_bus_y: number | null;
}

export interface GlobalRoutingRequestPayload {
  document_id: string;
  obstacles: GlobalRoutingObstaclePayload[];
  edges: GlobalEdgeInputPayload[];
  obstacle_padding_px: number;
  crossing_penalty: number;
  turn_penalty: number;
  enable_bridges: boolean;
  bridge_style: 'arc' | 'gap';
  bridge_radius: number;
  line_spacing_px: number;
}

interface PendingEdge {
  edgeKey: string;
  ownerDocId: string;
  parentCard: ScenePersonCard;
  parentGroup?: SceneSiblingGroup;
  childCards: ScenePersonCard[];
  childGroup?: SceneSiblingGroup;
  marriageIndex?: number;
  marriageLabel?: string;
  isSubtreeEdge: boolean;
  isTransformedSubtreeTarget?: boolean;
  useLevel2Global?: boolean;
  waypoint?: EdgeWaypointRule;

  // Berechnete Anchors:
  parentExitX: number;
  parentExitY: number;
  parentPrePath: string;
  isFeedThrough: boolean;

  childTargetX: number;
  busY: number;
  childBranchPath: string;
  childBranchPolys: [number, number][][];
  childDropXs: number[];
  childArrows: { x: number; y: number; points: string }[];
  customWaypoints: [number, number][];
  isPinned: boolean;

  channelKey: string; // z.B. "1->2"
  channelStartParentY: number;
  channelEndChildY: number;
  laneRank: number;
  laneY: number;
}

function assignCrossingFreeLanes(edgesInChannel: PendingEdge[]): Map<string, number> {
  const rankMap = new Map<string, number>();
  if (edgesInChannel.length === 0) return rankMap;
  if (edgesInChannel.length === 1) {
    rankMap.set(edgesInChannel[0].edgeKey, 0);
    return rankMap;
  }

  const n = edgesInChannel.length;
  const adj: Set<number>[] = Array.from({ length: n }, () => new Set<number>());
  const indeg = new Array(n).fill(0);

  const overlap = (aMin: number, aMax: number, bMin: number, bMax: number) =>
    Math.min(aMax, bMax) >= Math.max(aMin, bMin) - 4;

  for (let i = 0; i < n; i++) {
    const ei = edgesInChannel[i];
    const minI = Math.min(ei.parentExitX, ei.childTargetX);
    const maxI = Math.max(ei.parentExitX, ei.childTargetX);

    for (let j = 0; j < n; j++) {
      if (i === j) continue;
      const ej = edgesInChannel[j];
      const minJ = Math.min(ej.parentExitX, ej.childTargetX);
      const maxJ = Math.max(ej.parentExitX, ej.childTargetX);
      if (!overlap(minI, maxI, minJ, maxJ)) continue;

      if (ej.parentExitX > minI + 3 && ej.parentExitX < maxI - 3) {
        if (!adj[j].has(i)) {
          adj[j].add(i);
          indeg[i]++;
        }
      }
      if (ej.childTargetX > minI + 3 && ej.childTargetX < maxI - 3) {
        if (!adj[i].has(j)) {
          adj[i].add(j);
          indeg[j]++;
        }
      }
    }
  }

  const remaining = new Set<number>(Array.from({ length: n }, (_, k) => k));
  const topoOrder: number[] = [];

  while (remaining.size > 0) {
    const zeroNodes = Array.from(remaining).filter(k => indeg[k] === 0);
    let pick: number;
    if (zeroNodes.length > 0) {
      zeroNodes.sort((a, b) => edgesInChannel[a].parentExitX - edgesInChannel[b].parentExitX);
      pick = zeroNodes[0];
    } else {
      pick = Array.from(remaining).sort((a, b) => {
        const wa = Math.abs(edgesInChannel[a].childTargetX - edgesInChannel[a].parentExitX);
        const wb = Math.abs(edgesInChannel[b].childTargetX - edgesInChannel[b].parentExitX);
        return wa - wb;
      })[0];
    }
    remaining.delete(pick);
    topoOrder.push(pick);
    for (const next of adj[pick]) {
      indeg[next] = Math.max(0, indeg[next] - 1);
    }
  }

  for (const idx of topoOrder) {
    let minRankFromPred = 0;
    for (let pred = 0; pred < n; pred++) {
      if (adj[pred].has(idx) && rankMap.has(edgesInChannel[pred].edgeKey)) {
        const r = rankMap.get(edgesInChannel[pred].edgeKey)! + 1;
        if (r > minRankFromPred) minRankFromPred = r;
      }
    }

    const ei = edgesInChannel[idx];
    const minI = Math.min(ei.parentExitX, ei.childTargetX);
    const maxI = Math.max(ei.parentExitX, ei.childTargetX);

    let candidateRank = minRankFromPred;
    while (true) {
      let conflict = false;
      for (const [otherKey, otherRank] of rankMap.entries()) {
        if (otherRank !== candidateRank) continue;
        const oe = edgesInChannel.find(e => e.edgeKey === otherKey);
        if (!oe) continue;
        const minO = Math.min(oe.parentExitX, oe.childTargetX);
        const maxO = Math.max(oe.parentExitX, oe.childTargetX);
        if (overlap(minI, maxI, minO, maxO)) {
          conflict = true;
          break;
        }
      }
      if (!conflict) break;
      candidateRank++;
    }
    rankMap.set(ei.edgeKey, candidateRank);
  }

  return rankMap;
}

/** Parametric 2D intersection for arbitrary oblique segments. */
function intersectSegments2D(
  a0: [number, number],
  a1: [number, number],
  b0: [number, number],
  b1: [number, number]
): { t: number; u: number; x: number; y: number } | null {
  const dax = a1[0] - a0[0];
  const day = a1[1] - a0[1];
  const dbx = b1[0] - b0[0];
  const dby = b1[1] - b0[1];
  const lenA = Math.hypot(dax, day);
  const lenB = Math.hypot(dbx, dby);
  if (lenA < 1e-4 || lenB < 1e-4) return null;
  const denom = dax * dby - day * dbx;
  if (Math.abs(denom / (lenA * lenB)) < 0.12) return null;

  const rx = b0[0] - a0[0];
  const ry = b0[1] - a0[1];
  const t = (rx * dby - ry * dbx) / denom;
  const u = (rx * day - ry * dax) / denom;
  if (t >= 0.005 && t <= 0.995 && u >= 0.005 && u <= 0.995) {
    return { t, u, x: a0[0] + t * dax, y: a0[1] + t * day };
  }
  return null;
}

interface IndexedSeg2D {
  edgeKey: string;
  orderIdx: number;
  a: [number, number];
  b: [number, number];
}

class SpatialSegHash {
  private readonly cellSize: number;
  private readonly cells = new Map<string, number[]>();

  constructor(cellSize = 150) {
    this.cellSize = cellSize;
  }

  insert(idx: number, a: [number, number], b: [number, number]) {
    const gx0 = Math.floor((Math.min(a[0], b[0]) - 6) / this.cellSize);
    const gy0 = Math.floor((Math.min(a[1], b[1]) - 6) / this.cellSize);
    const gx1 = Math.floor((Math.max(a[0], b[0]) + 6) / this.cellSize);
    const gy1 = Math.floor((Math.max(a[1], b[1]) + 6) / this.cellSize);
    for (let gx = gx0; gx <= gx1; gx++) {
      for (let gy = gy0; gy <= gy1; gy++) {
        const k = `${gx},${gy}`;
        let arr = this.cells.get(k);
        if (!arr) {
          arr = [];
          this.cells.set(k, arr);
        }
        arr.push(idx);
      }
    }
  }

  query(a: [number, number], b: [number, number]): number[] {
    const seen = new Set<number>();
    const out: number[] = [];
    const gx0 = Math.floor((Math.min(a[0], b[0]) - 6) / this.cellSize);
    const gy0 = Math.floor((Math.min(a[1], b[1]) - 6) / this.cellSize);
    const gx1 = Math.floor((Math.max(a[0], b[0]) + 6) / this.cellSize);
    const gy1 = Math.floor((Math.max(a[1], b[1]) + 6) / this.cellSize);
    for (let gx = gx0; gx <= gx1; gx++) {
      for (let gy = gy0; gy <= gy1; gy++) {
        const arr = this.cells.get(`${gx},${gy}`);
        if (!arr) continue;
        for (const id of arr) {
          if (!seen.has(id)) {
            seen.add(id);
            out.push(id);
          }
        }
      }
    }
    return out;
  }
}

export /** Zerlegt beliebige Punktfolgen in strikt orthogonale 90°-Segmente (horizontal/vertikal). */
function orthogonalizePolyline(
  rawPts: [number, number][],
  preferredLaneY?: number
): [number, number][] {
  if (rawPts.length <= 1) return rawPts;
  const out: [number, number][] = [rawPts[0]];
  for (let i = 0; i < rawPts.length - 1; i++) {
    const a = out[out.length - 1];
    const b = rawPts[i + 1];
    const dx = Math.abs(b[0] - a[0]);
    const dy = Math.abs(b[1] - a[1]);
    if (dx < 0.5 && dy < 0.5) continue;
    if (dx < 0.5 || dy < 0.5) {
      out.push(b);
      continue;
    }
    if (rawPts.length === 2) {
      const midY = preferredLaneY ?? Math.round((a[1] + b[1]) * 0.5);
      out.push([a[0], midY], [b[0], midY], b);
    } else {
      // Bei manuellen Wegpunkten erst vertikal, dann horizontal im exakten 90°-Winkel knicken
      const midY = Math.round((a[1] + b[1]) * 0.5);
      out.push([a[0], midY], [b[0], midY], b);
    }
  }
  return out;
}

function buildPolylinePathWith2DBridges(
  pts: [number, number][],
  edgeKey: string,
  orderIdx: number,
  allSegs: IndexedSeg2D[],
  segHash: SpatialSegHash,
  enableBridges: boolean,
  bridgeStyle: 'arc' | 'gap',
  bridgeRadius: number,
  routingStyle: RoutingStyle,
  cardAabbs?: { minX: number; minY: number; maxX: number; maxY: number }[],
  badgePositions?: { x: number; y: number }[]
): { path: string; bridgeArcs: SceneBridgeArc[] } {
  if (pts.length < 2) return { path: '', bridgeArcs: [] };

  const bridgeArcs: SceneBridgeArc[] = [];
  const segCount = pts.length - 1;
  const crossingsBySeg: { t: number; x: number; y: number }[][] = Array.from(
    { length: segCount },
    () => []
  );
  const minCornerClear = bridgeRadius + 4;
  const cardEdgeClear = bridgeRadius + 4;

  if (enableBridges) {
    for (let si = 0; si < segCount; si++) {
      const a = pts[si];
      const b = pts[si + 1];
      const lenA = Math.hypot(b[0] - a[0], b[1] - a[1]);
      if (lenA < 1) continue;
      const aHoriz = Math.abs(b[1] - a[1]) < 0.5 && Math.abs(b[0] - a[0]) > 1;
      const aVert = Math.abs(b[0] - a[0]) < 0.5 && Math.abs(b[1] - a[1]) > 1;
      const candIds = segHash.query(a, b);
      for (const cid of candIds) {
        const os = allSegs[cid];
        if (os.edgeKey === edgeKey) continue;
        // Einheitliche Druck-Konvention: bei 90°-Kreuzung zeichnet STETS die horizontale Linie die Brücke
        const bHoriz = Math.abs(os.b[1] - os.a[1]) < 0.5 && Math.abs(os.b[0] - os.a[0]) > 1;
        const bVert = Math.abs(os.b[0] - os.a[0]) < 0.5 && Math.abs(os.b[1] - os.a[1]) > 1;
        const ownsBridge =
          aHoriz && bVert ? true : aVert && bHoriz ? false : os.orderIdx < orderIdx;
        if (!ownsBridge) continue;

        const hit = intersectSegments2D(a, b, os.a, os.b);
        if (!hit) continue;
        const lenB = Math.hypot(os.b[0] - os.a[0], os.b[1] - os.a[1]);
        if (
          hit.t * lenA >= minCornerClear &&
          (1 - hit.t) * lenA >= minCornerClear &&
          hit.u * lenB > 3 &&
          (1 - hit.u) * lenB > 3
        ) {
          const nearCard =
            cardAabbs &&
            cardAabbs.some(
              box =>
                hit.x >= box.minX - cardEdgeClear &&
                hit.x <= box.maxX + cardEdgeClear &&
                hit.y >= box.minY - cardEdgeClear &&
                hit.y <= box.maxY + cardEdgeClear
            );
          const nearBadge =
            badgePositions &&
            badgePositions.some(
              bp =>
                Math.abs(hit.x - bp.x) < 13 + cardEdgeClear &&
                Math.abs(hit.y - bp.y) < 8 + cardEdgeClear
            );
          if (!nearCard && !nearBadge) {
            crossingsBySeg[si].push({ t: hit.t, x: hit.x, y: hit.y });
          }
        }
      }
      if (crossingsBySeg[si].length > 1) {
        crossingsBySeg[si].sort((p, q) => p.t - q.t);
        const dedup: { t: number; x: number; y: number }[] = [];
        for (const c of crossingsBySeg[si]) {
          const prev = dedup[dedup.length - 1];
          if (!prev || Math.hypot(c.x - prev.x, c.y - prev.y) >= bridgeRadius * 2.3) {
            dedup.push(c);
          }
        }
        crossingsBySeg[si] = dedup;
      }
    }
  }

  let path = `M ${pts[0][0].toFixed(1)} ${pts[0][1].toFixed(1)}`;
  void routingStyle;

  for (let si = 0; si < segCount; si++) {
    const a = pts[si];
    const b = pts[si + 1];
    const dx = b[0] - a[0];
    const dy = b[1] - a[1];
    const len = Math.hypot(dx, dy);
    if (len < 1e-3) continue;
    const ux = dx / len;
    const uy = dy / len;

    const list = crossingsBySeg[si];
    if (list.length === 0) {
      path += ` L ${b[0].toFixed(1)} ${b[1].toFixed(1)}`;
      continue;
    }

    const angleDeg = (Math.atan2(uy, ux) * 180) / Math.PI;
    const orientation: SceneBridgeArc['orientation'] =
      Math.abs(uy) < 0.15 ? 'horizontal' : Math.abs(ux) < 0.15 ? 'vertical' : 'oblique';
    const sweepFlag =
      Math.abs(ux) >= Math.abs(uy) ? (ux >= 0 ? 1 : 0) : uy >= 0 ? 1 : 0;

    for (const c of list) {
      const bx0 = c.x - ux * bridgeRadius;
      const by0 = c.y - uy * bridgeRadius;
      const bx1 = c.x + ux * bridgeRadius;
      const by1 = c.y + uy * bridgeRadius;
      if (bridgeStyle === 'gap') {
        path += ` L ${bx0.toFixed(1)} ${by0.toFixed(1)} M ${bx1.toFixed(1)} ${by1.toFixed(1)}`;
      } else {
        path += ` L ${bx0.toFixed(1)} ${by0.toFixed(1)} A ${bridgeRadius} ${bridgeRadius} 0 0 ${sweepFlag} ${bx1.toFixed(1)} ${by1.toFixed(1)}`;
      }
      bridgeArcs.push({
        cx: c.x,
        cy: c.y,
        radius: bridgeRadius,
        orientation,
        sweepUp: sweepFlag === 1,
        angleDeg,
        style: bridgeStyle,
      });
    }
    path += ` L ${b[0].toFixed(1)} ${b[1].toFixed(1)}`;
  }

  return { path, bridgeArcs };
}

function pointNearAabb(pt: [number, number], aabb: { minX: number; minY: number; maxX: number; maxY: number }, margin: number): boolean {
  return (
    pt[0] >= aabb.minX - margin &&
    pt[0] <= aabb.maxX + margin &&
    pt[1] >= aabb.minY - margin &&
    pt[1] <= aabb.maxY + margin
  );
}

/**
 * Erstellt die Payload für das globale Rust-A*-Obstacle-Routing (Ebene 2).
 */
function shiftCustomWaypointsForOwnerDoc(
  rawWaypoints: [number, number][] | undefined,
  ownerDocId: string,
  masterDocId: string,
  embeddedContourShiftByDocId: Map<string, { dx: number; dy: number }>
): [number, number][] {
  if (!rawWaypoints || rawWaypoints.length === 0) return [];
  const emb =
    ownerDocId !== masterDocId ? embeddedContourShiftByDocId.get(ownerDocId) : undefined;
  const dx = emb?.dx || 0;
  const dy = emb?.dy || 0;
  return rawWaypoints.map(p => [p[0] + dx, p[1] + dy] as [number, number]);
}

export function buildGlobalRoutingRequest(
  bundle: DesignTreeBundle,
  layout: ContourLayoutOutput
): GlobalRoutingRequestPayload {
  const masterDoc = bundle.rootDocument;
  const direction: GrowthDirection = masterDoc.growthDirection || 'bottom_up';
  const routingStyle: RoutingStyle = masterDoc.routingStyle || 'orthogonal_bus';
  const padding = masterDoc.placementSettings?.edgeObstaclePaddingPx ?? 12;
  const crossingWeight = masterDoc.placementSettings?.crossingWeight ?? 10;
  const bridgeStyle = masterDoc.placementSettings?.bridgeStyle === 'gap' ? 'gap' : 'arc';
  const d = direction === 'bottom_up' ? -1 : 1;

  const obstacles: GlobalRoutingObstaclePayload[] = [];
  for (const card of layout.cards) {
    if (card.ownerDocumentId !== masterDoc.id) continue;
    obstacles.push({
      id: card.personId,
      kind: 'card',
      center: [card.x + card.width / 2, card.y + card.height / 2],
      half_extents: [card.width / 2, card.height / 2],
      rotation_deg: card.rotationDeg || 0,
      padding,
    });
  }

  for (const frame of layout.subtreeFrames) {
    if (frame.parentDocumentId !== masterDoc.id || frame.displayMode !== 'inline') continue;
    const boxCxLocal = frame.x - 10 + (frame.width + 20) * 0.5;
    const boxCyLocal = frame.y - 26 + (frame.height + 36) * 0.5;
    const worldCenter = applyAffineToPoint(frame.worldMatrix, boxCxLocal, boxCyLocal);
    const scale = frame.localTransform.scale || 1;
    obstacles.push({
      id: frame.subDocumentId,
      kind: 'subtree',
      center: worldCenter,
      half_extents: [(frame.width + 20) * 0.5 * scale, (frame.height + 36) * 0.5 * scale],
      rotation_deg: frame.localTransform.rotationDeg || 0,
      padding,
    });
  }

  const edges: GlobalEdgeInputPayload[] = [];
  const hasDetachedGroups = Object.values(masterDoc.groupRules || {}).some(
    r => Boolean(r.detachFromLevelBand)
  );
  const needGlobalEdges =
    masterDoc.placementSettings?.layoutMode !== 'hierarchical_bands' ||
    Boolean(masterDoc.placementSettings?.breakGenerationLevels) ||
    hasDetachedGroups;

  for (const conn of layout.groupParentConnections) {
    if (conn.ownerDoc.id !== masterDoc.id) continue;
    const parentCard =
      layout.personCardByDocAndId.get(`${conn.ownerDoc.id}::${conn.parentPersonId}`) ??
      layout.personCardById.get(conn.parentPersonId);
    if (!parentCard) continue;

    const childCards = conn.group.memberIds
      .map(
        id =>
          layout.personCardByDocAndId.get(`${conn.ownerDoc.id}::${id}`) ??
          layout.personCardById.get(id)
      )
      .filter((c): c is ScenePersonCard => Boolean(c))
      .filter(
        c =>
          c.groupKey === conn.group.groupKey ||
          Boolean(conn.ownerDoc.subtreeMounts[c.personId])
      );
    if (childCards.length === 0) continue;

    const edgeKey = `${conn.parentPersonId}-->${conn.group.groupKey}`;
    const wp = conn.ownerDoc.edgeWaypoints[edgeKey] || masterDoc.edgeWaypoints[edgeKey];
    const hasSubtreeTarget = childCards.some(c => {
      if (c.ownerDocumentId === masterDoc.id) return false;
      const m = layout.localSubtreeMatrixByDocId.get(c.ownerDocumentId);
      return Boolean(m && !isIdentityAffine(m.localMatrix));
    });

    if (!needGlobalEdges && !hasSubtreeTarget && !(wp?.customWaypoints?.length)) {
      continue;
    }

    const parentCenter: [number, number] = [
      parentCard.x + parentCard.width / 2,
      parentCard.y + parentCard.height / 2,
    ];
    const targetIds: string[] = [];
    const targetAnchors: GlobalEdgeInputPayload['target_anchors'] = [];
    const ignoreIds = new Set<string>([parentCard.personId]);

    for (const c of childCards) {
      targetIds.push(c.personId);
      ignoreIds.add(c.personId);
      if (c.ownerDocumentId !== masterDoc.id) {
        ignoreIds.add(c.ownerDocumentId);
        const worldM = layout.worldMatrixByDocId.get(c.ownerDocumentId) || IDENTITY_AFFINE;
        const frame = layout.subtreeFrames.find(f => f.subDocumentId === c.ownerDocumentId);
        const worldCenter = applyAffineToPoint(worldM, c.x + c.width / 2, c.y + c.height / 2);
        const sc = frame?.localTransform.scale || 1;
        const rot = frame?.localTransform.rotationDeg || 0;
        targetAnchors.push({
          center: worldCenter,
          half_extents: [(c.width * sc) / 2, (c.height * sc) / 2],
          rotation_deg: rot + (c.rotationDeg || 0),
        });
      } else {
        targetAnchors.push({
          center: [c.x + c.width / 2, c.y + c.height / 2],
          half_extents: [c.width / 2, c.height / 2],
          rotation_deg: c.rotationDeg || 0,
        });
      }
    }
    void d;

    edges.push({
      edge_key: edgeKey,
      parent_id: parentCard.personId,
      parent_anchor: {
        center: parentCenter,
        half_extents: [parentCard.width / 2, parentCard.height / 2],
        rotation_deg: parentCard.rotationDeg || 0,
      },
      target_ids: targetIds,
      target_anchors: targetAnchors,
      growth_direction: direction,
      routing_style: routingStyle,
      custom_waypoints: shiftCustomWaypointsForOwnerDoc(
        wp?.customWaypoints,
        conn.ownerDoc.id,
        masterDoc.id,
        layout.embeddedContourShiftByDocId
      ),
      is_pinned: Boolean(wp?.isPinned),
      ignore_obstacle_ids: Array.from(ignoreIds),
      lane_offset_delta: wp?.laneOffsetDelta || 0,
      manual_lane_y: null,
      bus_offset_delta: wp?.busOffsetDelta || 0,
      manual_bus_y: null,
    });
  }

  return {
    document_id: masterDoc.id,
    obstacles,
    edges,
    obstacle_padding_px: padding,
    crossing_penalty: Math.max(500, crossingWeight * 160),
    turn_penalty: 120,
    enable_bridges: Boolean(masterDoc.enableLineBridges),
    bridge_style: bridgeStyle,
    bridge_radius: 5.5,
    line_spacing_px: Math.max(4, Math.min(24, masterDoc.placementSettings?.edgeLineSpacingPx ?? 8)),
  };
}

export function routeSceneEdges(
  bundle: DesignTreeBundle,
  layout: ContourLayoutOutput,
  globalRoutedCache?: Record<string, RoutedGlobalEdgeCacheEntry>
): SceneConnectorEdge[] {
  const masterDoc = bundle.rootDocument;
  const direction: GrowthDirection = masterDoc.growthDirection || 'bottom_up';
  const enableBridges = Boolean(masterDoc.enableLineBridges);
  const bridgeStyle: 'arc' | 'gap' =
    masterDoc.placementSettings?.bridgeStyle === 'gap' ? 'gap' : 'arc';
  const configuredLineSpacing = Math.max(
    4,
    Math.min(24, masterDoc.placementSettings?.edgeLineSpacingPx ?? 8)
  );
  const hasDetachedGroups = Object.values(masterDoc.groupRules || {}).some(
    r => Boolean(r.detachFromLevelBand)
  );
  const needGlobalMasterRouting =
    masterDoc.placementSettings?.layoutMode !== 'hierarchical_bands' ||
    Boolean(masterDoc.placementSettings?.breakGenerationLevels) ||
    hasDetachedGroups;
  const d = direction === 'bottom_up' ? -1 : 1;

  const levelByNum = new Map<number, SceneLevelBand>();
  for (const lvl of layout.levels) {
    levelByNum.set(lvl.level, lvl);
  }

  const pendingEdges: PendingEdge[] = [];
  const edgesByChannel = new Map<string, PendingEdge[]>();
  const outgoingByParentAndDoc = new Map<string, PendingEdge[]>();

  for (const conn of layout.groupParentConnections) {
    const parentCard =
      layout.personCardByDocAndId.get(`${conn.ownerDoc.id}::${conn.parentPersonId}`) ??
      layout.personCardById.get(conn.parentPersonId);
    if (!parentCard) continue;

    const childCards = conn.group.memberIds
      .map(
        id =>
          layout.personCardByDocAndId.get(`${conn.ownerDoc.id}::${id}`) ??
          layout.personCardById.get(id)
      )
      .filter((c): c is ScenePersonCard => Boolean(c))
      .filter(
        c =>
          c.groupKey === conn.group.groupKey ||
          Boolean(conn.ownerDoc.subtreeMounts[c.personId])
      );
    if (childCards.length === 0) continue;

    const parentGroup = layout.groupByKey.get(parentCard.groupKey);
    const childGroup =
      layout.groupByKey.get(conn.group.groupKey) ||
      layout.groupByKey.get(childCards[0].groupKey);
    const edgeKey = `${conn.parentPersonId}-->${conn.group.groupKey}`;

    const waypoint =
      conn.ownerDoc.edgeWaypoints[edgeKey] || masterDoc.edgeWaypoints[edgeKey];

    const baseParentPortX = parentCard.x + parentCard.width / 2;
    const parentPortY = d === -1 ? parentCard.y : parentCard.y + parentCard.height;

    let parentExitX = baseParentPortX;
    let parentExitY = parentPortY;
    let parentPrePath = '';
    let isFeedThrough = false;

    if (parentGroup && parentGroup.rowCount > 1 && parentCard.rowIndex < parentGroup.rowCount - 1) {
      isFeedThrough = true;
      const chCenter =
        parentGroup.channelCentersX[parentCard.colIndex] ??
        parentCard.x + parentCard.width + 12;
      const feedX = Math.round(chCenter + 4);
      const stubY = parentPortY + d * 8;
      const exitY = d === -1 ? parentGroup.y - 6 : parentGroup.y + parentGroup.height + 6;
      parentPrePath = `M ${baseParentPortX} ${parentPortY} L ${baseParentPortX} ${stubY} L ${feedX} ${stubY} L ${feedX} ${exitY}`;
      parentExitX = feedX;
      parentExitY = exitY;
    }

    const childLevel = childCards[0].level;
    const parentLevel = parentCard.level;

    let isTransformedSubtreeTarget = false;
    const childTargets = childCards.map(c => {
      const baseCx = c.x + c.width / 2;
      const baseCy = d === -1 ? c.y + c.height : c.y;
      const subTf =
        c.ownerDocumentId !== conn.ownerDoc.id
          ? layout.localSubtreeMatrixByDocId.get(c.ownerDocumentId)
          : undefined;
      if (subTf && !isIdentityAffine(subTf.localMatrix)) {
        isTransformedSubtreeTarget = true;
        const [tx, ty] = applyAffineToPoint(subTf.localMatrix, baseCx, baseCy);
        const rad = (subTf.localTransform.rotationDeg * Math.PI) / 180;
        const cos = Math.cos(rad);
        const sin = Math.sin(rad);
        const arrowVecY = -d * 7;
        const tipStopVecY = -d * 3;
        const rotPt = (dx: number, dy: number): [number, number] => [
          tx + dx * cos - dy * sin,
          ty + dx * sin + dy * cos,
        ];
        const aLeft = rotPt(-4, arrowVecY);
        const aRight = rotPt(4, arrowVecY);
        const stopPt = rotPt(0, tipStopVecY);
        return {
          card: c,
          cx: tx,
          cy: ty,
          stopX: stopPt[0],
          stopY: stopPt[1],
          arrowPoints: `${tx.toFixed(1)},${ty.toFixed(1)} ${aLeft[0].toFixed(1)},${aLeft[1].toFixed(1)} ${aRight[0].toFixed(1)},${aRight[1].toFixed(1)}`,
          isRotatedTarget: true,
        };
      }
      const arrowBaseY = baseCy - d * 7;
      return {
        card: c,
        cx: baseCx,
        cy: baseCy,
        stopX: baseCx,
        stopY: baseCy - d * 3,
        arrowPoints: `${baseCx},${baseCy} ${baseCx - 4},${arrowBaseY} ${baseCx + 4},${arrowBaseY}`,
        isRotatedTarget: false,
      };
    });

    const childEdgeFaces: number[] = childTargets.map(t => t.cy);
    const busReferenceY =
      d === -1 ? Math.max(...childEdgeFaces) : Math.min(...childEdgeFaces);
    const rawBusY = Math.round(busReferenceY - d * 14);
    const corrMinY = Math.min(parentExitY, busReferenceY);
    const corrMaxY = Math.max(parentExitY, busReferenceY);
    let busY =
      corrMaxY - corrMinY >= 12
        ? Math.max(corrMinY + 4, Math.min(corrMaxY - 4, rawBusY))
        : Math.round((parentExitY + busReferenceY) / 2);

    // Vorläufige Drop-X-Koordinaten zur Bestimmung, ob der Mehrkind-Stamm rein vertikal verläuft
    const prelimDropXs = childTargets.map(ct => {
      const c = ct.card;
      if (ct.isRotatedTarget) return ct.stopX;
      if (childGroup && childGroup.rowCount > 1 && c.rowIndex > 0) {
        const chCenter = childGroup.channelCentersX[c.colIndex] ?? c.x + c.width + 12;
        return Math.round(chCenter - 4 - Math.min(2, c.rowIndex - 1) * 3);
      }
      return ct.cx;
    });
    const minBranchX = Math.min(...prelimDropXs);
    const maxBranchX = Math.max(...prelimDropXs);
    // Regel 4: Optimaler Sammelschienen-Anker per clamp(parentExitX, minBranchX, maxBranchX)
    const childTargetX =
      prelimDropXs.length === 1
        ? prelimDropXs[0]
        : Math.max(minBranchX, Math.min(maxBranchX, parentExitX));

    // Manuelle Sammelschienen-Höhe (busOffsetDelta) – auch bei seitlich versetztem Elternteil!
    // Abwärtskompatibel: bei geradem Mehrkind-Stamm wirkt laneOffsetDelta als Fallback.
    if (prelimDropXs.length > 1 && corrMaxY - corrMinY >= 16) {
      const explicitBusDelta = waypoint?.busOffsetDelta || 0;
      const fallbackStraightDelta =
        Math.abs(explicitBusDelta) < 0.5 && Math.abs(parentExitX - childTargetX) < 1
          ? waypoint?.laneOffsetDelta || 0
          : 0;
      const effectiveBusDelta =
        Math.abs(explicitBusDelta) >= 0.5 ? explicitBusDelta : fallbackStraightDelta;
      if (Math.abs(effectiveBusDelta) >= 0.5) {
        busY = Math.round(
          Math.max(corrMinY + 6, Math.min(corrMaxY - 6, busY + effectiveBusDelta))
        );
      }
    }

    const dropPoints: { x: number; y: number; path: string; poly: [number, number][] }[] = [];
    const childArrows: { x: number; y: number; points: string }[] = [];
    for (const ct of childTargets) {
      const c = ct.card;
      childArrows.push({
        x: ct.cx,
        y: ct.cy,
        points: ct.arrowPoints,
      });
      if (ct.isRotatedTarget) {
        // Auch eingehängte Subbäume werden sauber vertikal an die gemeinsame Sammelschiene busY angeschlossen
        dropPoints.push({
          x: ct.stopX,
          y: busY,
          path: `M ${ct.stopX.toFixed(1)} ${busY} L ${ct.stopX.toFixed(1)} ${ct.stopY.toFixed(1)}`,
          poly: [
            [ct.stopX, busY],
            [ct.stopX, ct.stopY],
          ],
        });
      } else if (childGroup && childGroup.rowCount > 1 && c.rowIndex > 0) {
        isFeedThrough = true;
        const chCenter =
          childGroup.channelCentersX[c.colIndex] ?? c.x + c.width + 12;
        const feedX = Math.round(chCenter - 4 - Math.min(2, c.rowIndex - 1) * 3);
        const stubY = cyOffset(ct.cy, d);
        dropPoints.push({
          x: feedX,
          y: busY,
          path: `M ${feedX} ${busY} L ${feedX} ${stubY} L ${ct.cx} ${stubY} L ${ct.cx} ${ct.stopY}`,
          poly: [
            [feedX, busY],
            [feedX, stubY],
            [ct.cx, stubY],
            [ct.cx, ct.stopY],
          ],
        });
      } else {
        dropPoints.push({
          x: ct.cx,
          y: busY,
          path: `M ${ct.cx} ${busY} L ${ct.cx} ${ct.stopY}`,
          poly: [
            [ct.cx, busY],
            [ct.cx, ct.stopY],
          ],
        });
      }
    }

    const xs = dropPoints.map(dp => dp.x);
    const childBranchPolys: [number, number][][] = [];
    let branchPath = '';
    if (dropPoints.length > 1) {
      // Gemeinsame horizontale Sammelschiene IMMER zeichnen (auch wenn ein Kind ein eingehängter Subbaum ist!)
      branchPath += `M ${minBranchX.toFixed(1)} ${busY} L ${maxBranchX.toFixed(1)} ${busY} `;
      childBranchPolys.push([
        [minBranchX, busY],
        [maxBranchX, busY],
      ]);
    }
    for (const dp of dropPoints) {
      if (dp.path) branchPath += `${dp.path} `;
      if (dp.poly.length >= 2) childBranchPolys.push(dp.poly);
    }

    const pBand = levelByNum.get(parentLevel);
    const cBand = levelByNum.get(childLevel);
    const chStartY = pBand ? (d === -1 ? pBand.topY : pBand.bottomY) : parentExitY;
    const chEndY = cBand ? (d === -1 ? cBand.bottomY : cBand.topY) : busY;
    const channelKey = `${parentLevel}->${childLevel}`;

    const customWps = shiftCustomWaypointsForOwnerDoc(
      waypoint?.customWaypoints,
      conn.ownerDoc.id,
      masterDoc.id,
      layout.embeddedContourShiftByDocId
    );
    const useLevel2Global =
      conn.ownerDoc.id === masterDoc.id &&
      (isTransformedSubtreeTarget ||
        needGlobalMasterRouting ||
        customWps.length > 0 ||
        Math.abs(childLevel - parentLevel) > 1);

    const pending: PendingEdge = {
      edgeKey,
      ownerDocId: conn.ownerDoc.id,
      parentCard,
      parentGroup,
      childCards,
      childGroup,
      marriageIndex: conn.group.marriageIndex,
      marriageLabel: conn.group.marriageLabel,
      isSubtreeEdge: conn.isSubtreeEdge,
      isTransformedSubtreeTarget,
      useLevel2Global,
      waypoint,
      parentExitX,
      parentExitY,
      parentPrePath,
      isFeedThrough,
      childTargetX,
      busY,
      childBranchPath: branchPath.trim(),
      childBranchPolys,
      childDropXs: xs,
      childArrows,
      customWaypoints: customWps,
      isPinned: Boolean(waypoint?.isPinned),
      channelKey,
      channelStartParentY: chStartY,
      channelEndChildY: chEndY,
      laneRank: 0,
      laneY: (parentExitY + busY) / 2,
    };

    pendingEdges.push(pending);
    if (!edgesByChannel.has(channelKey)) edgesByChannel.set(channelKey, []);
    edgesByChannel.get(channelKey)!.push(pending);
  }

  // Ausgehender Eltern-Anknüpfpunkt bleibt stets unverrückbar mittig an der zugewandten Kante (kein Port-Shift).
  void outgoingByParentAndDoc;

  // Pro Kanal kreuzungsfreie Sub-Spuren zuweisen (gemeinsamer Kanal-Korridor verhindert Rang-Inversion bei unterschiedlichen Kachelhöhen)
  for (const [, chEdges] of edgesByChannel.entries()) {
    const rankMap = assignCrossingFreeLanes(chEdges);
    const maxRank = Math.max(0, ...Array.from(rankMap.values()));

    const sharedStartY =
      d === -1
        ? Math.min(...chEdges.map(e => e.parentExitY))
        : Math.max(...chEdges.map(e => e.parentExitY));
    const sharedEndY =
      d === -1
        ? Math.max(...chEdges.map(e => e.busY))
        : Math.min(...chEdges.map(e => e.busY));
    const sharedSpan = (sharedEndY - sharedStartY) * d;
    const useSharedCorridor = sharedSpan >= 24;

    for (const pe of chEdges) {
      const rank = rankMap.get(pe.edgeKey) ?? 0;
      pe.laneRank = rank;

      const startY = useSharedCorridor ? sharedStartY : pe.parentExitY;
      const endY = useSharedCorridor ? sharedEndY : pe.busY;
      const signedSpan = (endY - startY) * d;
      const safeMargin = 10;
      const offsetDelta = pe.waypoint?.laneOffsetDelta || 0;

      if (signedSpan >= 24) {
        const isMultiHop = Math.abs(pe.childCards[0].level - pe.parentCard.level) > 1;
        const adjLevel =
          pe.childCards[0].level > pe.parentCard.level
            ? pe.childCards[0].level - 1
            : pe.childCards[0].level + 1;
        const adjBand = isMultiHop ? levelByNum.get(adjLevel) : undefined;

        if (isMultiHop && adjBand) {
          // Zielnaher Horizontalkanal unmittelbar vor der Zielebene: Linie steigt kerzengerade durch Dummy-Gassen auf
          const adjFaceY = d === -1 ? adjBand.topY : adjBand.bottomY;
          const targetSpan = (pe.busY - adjFaceY) * d;
          if (targetSpan >= 20) {
            const uSpan = Math.max(12, targetSpan - safeMargin * 2);
            const tStep = Math.min(configuredLineSpacing, uSpan / Math.max(1, maxRank + 1));
            const baseStart = adjFaceY + d * Math.max(safeMargin, uSpan * 0.5);
            const baseLaneY = baseStart + d * (rank * tStep);
            const maxLocalOff = Math.max(8, (signedSpan - safeMargin * 2) * 0.45);
            const clampedOff = Math.max(-maxLocalOff, Math.min(maxLocalOff, offsetDelta));
            pe.laneY = Math.round(baseLaneY + clampedOff);
          } else {
            pe.laneY = Math.round(pe.busY - d * Math.max(12, configuredLineSpacing) + offsetDelta);
          }
        } else {
          const usableSpan = Math.max(16, signedSpan - safeMargin * 2);
          const step = Math.min(
            Math.max(configuredLineSpacing, usableSpan / (maxRank + 2)),
            usableSpan / Math.max(1, maxRank + 1)
          );
          const totalTracksSpan = maxRank * step;
          const baseStart = startY + d * Math.max(safeMargin, (signedSpan - totalTracksSpan) * 0.5);
          const baseLaneY = baseStart + d * (rank * step);
          const clampedOffset = Math.max(
            -usableSpan * 0.45,
            Math.min(usableSpan * 0.45, offsetDelta)
          );
          pe.laneY = Math.round(baseLaneY + clampedOffset);
        }
      } else {
        pe.laneY = Math.round((pe.parentExitY + pe.busY) / 2 + offsetDelta);
      }

      // Auto-Align (Ebene 1): Kleine Versprünge (<= EDGE_ALIGN_SNAP_PX) zwischen Stamm und
      // Mehrkind-Sammelschiene auf eine gerade Linie ausrichten (ohne Fremdkanten-Überlagerung!)
      if (
        pe.childDropXs.length > 1 &&
        pe.customWaypoints.length === 0 &&
        Math.abs(pe.parentExitX - pe.childTargetX) >= 1 &&
        Math.abs(pe.laneY - pe.busY) > 0.5 &&
        Math.abs(pe.laneY - pe.busY) <= EDGE_ALIGN_SNAP_PX
      ) {
        const hasManTrunk = Math.abs(pe.waypoint?.laneOffsetDelta || 0) >= 0.5;
        const hasManBus = Math.abs(pe.waypoint?.busOffsetDelta || 0) >= 0.5;
        if (!(hasManTrunk && hasManBus)) {
          const spanMin = Math.min(pe.parentExitX, pe.childTargetX, ...pe.childDropXs);
          const spanMax = Math.max(pe.parentExitX, pe.childTargetX, ...pe.childDropXs);
          const conflict = chEdges.some(other => {
            if (other.edgeKey === pe.edgeKey) return false;
            const oMin = Math.min(other.parentExitX, other.childTargetX);
            const oMax = Math.max(other.parentExitX, other.childTargetX);
            const overlapsX = Math.min(spanMax, oMax) > Math.max(spanMin, oMin) - 2;
            return overlapsX && Math.abs(other.laneY - pe.busY) < configuredLineSpacing - 0.5;
          });
          if (!conflict && !hasManTrunk) {
            pe.laneY = pe.busY;
          }
        }
      }
    }
  }

  // Roh-Polylines je Dokument berechnen (Ebene 1 lokal oder Ebene 2 globaler Cache / 60fps Fallback)
  const rawPolysByEdgeKey = new Map<string, [number, number][]>();
  const validGlobalHits = new Map<string, RoutedGlobalEdgeCacheEntry>();

  const segsByDoc = new Map<string, { segs: IndexedSeg2D[]; hash: SpatialSegHash }>();
  const getDocIndex = (docId: string) => {
    let entry = segsByDoc.get(docId);
    if (!entry) {
      entry = { segs: [], hash: new SpatialSegHash(150) };
      segsByDoc.set(docId, entry);
    }
    return entry;
  };

  for (let idx = 0; idx < pendingEdges.length; idx++) {
    const pe = pendingEdges[idx];
    const cached = pe.useLevel2Global ? globalRoutedCache?.[pe.edgeKey] : undefined;
    if (cached && cached.polyline_points.length >= 2) {
      const pValid = pointNearAabb(cached.parent_port, pe.parentCard.worldAabb, 28);
      const parentCenterX = pe.parentCard.x + pe.parentCard.width / 2;
      const pCentered = Math.abs(cached.parent_port[0] - parentCenterX) <= 3;
      const cValid =
        cached.child_arrows.length === pe.childCards.length &&
        pe.childCards.every((child, ci) => {
          const arr = cached.child_arrows[ci];
          return !arr || pointNearAabb([arr.x, arr.y], child.worldAabb, 32);
        });
      const wpMatch =
        pe.customWaypoints.length === 0 ||
        pe.customWaypoints.every(wp =>
          cached.polyline_points.some(
            pt => Math.hypot(pt[0] - wp[0], pt[1] - wp[1]) <= 2
          )
        );
      if (pValid && pCentered && cValid && wpMatch) {
        validGlobalHits.set(pe.edgeKey, cached);
        rawPolysByEdgeKey.set(pe.edgeKey, cached.polyline_points);
        continue;
      }
    }

    const startPt: [number, number] = [pe.parentExitX, pe.parentExitY];
    const targetPt: [number, number] = [pe.childTargetX, pe.busY];

    let poly: [number, number][];
    if (pe.customWaypoints.length > 0) {
      poly = orthogonalizePolyline([startPt, ...pe.customWaypoints, targetPt]);
    } else if (Math.abs(targetPt[0] - startPt[0]) < 1) {
      poly = [startPt, targetPt];
    } else {
      poly = orthogonalizePolyline([startPt, targetPt], pe.laneY);
    }
    rawPolysByEdgeKey.set(pe.edgeKey, poly);

    const docIdx = getDocIndex(pe.ownerDocId);
    for (let si = 0; si < poly.length - 1; si++) {
      const sId = docIdx.segs.length;
      docIdx.segs.push({ edgeKey: pe.edgeKey, orderIdx: idx, a: poly[si], b: poly[si + 1] });
      docIdx.hash.insert(sId, poly[si], poly[si + 1]);
    }
    // Ursache 3 (Ebene 1): Auch Mehrkind-Sammelschienen & Abzweige im 2D-Spatial-Hash erfassen
    for (const bPoly of pe.childBranchPolys) {
      for (let si = 0; si < bPoly.length - 1; si++) {
        const sId = docIdx.segs.length;
        docIdx.segs.push({ edgeKey: pe.edgeKey, orderIdx: idx, a: bPoly[si], b: bPoly[si + 1] });
        docIdx.hash.insert(sId, bPoly[si], bPoly[si + 1]);
      }
    }
  }

  const BRIDGE_RADIUS = 5.5;
  const cardAabbsByDoc = new Map<string, { minX: number; minY: number; maxX: number; maxY: number }[]>();
  for (const c of layout.cards) {
    let arr = cardAabbsByDoc.get(c.ownerDocumentId);
    if (!arr) {
      arr = [];
      cardAabbsByDoc.set(c.ownerDocumentId, arr);
    }
    arr.push(c.worldAabb);
  }
  const badgesByDoc = new Map<string, { x: number; y: number }[]>();
  for (const pe of pendingEdges) {
    if (pe.marriageLabel) {
      let arr = badgesByDoc.get(pe.ownerDocId);
      if (!arr) {
        arr = [];
        badgesByDoc.set(pe.ownerDocId, arr);
      }
      arr.push({
        x: Math.round((pe.childTargetX + pe.parentExitX) / 2),
        y: Math.round(pe.busY - d * 6),
      });
    }
  }

  const extractPrimaryHorizontalBar = (
    pts: [number, number][],
    dropXs: number[],
    fallbackX1: number,
    fallbackX2: number,
    fallbackY: number
  ): { x1: number; x2: number; y: number } => {
    let bestLen = 0;
    let best: { x1: number; x2: number; y: number } | null = null;
    for (let i = 0; i < pts.length - 1; i++) {
      const a = pts[i];
      const b = pts[i + 1];
      if (Math.abs(a[1] - b[1]) < 0.8) {
        const len = Math.abs(b[0] - a[0]);
        if (len > bestLen) {
          bestLen = len;
          best = { x1: a[0], x2: b[0], y: (a[1] + b[1]) * 0.5 };
        }
      }
    }
    if (best && bestLen >= 12) return best;
    if (dropXs.length > 1) {
      const minX = Math.min(...dropXs);
      const maxX = Math.max(...dropXs);
      const endY = pts.length > 0 ? pts[pts.length - 1][1] : fallbackY;
      return { x1: minX, x2: maxX, y: endY };
    }
    return { x1: fallbackX1, x2: fallbackX2, y: fallbackY };
  };

  return pendingEdges.map((pe, idx) => {
    const cached = validGlobalHits.get(pe.edgeKey);
    if (cached) {
      const parentAnchor = {
        x: cached.parent_anchor.x,
        y: cached.parent_anchor.y,
        d: cached.parent_anchor.d,
      };
      const parentPortY = d === -1 ? pe.parentCard.y : pe.parentCard.y + pe.parentCard.height;
      const primaryBar = extractPrimaryHorizontalBar(
        cached.polyline_points,
        pe.childDropXs,
        cached.parent_port[0],
        pe.childTargetX,
        pe.laneY
      );
      const effectiveBusY =
        pe.childDropXs.length > 1 && cached.polyline_points.length > 0
          ? cached.polyline_points[cached.polyline_points.length - 1][1]
          : pe.busY;
      const arrowXs = cached.child_arrows.map(a => a.x);
      const busX1 = arrowXs.length > 1 ? Math.min(...arrowXs) : undefined;
      const busX2 = arrowXs.length > 1 ? Math.max(...arrowXs) : undefined;
      return {
        edgeKey: pe.edgeKey,
        ownerDocumentId: pe.ownerDocId,
        parentPersonId: pe.parentCard.personId,
        targetGroupKey: pe.childGroup?.groupKey || pe.edgeKey,
        parentLevel: pe.parentCard.level,
        childLevel: pe.childCards[0].level,
        marriageIndex: pe.marriageIndex,
        marriageBadgeText: pe.marriageLabel,
        marriageBadgePos: pe.marriageLabel
          ? {
              x: Math.round((pe.childTargetX + pe.parentExitX) / 2),
              y: Math.round(effectiveBusY - d * 6),
            }
          : undefined,
        svgPath: cached.svg_path,
        trunkPath: cached.trunk_path,
        branchPath: cached.branch_path,
        bridgeArcs: cached.bridge_arcs.map(b => ({
          cx: b.cx,
          cy: b.cy,
          radius: b.radius,
          orientation: b.orientation,
          sweepUp: b.sweep_up,
          angleDeg: b.angle_deg,
          style: b.style,
        })),
        polylinePoints: cached.polyline_points,
        customWaypoints: pe.customWaypoints,
        isGlobalRouted: true,
        isPinned: pe.isPinned,
        trunkX1: primaryBar.x1,
        trunkX2: primaryBar.x2,
        trunkY: primaryBar.y,
        parentPortX: cached.parent_port[0],
        parentPortY: cached.parent_port[1] || parentPortY,
        parentAnchor,
        childArrows: cached.child_arrows,
        groupCenterX: pe.childTargetX,
        busY: effectiveBusY,
        busX1,
        busX2,
        isSubtreeEdge: pe.isSubtreeEdge,
        isFeedThrough: pe.isFeedThrough,
      };
    }

    const parentPortY = d === -1 ? pe.parentCard.y : pe.parentCard.y + pe.parentCard.height;
    // Ausgehender Eltern-Anknüpfpunkt ist IMMER exakt mittig an der zugewandten Elternkante
    const parentPortX = pe.parentCard.x + pe.parentCard.width / 2;
    const poly = rawPolysByEdgeKey.get(pe.edgeKey) || [];
    const docIdx = getDocIndex(pe.ownerDocId);
    const cardAabbs = cardAabbsByDoc.get(pe.ownerDocId);
    const badgePosList = badgesByDoc.get(pe.ownerDocId);
    const built = buildPolylinePathWith2DBridges(
      poly,
      pe.edgeKey,
      idx,
      docIdx.segs,
      docIdx.hash,
      enableBridges,
      bridgeStyle,
      BRIDGE_RADIUS,
      'orthogonal_bus',
      cardAabbs,
      badgePosList
    );
    const bridgeArcs: SceneBridgeArc[] = [...built.bridgeArcs];
    const trunkPath = pe.parentPrePath
      ? `${pe.parentPrePath} ${built.path.replace(/^M\s+[-0-9.]+\s+[-0-9.]+/, '')}`
      : built.path;

    // Ursache 3 (Ebene 1): Auch Mehrkind-Sammelschienen & Abzweige durch Brückenerkennung führen
    const branchParts: string[] = [];
    for (const bPoly of pe.childBranchPolys) {
      const builtBr = buildPolylinePathWith2DBridges(
        bPoly,
        pe.edgeKey,
        idx,
        docIdx.segs,
        docIdx.hash,
        enableBridges,
        bridgeStyle,
        BRIDGE_RADIUS,
        'orthogonal_bus',
        cardAabbs,
        badgePosList
      );
      if (builtBr.path) branchParts.push(builtBr.path);
      if (builtBr.bridgeArcs.length > 0) {
        bridgeArcs.push(...builtBr.bridgeArcs);
      }
    }
    const renderedBranchPath = branchParts.join(' ').trim() || pe.childBranchPath;
    const svgPath = `${trunkPath} ${renderedBranchPath}`.trim();
    const marriageBadgePos = pe.marriageLabel
      ? {
          x: Math.round((pe.childTargetX + pe.parentExitX) / 2),
          y: Math.round(pe.busY - d * 6),
        }
      : undefined;

    const anchorSweep = d === -1 ? 1 : 0;
    const parentAnchor = {
      x: parentPortX,
      y: parentPortY,
      d: `M ${parentPortX - 5} ${parentPortY} A 5 5 0 0 ${anchorSweep} ${parentPortX + 5} ${parentPortY} Z`,
    };
    const primaryBar = extractPrimaryHorizontalBar(
      poly,
      pe.childDropXs,
      pe.parentExitX,
      pe.childTargetX,
      pe.laneY
    );

    return {
      edgeKey: pe.edgeKey,
      ownerDocumentId: pe.ownerDocId,
      parentPersonId: pe.parentCard.personId,
      targetGroupKey: pe.childGroup?.groupKey || pe.edgeKey,
      parentLevel: pe.parentCard.level,
      childLevel: pe.childCards[0].level,
      marriageIndex: pe.marriageIndex,
      marriageBadgeText: pe.marriageLabel,
      marriageBadgePos,
      svgPath,
      trunkPath,
      branchPath: renderedBranchPath,
      bridgeArcs,
      polylinePoints: poly,
      customWaypoints: pe.customWaypoints,
      isGlobalRouted: pe.useLevel2Global,
      isPinned: pe.isPinned,
      trunkX1: primaryBar.x1,
      trunkX2: primaryBar.x2,
      trunkY: primaryBar.y,
      parentPortX,
      parentPortY,
      parentAnchor,
      childArrows: pe.childArrows,
      groupCenterX: pe.childTargetX,
      busY: pe.busY,
      busX1: pe.childDropXs.length > 1 ? Math.min(...pe.childDropXs) : undefined,
      busX2: pe.childDropXs.length > 1 ? Math.max(...pe.childDropXs) : undefined,
      isSubtreeEdge: pe.isSubtreeEdge,
      isFeedThrough: pe.isFeedThrough,
    };
  });
}

/**
 * Liefert alle direkt 1D-ziehbaren Einzelabschnitte einer Verbindungslinie:
 * - alle inneren horizontalen Segmente (inkl. Stamm-Horizontale UND Mehrkind-Sammelschiene `bus_y`),
 * - alle inneren vertikalen Segmente (auch bei Umfahrungen und gesetzten Wegpunkten).
 * Äußere Anschluss-Schenkel an Eltern- und Kind-Ports bleiben fest verankert.
 */
export function getDraggableEdgeSegments(edge: SceneConnectorEdge): DraggableEdgeSegment[] {
  const segs: DraggableEdgeSegment[] = [];
  const pts = edge.polylinePoints || [];
  const hasCustomWps = Boolean(edge.customWaypoints && edge.customWaypoints.length > 0);
  const hasMultiBus =
    edge.busX1 !== undefined &&
    edge.busX2 !== undefined &&
    Math.abs(edge.busX2 - edge.busX1) >= 14;

  // Fall A: Einfacher Z-Pfad oder gerade Mehrkind-Verbindung ohne manuelle Wegpunkte
  const isSimpleTrunk = !hasCustomWps && pts.length <= 4;
  if (isSimpleTrunk) {
    // Horizontales Stamm-Segment in pts suchen (Index 1..pts.length-2)
    for (let i = 1; i < pts.length - 1; i++) {
      const a = pts[i];
      const b = pts[i + 1];
      if (Math.abs(a[1] - b[1]) < 0.8 && Math.abs(b[0] - a[0]) >= 14) {
        segs.push({
          id: 'trunk',
          kind: 'trunk',
          axis: 'y',
          x1: a[0],
          y1: (a[1] + b[1]) * 0.5,
          x2: b[0],
          y2: (a[1] + b[1]) * 0.5,
          segIndex: i,
        });
        break;
      }
    }
    if (hasMultiBus) {
      segs.push({
        id: 'bus',
        kind: 'bus',
        axis: 'y',
        x1: edge.busX1!,
        y1: edge.busY,
        x2: edge.busX2!,
        y2: edge.busY,
      });
    }
    return segs;
  }

  // Fall B: Mehrteilige Polyline (A*-Umfahrung oder manuelle Wegpunkte) -> alle inneren H- & V-Segmente
  for (let i = 1; i <= pts.length - 3; i++) {
    const a = pts[i];
    const b = pts[i + 1];
    const isH = Math.abs(a[1] - b[1]) < 0.8 && Math.abs(b[0] - a[0]) >= 14;
    const isV = Math.abs(a[0] - b[0]) < 0.8 && Math.abs(b[1] - a[1]) >= 14;
    if (isH) {
      segs.push({
        id: `poly-${i}`,
        kind: 'poly_segment',
        axis: 'y',
        x1: a[0],
        y1: (a[1] + b[1]) * 0.5,
        x2: b[0],
        y2: (a[1] + b[1]) * 0.5,
        segIndex: i,
      });
    } else if (isV) {
      segs.push({
        id: `poly-${i}`,
        kind: 'poly_segment',
        axis: 'x',
        x1: (a[0] + b[0]) * 0.5,
        y1: a[1],
        x2: (a[0] + b[0]) * 0.5,
        y2: b[1],
        segIndex: i,
      });
    }
  }

  if (hasMultiBus) {
    segs.push({
      id: 'bus',
      kind: 'bus',
      axis: 'y',
      x1: edge.busX1!,
      y1: edge.busY,
      x2: edge.busX2!,
      y2: edge.busY,
    });
  }

  return segs;
}

/**
 * Berechnet beim 1D-Ziehen eines Kanten-Segments das automatische Einrasten (Snap-to-Align):
 * - Gegenüber parallelen Abschnitten derselben Kante (inkl. Stamm <-> Bus) bei <= EDGE_ALIGN_SNAP_PX
 * - Gegenüber disjunkten parallelen Abschnitten fremder Kanten auf dieselbe Fluchtlinie
 * - Gegenüber überlappenden parallelen Abschnitten fremder Kanten NIEMALS deckungsgleich,
 *   sondern sanft auf den sauberen Parallel-Abstand ±lineSpacing
 */
export function computeSegmentAlignSnap(
  edge: SceneConnectorEdge,
  seg: DraggableEdgeSegment,
  rawCoord: number,
  allEdges: SceneConnectorEdge[],
  lineSpacing: number,
  disableSnap = false
): SegmentSnapResult {
  const axis = seg.axis;
  const segSpanMin = axis === 'y' ? Math.min(seg.x1, seg.x2) : Math.min(seg.y1, seg.y2);
  const segSpanMax = axis === 'y' ? Math.max(seg.x1, seg.x2) : Math.max(seg.y1, seg.y2);
  const noSnap: SegmentSnapResult = {
    snappedCoord: rawCoord,
    snapped: false,
    guideAxis: axis,
    guideCoord: rawCoord,
    guideSpanMin: segSpanMin,
    guideSpanMax: segSpanMax,
    snapKind: 'same_edge',
  };
  if (disableSnap) return noSnap;

  const spacing = Math.max(4, Math.min(24, lineSpacing || 8));
  const foreignOverlappingCoords: number[] = [];

  interface SnapCandidate {
    coord: number;
    dist: number;
    priority: number; // 0 = same_edge, 1 = foreign_disjoint, 2 = foreign_parallel
    spanMin: number;
    spanMax: number;
    kind: 'same_edge' | 'foreign_disjoint' | 'foreign_parallel';
  }
  const candidates: SnapCandidate[] = [];

  const checkForeignSeg = (
    otherCoord: number,
    oMin: number,
    oMax: number
  ) => {
    const overlaps = Math.min(segSpanMax, oMax) > Math.max(segSpanMin, oMin) - 4;
    if (overlaps) {
      foreignOverlappingCoords.push(otherCoord);
      // Überlappende fremde Kante: NICHT deckungsgleich, sondern optional ±spacing
      const parallelTol = Math.min(6, EDGE_ALIGN_SNAP_PX * 0.6);
      for (const offset of [-spacing, spacing]) {
        const target = otherCoord + offset;
        const d = Math.abs(rawCoord - target);
        if (d <= parallelTol) {
          candidates.push({
            coord: target,
            dist: d,
            priority: 2,
            spanMin: Math.min(segSpanMin, oMin),
            spanMax: Math.max(segSpanMax, oMax),
            kind: 'foreign_parallel',
          });
        }
      }
    } else {
      // Disjunkte fremde Kante: exakt auf gemeinsame Fluchtlinie einrasten
      const d = Math.abs(rawCoord - otherCoord);
      if (d <= EDGE_ALIGN_SNAP_PX) {
        candidates.push({
          coord: otherCoord,
          dist: d,
          priority: 1,
          spanMin: Math.min(segSpanMin, oMin),
          spanMax: Math.max(segSpanMax, oMax),
          kind: 'foreign_disjoint',
        });
      }
    }
  };

  // 1. Fremde Kanten im selben Dokument sammeln
  for (const other of allEdges) {
    if (other.edgeKey === edge.edgeKey || other.ownerDocumentId !== edge.ownerDocumentId) {
      continue;
    }
    const opts = other.polylinePoints || [];
    for (let i = 0; i < opts.length - 1; i++) {
      const a = opts[i];
      const b = opts[i + 1];
      if (axis === 'y' && Math.abs(a[1] - b[1]) < 0.8 && Math.abs(b[0] - a[0]) >= 8) {
        checkForeignSeg((a[1] + b[1]) * 0.5, Math.min(a[0], b[0]), Math.max(a[0], b[0]));
      } else if (axis === 'x' && Math.abs(a[0] - b[0]) < 0.8 && Math.abs(b[1] - a[1]) >= 8) {
        checkForeignSeg((a[0] + b[0]) * 0.5, Math.min(a[1], b[1]), Math.max(a[1], b[1]));
      }
    }
    if (
      axis === 'y' &&
      other.busX1 !== undefined &&
      other.busX2 !== undefined &&
      Math.abs(other.busX2 - other.busX1) >= 8
    ) {
      checkForeignSeg(other.busY, Math.min(other.busX1, other.busX2), Math.max(other.busX1, other.busX2));
    }
  }

  // 2. Parallele Abschnitte derselben Kante (inkl. Stamm <-> Sammelschiene)
  const addSameEdgeTarget = (targetCoord: number, oMin: number, oMax: number) => {
    const d = Math.abs(rawCoord - targetCoord);
    if (d <= EDGE_ALIGN_SNAP_PX) {
      candidates.push({
        coord: targetCoord,
        dist: d,
        priority: 0,
        spanMin: Math.min(segSpanMin, oMin),
        spanMax: Math.max(segSpanMax, oMax),
        kind: 'same_edge',
      });
    }
  };

  const ownPts = edge.polylinePoints || [];
  for (let i = 0; i < ownPts.length - 1; i++) {
    if (seg.segIndex !== undefined && i === seg.segIndex) continue;
    const a = ownPts[i];
    const b = ownPts[i + 1];
    if (axis === 'y' && Math.abs(a[1] - b[1]) < 0.8 && Math.abs(b[0] - a[0]) >= 8) {
      addSameEdgeTarget((a[1] + b[1]) * 0.5, Math.min(a[0], b[0]), Math.max(a[0], b[0]));
    } else if (axis === 'x' && Math.abs(a[0] - b[0]) < 0.8 && Math.abs(b[1] - a[1]) >= 8) {
      addSameEdgeTarget((a[0] + b[0]) * 0.5, Math.min(a[1], b[1]), Math.max(a[1], b[1]));
    }
  }
  if (
    axis === 'y' &&
    seg.kind !== 'bus' &&
    edge.busX1 !== undefined &&
    edge.busX2 !== undefined &&
    Math.abs(edge.busX2 - edge.busX1) >= 8
  ) {
    addSameEdgeTarget(edge.busY, Math.min(edge.busX1, edge.busX2), Math.max(edge.busX1, edge.busX2));
  }

  // Filter: Niemals auf eine Koordinate einrasten, die eine überlappende fremde Kante überlagert!
  const validCandidates = candidates.filter(c =>
    foreignOverlappingCoords.every(fc => Math.abs(c.coord - fc) >= spacing - 0.8)
  );
  if (validCandidates.length === 0) return noSnap;

  validCandidates.sort((a, b) => {
    if (Math.abs(a.dist - b.dist) <= 2.5 && a.priority !== b.priority) {
      return a.priority - b.priority;
    }
    return a.dist - b.dist;
  });

  const best = validCandidates[0];
  return {
    snappedCoord: Math.round(best.coord * 10) / 10,
    snapped: true,
    guideAxis: axis,
    guideCoord: Math.round(best.coord * 10) / 10,
    guideSpanMin: best.spanMin - 18,
    guideSpanMax: best.spanMax + 18,
    snapKind: best.kind,
  };
}

/**
 * Bereinigt eine orthogonale Polyline nach dem Ziehen eines Segments:
 * - Verschmilzt aufeinanderfolgende parallele Abschnitte mit Versprung <= snapTol zu einer Geraden
 * - Entfernt überflüssige kollineare Zwischenpunkte automatisch (Start & Ziel bleiben unverändert)
 */
export function simplifyOrthogonalPolylineWithSnap(
  inputPts: [number, number][],
  snapTol: number
): [number, number][] {
  if (inputPts.length <= 2) return inputPts.map(p => [p[0], p[1]]);
  const pts: [number, number][] = inputPts.map(p => [
    Math.round(p[0] * 10) / 10,
    Math.round(p[1] * 10) / 10,
  ]);

  const removeRedundant = () => {
    let changed = true;
    while (changed && pts.length > 2) {
      changed = false;
      for (let i = 1; i < pts.length - 1; i++) {
        const prev = pts[i - 1];
        const cur = pts[i];
        const next = pts[i + 1];
        const dup = Math.hypot(cur[0] - prev[0], cur[1] - prev[1]) < 0.8;
        const colH = Math.abs(prev[1] - cur[1]) < 0.8 && Math.abs(cur[1] - next[1]) < 0.8;
        const colV = Math.abs(prev[0] - cur[0]) < 0.8 && Math.abs(cur[0] - next[0]) < 0.8;
        if (dup || colH || colV) {
          pts.splice(i, 1);
          changed = true;
          break;
        }
      }
    }
  };

  removeRedundant();
  if (snapTol <= 0.8) return pts;

  for (let pass = 0; pass < 6; pass++) {
    let merged = false;
    for (let i = 1; i + 2 < pts.length; i++) {
      const a = pts[i - 1];
      const b = pts[i];
      const c = pts[i + 1];
      const d = pts[i + 2];

      // H -> kurzes V (<= snapTol) -> H
      const h1 = Math.abs(a[1] - b[1]) < 0.8 && Math.abs(a[0] - b[0]) > 1;
      const vMid =
        Math.abs(b[0] - c[0]) < 0.8 &&
        Math.abs(b[1] - c[1]) > 0.5 &&
        Math.abs(b[1] - c[1]) <= snapTol;
      const h2 = Math.abs(c[1] - d[1]) < 0.8 && Math.abs(c[0] - d[0]) > 1;
      if (h1 && vMid && h2) {
        const canMoveA = i >= 2 && Math.abs(pts[i - 2][0] - a[0]) < 0.8;
        const canMoveD = i + 3 < pts.length && Math.abs(d[0] - pts[i + 3][0]) < 0.8;
        if (canMoveA || canMoveD) {
          const targetY = canMoveD ? a[1] : d[1];
          pts[i - 1][1] = targetY;
          pts[i + 2][1] = targetY;
          pts.splice(i, 2);
          removeRedundant();
          merged = true;
          break;
        }
      }

      // V -> kurzes H (<= snapTol) -> V
      const v1 = Math.abs(a[0] - b[0]) < 0.8 && Math.abs(a[1] - b[1]) > 1;
      const hMid =
        Math.abs(b[1] - c[1]) < 0.8 &&
        Math.abs(b[0] - c[0]) > 0.5 &&
        Math.abs(b[0] - c[0]) <= snapTol;
      const v2 = Math.abs(c[0] - d[0]) < 0.8 && Math.abs(c[1] - d[1]) > 1;
      if (v1 && hMid && v2) {
        const canMoveA = i >= 2 && Math.abs(pts[i - 2][1] - a[1]) < 0.8;
        const canMoveD = i + 3 < pts.length && Math.abs(d[1] - pts[i + 3][1]) < 0.8;
        if (canMoveA || canMoveD) {
          const targetX = canMoveD ? a[0] : d[0];
          pts[i - 1][0] = targetX;
          pts[i + 2][0] = targetX;
          pts.splice(i, 2);
          removeRedundant();
          merged = true;
          break;
        }
      }
    }
    if (!merged) break;
  }

  return pts;
}

function cyOffset(cy: number, d: number): number {
  return cy - d * 9;
}
