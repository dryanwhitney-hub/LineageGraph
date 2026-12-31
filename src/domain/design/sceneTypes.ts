import type { CardDisplayConfig, DesignBackgroundConfig } from '../../types/design';
import type { AffineMatrix2D, WorldAabb, ZoneReferenceRect } from './affineTransform';

export type GrowthDirection = 'bottom_up' | 'top_down';
export type LineagePolicy = 'patrilinear' | 'matrilinear' | 'oldest_branch';
export type RoutingStyle = 'orthogonal_bus' | 'organic_bezier';
export type CardDensityProfile = 'detail' | 'standard' | 'compact_years' | 'narrow';
export type SubtreeDisplayMode = 'inline' | 'capsule' | 'detached_panel';
export type LayoutMode = 'hierarchical_bands' | 'flexible_hierarchy' | 'shape_packed';
export type CardScaleHarmonizationMode = 'locked_uniform' | 'bounded_ratio' | 'independent_fit';
export type ReviewReason = 'incremental_insert' | 'gedcom_merge' | 'manual';

export interface Transform2D {
  x: number;
  y: number;
  rotationDeg: number;
  scale: number;
}

export interface LayoutOverride {
  offsetX: number;
  offsetY: number;
  rotationDeg: number;
  scale: number;
  isPinned: boolean;
}

export const DEFAULT_TRANSFORM_2D: Transform2D = {
  x: 0,
  y: 0,
  rotationDeg: 0,
  scale: 1,
};

export const DEFAULT_LAYOUT_OVERRIDE: LayoutOverride = {
  offsetX: 0,
  offsetY: 0,
  rotationDeg: 0,
  scale: 1,
  isPinned: false,
};

export function createDefaultTransform2D(): Transform2D {
  return { ...DEFAULT_TRANSFORM_2D };
}

export function createDefaultLayoutOverride(): LayoutOverride {
  return { ...DEFAULT_LAYOUT_OVERRIDE };
}

export function normalizeAngleDeg(deg: number): number {
  if (!Number.isFinite(deg)) return 0;
  let a = deg % 360;
  if (a <= -180) a += 360;
  else if (a > 180) a -= 360;
  return a === 0 ? 0 : a;
}

export function composeTransform2D(base: Transform2D, ovr?: LayoutOverride | null): Transform2D {
  if (!ovr) return { ...base };
  const baseScale = Number.isFinite(base.scale) && base.scale > 0 ? base.scale : 1;
  const ovrScale = Number.isFinite(ovr.scale) && ovr.scale > 0 ? ovr.scale : 1;
  return {
    x: base.x + (ovr.offsetX || 0),
    y: base.y + (ovr.offsetY || 0),
    rotationDeg: normalizeAngleDeg((base.rotationDeg || 0) + (ovr.rotationDeg || 0)),
    scale: Math.max(0.1, Math.min(10, baseScale * ovrScale)),
  };
}

export type TargetZoneShape =
  | { kind: 'polygon'; points: [number, number][] }
  | {
      kind: 'circle_sector';
      cx: number;
      cy: number;
      innerRadius: number;
      outerRadius: number;
      startAngleDeg: number;
      endAngleDeg: number;
    }
  | { kind: 'svg_path'; d: string; viewBox?: [number, number, number, number] | null };

export interface DesignTargetZone {
  id: string;
  name: string;
  sortOrder: number;
  shape: TargetZoneShape;
  guideAxis?: [number, number][] | null;
  allowAutoRotation: boolean;
  targetFillRatio: number;
}

export interface CardScaleHarmonization {
  mode: CardScaleHarmonizationMode;
  minRelativeScale: number;
  maxRelativeScale: number;
  minNameFontSizePx: number;
  harmonizeCardProfile: boolean;
}

export interface PlacementSettings {
  layoutMode: LayoutMode;
  breakGenerationLevels: boolean;
  enableForceRelaxation: boolean;
  relaxationIterations: number;
  containerPaddingPx: number;
  crossingWeight: number;
  computedWorldScale: number;
  scaleHarmonization: CardScaleHarmonization;
  bridgeStyle?: 'arc' | 'gap';
  edgeObstaclePaddingPx?: number;
  edgeLineSpacingPx?: number;
  solvedOriginX?: number | null;
  solvedTopY?: number | null;
  showPanelQrCodes?: boolean;
  panelQrBaseUrl?: string;
}

export const DEFAULT_PLACEMENT_SETTINGS: PlacementSettings = {
  layoutMode: 'hierarchical_bands',
  breakGenerationLevels: false,
  enableForceRelaxation: false,
  relaxationIterations: 100,
  containerPaddingPx: 24,
  crossingWeight: 10,
  computedWorldScale: 1,
  scaleHarmonization: {
    mode: 'locked_uniform',
    minRelativeScale: 0.8,
    maxRelativeScale: 1.0,
    minNameFontSizePx: 9.0,
    harmonizeCardProfile: true,
  },
  bridgeStyle: 'arc',
  edgeObstaclePaddingPx: 12,
  edgeLineSpacingPx: 8,
  showPanelQrCodes: false,
};

export function createDefaultPlacementSettings(): PlacementSettings {
  return {
    ...DEFAULT_PLACEMENT_SETTINGS,
    scaleHarmonization: { ...DEFAULT_PLACEMENT_SETTINGS.scaleHarmonization },
  };
}

export interface PersonDesignRule {
  personId: string;
  isHidden: boolean;
  customGroupKey?: string | null;
  levelOffset: number;
  implexActiveParentId?: string | null;
  splitChildrenByMarriage: boolean;
  layoutOverride: LayoutOverride;
  needsReview: boolean;
  reviewReason?: ReviewReason | null;
  autoPlacedAt?: string | null;
}

export interface GroupDesignRule {
  groupKey: string;
  anchorParentId?: string | null;
  maxColumnsPerRow: number | null;
  relativeDeltaX: number;
  dockTargetGroupKey?: string | null;
  customMemberIds?: string[] | null;
  levelOverride?: number | null;
  detachFromLevelBand: boolean;
  targetZoneId?: string | null;
  autoTransform?: Transform2D | null;
  layoutOverride: LayoutOverride;
}

export interface SubtreeMountRule {
  anchorPersonId: string;
  subDocumentId: string;
  displayMode: SubtreeDisplayMode;
  relativeDeltaX: number;
  targetZoneId?: string | null;
  detachFromLevelBands: boolean;
  autoTransform: Transform2D;
  layoutOverride: LayoutOverride;
}

export interface EdgeWaypointRule {
  edgeKey: string;
  parentPersonId: string;
  laneOffsetDelta: number;
  verticalChannelDeltaX: number;
  busOffsetDelta?: number;
  customWaypoints: [number, number][];
  isPinned: boolean;
}

export interface MediaAssetMeta {
  id: string;
  fileName: string;
  mimeType: string;
  width: number;
  height: number;
  byteSize: number;
  createdAt: string;
}

export interface DesignDocumentModel {
  id: string;
  name: string;
  rootPersonId: string;
  documentKind: 'master' | 'subtree';
  growthDirection: GrowthDirection;
  lineagePolicy: LineagePolicy;
  routingStyle: RoutingStyle;
  enableLineBridges: boolean;
  cardDensityProfile: CardDensityProfile;
  cardConfig: CardDisplayConfig;
  bgAssetId: string | null;
  bgConfig: DesignBackgroundConfig;
  placementSettings: PlacementSettings;
  knownPersonIds: string[];
  showMasterRootTree?: boolean;
  targetZones: DesignTargetZone[];
  createdAt: string;
  updatedAt: string;
  personRules: Record<string, PersonDesignRule>;
  groupRules: Record<string, GroupDesignRule>;
  subtreeMounts: Record<string, SubtreeMountRule>;
  edgeWaypoints: Record<string, EdgeWaypointRule>;
}

export interface DesignTreeBundle {
  masterRootPersonId?: string;
  rootDocument: DesignDocumentModel;
  subDocuments: Record<string, DesignDocumentModel>;
  mediaAssets: Record<string, string>; // assetId -> dataUrl
  mediaMetas: Record<string, MediaAssetMeta>;
}

// ============================================================================
// Resolved Genealogical Tree Model (Layer 2)
// ============================================================================

export interface SceneSpouseRow {
  partnerId: string;
  orderIndex: number; // 1-based marriage index
  fullName: string;
  henryCode?: string;
  isUnmarried?: boolean;
  marriageText?: string;
  divorceText?: string;
  separationText?: string;
  birthText?: string;
  deathText?: string;
  implexTargetParentId?: string;
  implexTargetCode?: string;
  implexIsHere?: boolean;
}

export interface SceneImplexBadge {
  partnerId: string;
  partnerName: string;
  partnerCode: string;
  childCount: number;
  isBranchAttachedHere: boolean;
  /** Clicking sets `implexActiveParentId` on all children of this couple */
  affectedChildIds: string[];
  chosenParentIdIfClicked: string;
}

export interface ResolvedGroupNode {
  groupKey: string;
  ownerDocumentId: string;
  anchorParentId: string | null;
  marriageIndex?: number;
  marriageLabel?: string;
  baseGeneration: number;
  level: number;
  memberIds: string[];
  maxColumnsPerRow: number | null;
  relativeDeltaX: number;
  dockTargetGroupKey?: string | null;
  isSubtree: boolean;
  subDocumentId?: string;
  isSplit?: boolean;
  /** Nested inline Subtree mounted inside this group at one of its members */
  childGroups: ResolvedGroupNode[];
}

// ============================================================================
// Unified Scene-Graph (Layer 5 Single Source of Truth)
// ============================================================================

export interface SceneLevelBand {
  level: number;
  label: string;
  topY: number;
  bottomY: number;
  height: number;
  contentTopY: number;
  contentHeight: number;
  /** Lower level index (`min(lvl, prevLvl)`) identifying the vertical gap above this band */
  gapAboveLowerLevel?: number;
  /** Current manual pixel delta applied to the gap above this band (negative = overlapping) */
  gapAboveDelta?: number;
}

export interface SceneBackgroundLayer {
  id: string;
  scope: 'master' | 'subtree';
  ownerDocumentId: string;
  title?: string;
  dataUrl: string;
  x: number;
  y: number;
  width: number;
  height: number;
  naturalWidth: number;
  naturalHeight: number;
  opacity: number;
  worldAabb: WorldAabb;
}

export interface SceneSubtreeFrame {
  subDocumentId: string;
  subDocumentName: string;
  anchorPersonId: string;
  parentDocumentId: string;
  displayMode: SubtreeDisplayMode;
  levelMin: number;
  levelMax: number;
  x: number;
  y: number;
  width: number;
  height: number;
  personCount: number;
  generationSpan: number;
  depth: number;
  pivotX: number;
  pivotY: number;
  localTransform: Transform2D;
  localMatrix: AffineMatrix2D;
  parentWorldMatrix: AffineMatrix2D;
  worldMatrix: AffineMatrix2D;
  cssMatrix: string;
  svgMatrix: string;
  isPinned: boolean;
  targetZoneId?: string | null;
  obbCornersWorld: [[number, number], [number, number], [number, number], [number, number]];
  worldAabb: WorldAabb;
  accentColor?: string;
  branchShortCode?: string;
  anchorHenryCode?: string;
  panelQrUrl?: string;
  panelQrSvg?: string;
}

export interface SceneTargetZone {
  id: string;
  name: string;
  sortOrder: number;
  shape: TargetZoneShape;
  svgPath: string;
  pathTransform?: string;
  guidePointsWorld: [number, number][];
  centerWorld: [number, number];
  allowAutoRotation: boolean;
  targetFillRatio: number;
}

export interface SceneSiblingGroup {
  groupKey: string;
  ownerDocumentId: string;
  anchorParentId: string | null;
  marriageIndex?: number;
  marriageLabel?: string;
  level: number;
  x: number;
  y: number;
  width: number;
  height: number;
  maxColumnsPerRow: number | null;
  rowCount: number;
  columnCount: number;
  colCentersX: number[];
  channelCentersX: number[];
  rowTopsY: number[];
  rowHeights: number[];
  isSubtree: boolean;
  subDocumentId?: string;
  relativeDeltaX: number;
  dockTargetGroupKey?: string | null;
  dockClusterKey?: string;
  isDocked?: boolean;
  isSplit?: boolean;
  memberIds: string[];
}

export interface ScenePersonCard {
  personId: string;
  ownerDocumentId: string;
  groupKey: string;
  level: number;
  rowIndex: number;
  colIndex: number;
  x: number;
  y: number;
  width: number;
  height: number;
  densityProfile: CardDensityProfile;
  cardConfig: CardDisplayConfig;
  henryCode: string;
  generation: number;
  givenName: string;
  surname: string;
  fullName: string;
  sex: string;
  lifeLines: string[];
  occupationText?: string;
  spouses: SceneSpouseRow[];
  implexBadges: SceneImplexBadge[];
  hasChildrenInTree: boolean;
  isSubtreeMember: boolean;
  subDocumentId?: string;
  isCapsule: boolean;
  rotationDeg: number;
  scale: number;
  isPinned: boolean;
  needsReview: boolean;
  reviewReason?: ReviewReason | null;
  worldAabb: WorldAabb;
  capsuleMeta?: {
    subDocumentId: string;
    name: string;
    personCount: number;
    generationSpan: number;
    anchorPersonId: string;
    isDetachedPanel?: boolean;
  };
}

export interface SceneBridgeArc {
  cx: number;
  cy: number;
  radius: number;
  orientation: 'horizontal' | 'vertical' | 'oblique';
  sweepUp: boolean;
  angleDeg?: number;
  style?: 'arc' | 'gap';
}

export interface RoutedGlobalEdgeCacheEntry {
  edge_key: string;
  svg_path: string;
  trunk_path: string;
  branch_path: string;
  polyline_points: [number, number][];
  parent_port: [number, number];
  parent_anchor: {
    x: number;
    y: number;
    d: string;
  };
  child_arrows: {
    x: number;
    y: number;
    points: string;
  }[];
  bridge_arcs: {
    cx: number;
    cy: number;
    radius: number;
    orientation: 'horizontal' | 'vertical' | 'oblique';
    sweep_up: boolean;
    angle_deg: number;
    style: 'arc' | 'gap';
  }[];
  crossing_count: number;
}

export interface SceneConnectorEdge {
  edgeKey: string;
  ownerDocumentId: string;
  parentPersonId: string;
  targetGroupKey: string;
  parentLevel: number;
  childLevel: number;
  marriageIndex?: number;
  marriageBadgeText?: string;
  marriageBadgePos?: { x: number; y: number };
  svgPath: string;
  trunkPath: string;
  branchPath: string;
  bridgeArcs: SceneBridgeArc[];
  polylinePoints?: [number, number][];
  customWaypoints?: [number, number][];
  isGlobalRouted?: boolean;
  isPinned?: boolean;
  trunkX1: number;
  trunkX2: number;
  trunkY: number;
  parentPortX: number;
  parentPortY: number;
  parentAnchor: {
    x: number;
    y: number;
    d: string;
  };
  childArrows: {
    x: number;
    y: number;
    points: string;
  }[];
  groupCenterX: number;
  busY: number;
  busX1?: number;
  busX2?: number;
  isSubtreeEdge: boolean;
  isFeedThrough: boolean;
}

export interface DesignSceneGraph {
  documentId: string;
  documentName: string;
  rootPersonId: string;
  growthDirection: GrowthDirection;
  lineagePolicy: LineagePolicy;
  routingStyle: RoutingStyle;
  enableLineBridges: boolean;
  levels: SceneLevelBand[];
  backgrounds: SceneBackgroundLayer[];
  zoneReferenceRect: ZoneReferenceRect;
  targetZones: SceneTargetZone[];
  subtreeFrames: SceneSubtreeFrame[];
  groups: SceneSiblingGroup[];
  cards: ScenePersonCard[];
  edges: SceneConnectorEdge[];
  bounds: {
    minX: number;
    minY: number;
    maxX: number;
    maxY: number;
    width: number;
    height: number;
  };
}
