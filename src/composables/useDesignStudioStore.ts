import { computed, ref, toRaw, watch, type Ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { open, save } from '@tauri-apps/plugin-dialog';
import { FALLBACK_LOCALE, resolveLocale } from '../locales/registry';
import type { Person, RootAncestorConfig } from './usePersons';
import { useLineageBranches } from './useLineageBranches';
import { LINEAGE_BRANCH_COLOR_PALETTE } from '../domain/lineage/branchHierarchy';
import {
  DEFAULT_BACKGROUND_CONFIG,
  DEFAULT_CARD_CONFIG,
  type DesignBackgroundConfig,
  type DesignCardConfig,
} from '../types/design';
import { buildDesignSceneGraph } from '../domain/design/sceneGraphBuilder';
import { computeAutoGridPlacements } from '../domain/design/tafelComposer';
import { DENSITY_PROFILE_SPECS } from '../domain/design/cardMetrics';
import {
  BRANCH_GAP_X,
  DOCKED_GROUP_GAP_X,
  computeSynchronizedContourLayout,
} from '../domain/design/contourLayoutEngine';
import { buildGlobalRoutingRequest } from '../domain/design/edgeRouter';
import { resolveGenealogyTree } from '../domain/design/lineageResolver';
import {
  parseSvgSnippetForZoneImport,
  targetZoneToExportSvgPath,
} from '../domain/design/affineTransform';
import {
  generateAnonymizedWireframeSvg,
  generateCompanionAiPrompt,
  renderAnonymizedWireframePng,
  type AiExportOptions,
  type AiImportValidationReport,
  type LgAiEnvelopeV1,
} from '../domain/design/aiLayoutContract';
import { extractPolygonFromPngFile } from '../domain/design/pngMaskToPolygon';
import {
  createDefaultLayoutOverride,
  createDefaultPlacementSettings,
  createDefaultTransform2D,
  normalizeAngleDeg,
  type CardDensityProfile,
  type CardScaleHarmonization,
  type DesignDocumentModel,
  type DesignSceneGraph,
  type DesignTargetZone,
  type DesignTreeBundle,
  type EdgeWaypointRule,
  type GroupDesignRule,
  type GrowthDirection,
  type LayoutOverride,
  type LineagePolicy,
  type MediaAssetMeta,
  type PersonDesignRule,
  type PlacementSettings,
  type ReviewReason,
  type RoutedGlobalEdgeCacheEntry,
  type ScenePersonCard,
  type SubtreeDisplayMode,
  type SubtreeMountRule,
  type TargetZoneShape,
  type Transform2D,
} from '../domain/design/sceneTypes';

// ============================================================================
// Rust IPC DTO Interfaces (snake_case matching design_repo.rs)
// ============================================================================

interface MediaAssetMetaDto {
  id: string;
  file_name: string;
  mime_type: string;
  width: number;
  height: number;
  byte_size: number;
  created_at: string;
}

interface Transform2DDto {
  x: number;
  y: number;
  rotation_deg: number;
  scale: number;
}

interface LayoutOverrideDto {
  offset_x: number;
  offset_y: number;
  rotation_deg: number;
  scale: number;
  is_pinned: boolean;
}

type TargetZoneShapeDto =
  | { kind: 'polygon'; points: [number, number][] }
  | {
      kind: 'circle_sector';
      cx: number;
      cy: number;
      inner_radius: number;
      outer_radius: number;
      start_angle_deg: number;
      end_angle_deg: number;
    }
  | { kind: 'svg_path'; d: string; view_box?: [number, number, number, number] | null };

interface DesignTargetZoneDto {
  id: string;
  name: string;
  sort_order: number;
  shape: TargetZoneShapeDto;
  guide_axis?: [number, number][] | null;
  allow_auto_rotation: boolean;
  target_fill_ratio: number;
}

interface CardScaleHarmonizationDto {
  mode: string;
  min_relative_scale: number;
  max_relative_scale: number;
  min_name_font_size_px: number;
  harmonize_card_profile: boolean;
}

interface PlacementSettingsDto {
  layout_mode: string;
  break_generation_levels: boolean;
  enable_force_relaxation: boolean;
  relaxation_iterations: number;
  container_padding_px: number;
  crossing_weight: number;
  computed_world_scale: number;
  scale_harmonization: CardScaleHarmonizationDto;
  bridge_style?: string;
  edge_obstacle_padding_px?: number;
  edge_line_spacing_px?: number;
  solved_origin_x?: number | null;
  solved_top_y?: number | null;
  show_panel_qr_codes?: boolean;
  panel_qr_base_url?: string | null;
}

interface PersonDesignRuleDto {
  person_id: string;
  is_hidden: boolean;
  custom_group_key: string | null;
  level_offset: number;
  implex_active_parent_id: string | null;
  split_children_by_marriage: boolean;
  layout_override?: LayoutOverrideDto;
  needs_review?: boolean;
  review_reason?: string | null;
  auto_placed_at?: string | null;
}

interface GroupDesignRuleDto {
  group_key: string;
  anchor_parent_id: string | null;
  max_columns_per_row: number | null;
  relative_delta_x: number;
  dock_target_group_key: string | null;
  custom_member_ids: string[] | null;
  level_override: number | null;
  detach_from_level_band?: boolean;
  target_zone_id?: string | null;
  auto_transform?: Transform2DDto | null;
  layout_override?: LayoutOverrideDto;
}

interface SubtreeMountRuleDto {
  anchor_person_id: string;
  sub_document_id: string;
  display_mode: string;
  relative_delta_x: number;
  target_zone_id?: string | null;
  detach_from_level_bands?: boolean;
  auto_transform?: Transform2DDto;
  layout_override?: LayoutOverrideDto;
}

interface EdgeWaypointRuleDto {
  edge_key: string;
  parent_person_id: string;
  lane_offset_delta: number;
  vertical_channel_delta_x: number;
  bus_offset_delta?: number;
  custom_waypoints?: [number, number][];
  is_pinned?: boolean;
}

export interface DesignDocumentDto {
  id: string;
  name: string;
  root_person_id: string;
  document_kind: string;
  growth_direction: string;
  lineage_policy: string;
  routing_style: string;
  enable_line_bridges: boolean;
  card_density_profile: string;
  card_config_json: string;
  card_display_config?: DesignCardConfig | null;
  bg_asset_id: string | null;
  bg_config_json: string | null;
  placement_settings?: PlacementSettingsDto;
  known_person_ids?: string[];
  show_master_root_tree?: boolean;
  target_zones?: DesignTargetZoneDto[];
  created_at: string;
  updated_at: string;
  person_rules: PersonDesignRuleDto[];
  group_rules: GroupDesignRuleDto[];
  subtree_mounts: SubtreeMountRuleDto[];
  edge_waypoints: EdgeWaypointRuleDto[];
}

export interface DesignDocumentSummaryDto {
  id: string;
  name: string;
  root_person_id: string;
  document_kind: 'master' | 'subtree';
  growth_direction: GrowthDirection;
  lineage_policy: LineagePolicy;
  card_density_profile: CardDensityProfile;
  created_at: string;
  updated_at: string;
}

export interface DesignTreeBundleDto {
  root_document: DesignDocumentDto;
  sub_documents: Record<string, DesignDocumentDto>;
  media_assets: Record<string, string>;
  media_metas: Record<string, MediaAssetMetaDto>;
}

export interface BreadcrumbItem {
  documentId: string;
  name: string;
  rootPersonId: string;
  documentKind: 'master' | 'subtree';
}

function dtoToOverride(dto?: LayoutOverrideDto | null, legacyDeltaX: number = 0): LayoutOverride {
  const base = createDefaultLayoutOverride();
  if (!dto) {
    return { ...base, offsetX: legacyDeltaX || 0 };
  }
  return {
    offsetX: dto.offset_x || legacyDeltaX || 0,
    offsetY: dto.offset_y || 0,
    rotationDeg: normalizeAngleDeg(dto.rotation_deg || 0),
    scale: dto.scale && dto.scale > 0 ? dto.scale : 1,
    isPinned: Boolean(dto.is_pinned),
  };
}

function overrideToDto(ovr?: LayoutOverride | null): LayoutOverrideDto {
  return {
    offset_x: ovr?.offsetX || 0,
    offset_y: ovr?.offsetY || 0,
    rotation_deg: normalizeAngleDeg(ovr?.rotationDeg || 0),
    scale: ovr?.scale && ovr.scale > 0 ? ovr.scale : 1,
    is_pinned: Boolean(ovr?.isPinned),
  };
}

function dtoToTransform(dto?: Transform2DDto | null): Transform2D {
  if (!dto) return createDefaultTransform2D();
  return {
    x: dto.x || 0,
    y: dto.y || 0,
    rotationDeg: normalizeAngleDeg(dto.rotation_deg || 0),
    scale: dto.scale && dto.scale > 0 ? dto.scale : 1,
  };
}

function transformToDto(t?: Transform2D | null): Transform2DDto {
  return {
    x: t?.x || 0,
    y: t?.y || 0,
    rotation_deg: normalizeAngleDeg(t?.rotationDeg || 0),
    scale: t?.scale && t.scale > 0 ? t.scale : 1,
  };
}

function dtoToTargetZone(dto: DesignTargetZoneDto): DesignTargetZone {
  let shape: TargetZoneShape;
  if (dto.shape.kind === 'circle_sector') {
    shape = {
      kind: 'circle_sector',
      cx: dto.shape.cx,
      cy: dto.shape.cy,
      innerRadius: dto.shape.inner_radius,
      outerRadius: dto.shape.outer_radius,
      startAngleDeg: dto.shape.start_angle_deg,
      endAngleDeg: dto.shape.end_angle_deg,
    };
  } else if (dto.shape.kind === 'svg_path') {
    shape = {
      kind: 'svg_path',
      d: dto.shape.d,
      viewBox: dto.shape.view_box ?? null,
    };
  } else {
    shape = {
      kind: 'polygon',
      points: dto.shape.points || [],
    };
  }
  return {
    id: dto.id,
    name: dto.name,
    sortOrder: dto.sort_order || 0,
    shape,
    guideAxis: dto.guide_axis ?? null,
    allowAutoRotation: Boolean(dto.allow_auto_rotation),
    targetFillRatio: dto.target_fill_ratio > 0 ? dto.target_fill_ratio : 0.65,
  };
}

function targetZoneToDto(z: DesignTargetZone): DesignTargetZoneDto {
  let shape: TargetZoneShapeDto;
  if (z.shape.kind === 'circle_sector') {
    shape = {
      kind: 'circle_sector',
      cx: z.shape.cx,
      cy: z.shape.cy,
      inner_radius: z.shape.innerRadius,
      outer_radius: z.shape.outerRadius,
      start_angle_deg: z.shape.startAngleDeg,
      end_angle_deg: z.shape.endAngleDeg,
    };
  } else if (z.shape.kind === 'svg_path') {
    shape = {
      kind: 'svg_path',
      d: z.shape.d,
      view_box: z.shape.viewBox ?? null,
    };
  } else {
    shape = {
      kind: 'polygon',
      points: z.shape.points,
    };
  }
  return {
    id: z.id,
    name: z.name,
    sort_order: z.sortOrder,
    shape,
    guide_axis: z.guideAxis ?? null,
    allow_auto_rotation: Boolean(z.allowAutoRotation),
    target_fill_ratio: z.targetFillRatio,
  };
}

function dtoToPlacementSettings(dto?: PlacementSettingsDto | null): PlacementSettings {
  const def = createDefaultPlacementSettings();
  if (!dto) return def;
  const harmMode =
    dto.scale_harmonization?.mode === 'bounded_ratio' ||
    dto.scale_harmonization?.mode === 'independent_fit'
      ? dto.scale_harmonization.mode
      : 'locked_uniform';
  const layoutMode =
    dto.layout_mode === 'flexible_hierarchy' || dto.layout_mode === 'shape_packed'
      ? dto.layout_mode
      : 'hierarchical_bands';
  return {
    layoutMode,
    breakGenerationLevels: Boolean(dto.break_generation_levels),
    enableForceRelaxation: Boolean(dto.enable_force_relaxation),
    relaxationIterations: dto.relaxation_iterations || def.relaxationIterations,
    containerPaddingPx: dto.container_padding_px ?? def.containerPaddingPx,
    crossingWeight: dto.crossing_weight ?? def.crossingWeight,
    computedWorldScale:
      dto.computed_world_scale && dto.computed_world_scale > 0 ? dto.computed_world_scale : 1,
    scaleHarmonization: {
      mode: harmMode,
      minRelativeScale:
        dto.scale_harmonization?.min_relative_scale ?? def.scaleHarmonization.minRelativeScale,
      maxRelativeScale:
        dto.scale_harmonization?.max_relative_scale ?? def.scaleHarmonization.maxRelativeScale,
      minNameFontSizePx:
        dto.scale_harmonization?.min_name_font_size_px ?? def.scaleHarmonization.minNameFontSizePx,
      harmonizeCardProfile: dto.scale_harmonization?.harmonize_card_profile !== false,
    },
    bridgeStyle: dto.bridge_style === 'gap' ? 'gap' : 'arc',
    edgeObstaclePaddingPx: dto.edge_obstacle_padding_px ?? def.edgeObstaclePaddingPx,
    edgeLineSpacingPx: dto.edge_line_spacing_px ?? def.edgeLineSpacingPx ?? 8,
    solvedOriginX: dto.solved_origin_x ?? null,
    solvedTopY: dto.solved_top_y ?? null,
    showPanelQrCodes: Boolean(dto.show_panel_qr_codes),
    panelQrBaseUrl: dto.panel_qr_base_url ?? undefined,
  };
}

function placementSettingsToDto(ps?: PlacementSettings | null): PlacementSettingsDto {
  const s = ps || createDefaultPlacementSettings();
  return {
    layout_mode: s.layoutMode,
    break_generation_levels: s.breakGenerationLevels,
    enable_force_relaxation: s.enableForceRelaxation,
    relaxation_iterations: s.relaxationIterations,
    container_padding_px: s.containerPaddingPx,
    crossing_weight: s.crossingWeight,
    computed_world_scale: s.computedWorldScale,
    scale_harmonization: {
      mode: s.scaleHarmonization.mode,
      min_relative_scale: s.scaleHarmonization.minRelativeScale,
      max_relative_scale: s.scaleHarmonization.maxRelativeScale,
      min_name_font_size_px: s.scaleHarmonization.minNameFontSizePx,
      harmonize_card_profile: s.scaleHarmonization.harmonizeCardProfile,
    },
    bridge_style: s.bridgeStyle === 'gap' ? 'gap' : 'arc',
    edge_obstacle_padding_px: s.edgeObstaclePaddingPx ?? 12,
    edge_line_spacing_px: s.edgeLineSpacingPx ?? 8,
    solved_origin_x: s.solvedOriginX ?? null,
    solved_top_y: s.solvedTopY ?? null,
    show_panel_qr_codes: Boolean(s.showPanelQrCodes),
    panel_qr_base_url: s.panelQrBaseUrl ?? null,
  };
}

export function dtoToModel(dto: DesignDocumentDto): DesignDocumentModel {
  let parsedCardCfg: Partial<DesignCardConfig> = {};
  try {
    parsedCardCfg = JSON.parse(dto.card_config_json || '{}');
  } catch {}
  let parsedBgCfg: Partial<DesignBackgroundConfig> = {};
  try {
    if (dto.bg_config_json) parsedBgCfg = JSON.parse(dto.bg_config_json);
  } catch {}

  const personRules: Record<string, PersonDesignRule> = {};
  for (const r of dto.person_rules || []) {
    const reason =
      r.review_reason === 'incremental_insert' ||
      r.review_reason === 'gedcom_merge' ||
      r.review_reason === 'manual'
        ? (r.review_reason as ReviewReason)
        : null;
    personRules[r.person_id] = {
      personId: r.person_id,
      isHidden: r.is_hidden,
      customGroupKey: r.custom_group_key,
      levelOffset: r.level_offset || 0,
      implexActiveParentId: r.implex_active_parent_id,
      splitChildrenByMarriage: r.split_children_by_marriage,
      layoutOverride: dtoToOverride(r.layout_override),
      needsReview: Boolean(r.needs_review),
      reviewReason: reason,
      autoPlacedAt: r.auto_placed_at ?? null,
    };
  }

  const groupRules: Record<string, GroupDesignRule> = {};
  for (const g of dto.group_rules || []) {
    const ovr = dtoToOverride(g.layout_override, g.relative_delta_x || 0);
    groupRules[g.group_key] = {
      groupKey: g.group_key,
      anchorParentId: g.anchor_parent_id,
      maxColumnsPerRow: g.max_columns_per_row,
      relativeDeltaX: ovr.offsetX,
      dockTargetGroupKey: g.dock_target_group_key,
      customMemberIds: g.custom_member_ids,
      levelOverride: g.level_override,
      detachFromLevelBand: Boolean(g.detach_from_level_band),
      targetZoneId: g.target_zone_id ?? null,
      autoTransform: g.auto_transform ? dtoToTransform(g.auto_transform) : null,
      layoutOverride: ovr,
    };
  }

  const subtreeMounts: Record<string, SubtreeMountRule> = {};
  for (const m of dto.subtree_mounts || []) {
    const ovr = dtoToOverride(m.layout_override, m.relative_delta_x || 0);
    subtreeMounts[m.anchor_person_id] = {
      anchorPersonId: m.anchor_person_id,
      subDocumentId: m.sub_document_id,
      displayMode:
        m.display_mode === 'detached_panel'
          ? 'detached_panel'
          : m.display_mode === 'capsule'
          ? 'capsule'
          : 'inline',
      relativeDeltaX: ovr.offsetX,
      targetZoneId: m.target_zone_id ?? null,
      detachFromLevelBands: Boolean(m.detach_from_level_bands),
      autoTransform: dtoToTransform(m.auto_transform),
      layoutOverride: ovr,
    };
  }

  const edgeWaypoints: Record<string, EdgeWaypointRule> = {};
  for (const w of dto.edge_waypoints || []) {
    edgeWaypoints[w.edge_key] = {
      edgeKey: w.edge_key,
      parentPersonId: w.parent_person_id,
      laneOffsetDelta: w.lane_offset_delta || 0,
      verticalChannelDeltaX: w.vertical_channel_delta_x || 0,
      busOffsetDelta: w.bus_offset_delta || 0,
      customWaypoints: w.custom_waypoints || [],
      isPinned: Boolean(w.is_pinned),
    };
  }

  return {
    id: dto.id,
    name: dto.name,
    rootPersonId: dto.root_person_id,
    documentKind: dto.document_kind === 'subtree' ? 'subtree' : 'master',
    growthDirection: dto.growth_direction === 'top_down' ? 'top_down' : 'bottom_up',
    lineagePolicy:
      dto.lineage_policy === 'matrilinear'
        ? 'matrilinear'
        : dto.lineage_policy === 'oldest_branch'
        ? 'oldest_branch'
        : 'patrilinear',
    routingStyle: dto.routing_style === 'organic_bezier' ? 'organic_bezier' : 'orthogonal_bus',
    enableLineBridges: dto.enable_line_bridges !== false,
    cardDensityProfile: (['detail', 'standard', 'compact_years', 'narrow'].includes(
      dto.card_density_profile
    )
      ? dto.card_density_profile
      : 'standard') as CardDensityProfile,
    cardConfig: { ...DEFAULT_CARD_CONFIG, ...parsedCardCfg, ...(dto.card_display_config || {}) },
    bgAssetId: dto.bg_asset_id || null,
    bgConfig: { ...DEFAULT_BACKGROUND_CONFIG, ...parsedBgCfg },
    placementSettings: dtoToPlacementSettings(dto.placement_settings),
    knownPersonIds: Array.isArray(dto.known_person_ids) ? [...dto.known_person_ids] : [],
    showMasterRootTree: dto.show_master_root_tree !== false,
    targetZones: (dto.target_zones || []).map(dtoToTargetZone),
    createdAt: dto.created_at,
    updatedAt: dto.updated_at,
    personRules,
    groupRules,
    subtreeMounts,
    edgeWaypoints,
  };
}

function modelToDto(m: DesignDocumentModel): DesignDocumentDto {
  return {
    id: m.id,
    name: m.name,
    root_person_id: m.rootPersonId,
    document_kind: m.documentKind,
    growth_direction: m.growthDirection,
    lineage_policy: m.lineagePolicy,
    routing_style: m.routingStyle,
    enable_line_bridges: m.enableLineBridges,
    card_density_profile: m.cardDensityProfile,
    card_config_json: JSON.stringify(m.cardConfig),
    card_display_config: m.cardConfig,
    bg_asset_id: m.bgAssetId,
    bg_config_json: JSON.stringify(m.bgConfig),
    placement_settings: placementSettingsToDto(m.placementSettings),
    known_person_ids: [...(m.knownPersonIds || [])],
    show_master_root_tree: m.showMasterRootTree !== false,
    target_zones: (m.targetZones || []).map(targetZoneToDto),
    created_at: m.createdAt,
    updated_at: m.updatedAt,
    person_rules: Object.values(m.personRules).map(pr => ({
      person_id: pr.personId,
      is_hidden: pr.isHidden,
      custom_group_key: pr.customGroupKey ?? null,
      level_offset: pr.levelOffset || 0,
      implex_active_parent_id: pr.implexActiveParentId ?? null,
      split_children_by_marriage: pr.splitChildrenByMarriage,
      layout_override: overrideToDto(pr.layoutOverride),
      needs_review: Boolean(pr.needsReview),
      review_reason: pr.reviewReason ?? null,
      auto_placed_at: pr.autoPlacedAt ?? null,
    })),
    group_rules: Object.values(m.groupRules).map(gr => ({
      group_key: gr.groupKey,
      anchor_parent_id: gr.anchorParentId ?? null,
      max_columns_per_row: gr.maxColumnsPerRow ?? null,
      relative_delta_x: gr.layoutOverride?.offsetX ?? gr.relativeDeltaX ?? 0,
      dock_target_group_key: gr.dockTargetGroupKey ?? null,
      custom_member_ids: gr.customMemberIds ?? null,
      level_override: gr.levelOverride ?? null,
      detach_from_level_band: Boolean(gr.detachFromLevelBand),
      target_zone_id: gr.targetZoneId ?? null,
      auto_transform: gr.autoTransform ? transformToDto(gr.autoTransform) : null,
      layout_override: overrideToDto(gr.layoutOverride),
    })),
    subtree_mounts: Object.values(m.subtreeMounts).map(sm => ({
      anchor_person_id: sm.anchorPersonId,
      sub_document_id: sm.subDocumentId,
      display_mode: sm.displayMode,
      relative_delta_x: sm.layoutOverride?.offsetX ?? sm.relativeDeltaX ?? 0,
      target_zone_id: sm.targetZoneId ?? null,
      detach_from_level_bands: Boolean(sm.detachFromLevelBands),
      auto_transform: transformToDto(sm.autoTransform),
      layout_override: overrideToDto(sm.layoutOverride),
    })),
    edge_waypoints: Object.values(m.edgeWaypoints).map(ew => ({
      edge_key: ew.edgeKey,
      parent_person_id: ew.parentPersonId,
      lane_offset_delta: ew.laneOffsetDelta || 0,
      vertical_channel_delta_x: ew.verticalChannelDeltaX || 0,
      bus_offset_delta: ew.busOffsetDelta || 0,
      custom_waypoints: ew.customWaypoints || [],
      is_pinned: Boolean(ew.isPinned),
    })),
  };
}

function createFreshDocument(
  rootPersonId: string,
  name: string,
  kind: 'master' | 'subtree',
  baseCardConfig?: Partial<DesignCardConfig>
): DesignDocumentModel {
  const now = new Date().toISOString();
  return {
    id: '',
    name,
    rootPersonId,
    documentKind: kind,
    growthDirection: 'bottom_up',
    lineagePolicy: 'patrilinear',
    routingStyle: 'orthogonal_bus',
    enableLineBridges: true,
    cardDensityProfile: 'standard',
    cardConfig: { ...DEFAULT_CARD_CONFIG, ...(baseCardConfig || {}) },
    bgAssetId: null,
    bgConfig: { ...DEFAULT_BACKGROUND_CONFIG },
    placementSettings: createDefaultPlacementSettings(),
    knownPersonIds: [],
    showMasterRootTree: true,
    targetZones: [],
    createdAt: now,
    updatedAt: now,
    personRules: {},
    groupRules: {},
    subtreeMounts: {},
    edgeWaypoints: {},
  };
}

function cloneDocModel(doc: DesignDocumentModel): DesignDocumentModel {
  return JSON.parse(JSON.stringify(toRaw(doc))) as DesignDocumentModel;
}

export interface UseDesignStudioOptions {
  persons: Ref<Person[]>;
  rootAncestors: Ref<RootAncestorConfig[]>;
  activeProbandId: Ref<string | null>;
  initialCardConfig?: Ref<DesignCardConfig>;
  locale: Ref<string>;
  activeTree?: Ref<string>;
}

const DRAFT_STORAGE_PREFIX = 'lineagegraph_design_v2_draft_';
const MAX_HISTORY = 50;

export function useDesignStudioStore(options: UseDesignStudioOptions) {
  const { persons, rootAncestors, activeProbandId, initialCardConfig, locale, activeTree } = options;

  // Zentrale Dokumenten-Registry (alle im aktiven Bundle geladenen Master + Sub-Bäume)
  const documentsById = ref<Record<string, DesignDocumentModel>>({});
  const mediaAssets = ref<Record<string, string>>({});
  const mediaMetas = ref<Record<string, MediaAssetMeta>>({});

  // Navigations-Stack (Breadcrumbs für beliebig tiefe Schachtelung)
  const breadcrumbStack = ref<BreadcrumbItem[]>([]);
  const activeDocumentId = ref<string>('');

  // Rust Constraint Solver Status (Stufe 3)
  interface DesignSolveProgressPayload {
    document_id: string;
    phase: string;
    percent: number;
    processed: number;
    total: number;
    message: string;
  }
  interface DesignSolveResultDto {
    bundle: DesignTreeBundleDto;
    computed_world_scale: number;
    master_card_scale: number;
    effective_layout_mode: string;
    overlap_count_after_relaxation: number;
    edge_crossing_estimate_before: number;
    edge_crossing_estimate_after: number;
    subtree_reports: {
      anchor_person_id: string;
      sub_document_id: string;
      resolved_zone_id: string | null;
      assignment_reason: string;
      auto_transform: Transform2DDto;
      applied_card_scale: number;
      is_pinned: boolean;
    }[];
    incremental_placements: {
      document_id: string;
      person_id: string;
      anchor_relative_id: string | null;
      offset_x: number;
      offset_y: number;
      needs_review: boolean;
    }[];
    elapsed_ms: number;
  }

  const isSolvingLayout = ref<boolean>(false);
  const solverProgress = ref<DesignSolveProgressPayload | null>(null);
  const resolvedZoneBySubtree = ref<
    Record<string, { zoneId: string | null; reason: string; appliedCardScale: number }>
  >({});
  const lastSolveSummary = ref<{
    computedWorldScale: number;
    masterCardScale: number;
    overlaps: number;
    crossingsBefore: number;
    crossingsAfter: number;
    elapsedMs: number;
    incrementalCount: number;
  } | null>(null);

  // Datenbank-Kataloge (Sub-Bäume strikt auf Nachkommen des gewählten Stammahns gefiltert)
  const savedMasterList = ref<DesignDocumentSummaryDto[]>([]);
  const allSubtreeSummaries = ref<DesignDocumentSummaryDto[]>([]);

  // Selektion & UI-Status
  const selectedPersonId = ref<string>('');
  const selectedGroupKey = ref<string>('');
  const selectedEdgeKey = ref<string>('');
  const selectedZoneId = ref<string>('');
  const selectedSubtreeAnchorId = ref<string>('');
  const showLevelGrid = ref<boolean>(true);
  const showTargetZones = ref<boolean>(true);
  const isSplitToolActive = ref<boolean>(false);
  const isInspectorCollapsed = ref<boolean>(false);
  const activeInspectorTab = ref<'cards' | 'zones' | 'reviews'>('cards');
  const activeZoneTool = ref<
    'none' | 'draw_polygon' | 'draw_circle' | 'draw_fan'
  >('none');
  const statusToast = ref<string>('');
  const errorToast = ref<string>('');
  const isDirty = ref<boolean>(false);
  const isLoading = ref<boolean>(false);
  const baseUpdatedAtById = ref<Record<string, string>>({});
  const hasExternalDesignConflict = ref<boolean>(false);
  let lastSeenDbDesignTimestamps: Record<string, string> = {};
  let localDbWriteInFlight = 0;

  async function syncDocumentTimestampsFromDb(docIds: string[]) {
    const validIds = Array.from(new Set(docIds.filter(id => id && !id.startsWith('draft_'))));
    if (validIds.length === 0) return;
    try {
      const allDocs = await invoke<DesignDocumentSummaryDto[]>('list_design_documents', {
        rootPersonId: null,
        documentKind: null,
      });
      const tsById = new Map<string, string>();
      for (const s of allDocs || []) {
        tsById.set(s.id, s.updated_at);
      }
      let updatedAny = false;
      for (const id of validIds) {
        const ts = tsById.get(id);
        if (!ts) continue;
        if (documentsById.value[id]) {
          documentsById.value[id].updatedAt = ts;
        }
        baseUpdatedAtById.value[id] = ts;
        lastSeenDbDesignTimestamps[id] = ts;
        updatedAny = true;
      }
      if (updatedAny) {
        hasExternalDesignConflict.value = false;
        saveDraftToLocal();
      }
    } catch (err) {
      console.warn('syncDocumentTimestampsFromDb fehlgeschlagen:', err);
    }
  }

  async function withLocalDbWrite<T>(docIds: string[], fn: () => Promise<T>): Promise<T> {
    localDbWriteInFlight++;
    try {
      const result = await fn();
      await syncDocumentTimestampsFromDb(docIds);
      return result;
    } finally {
      localDbWriteInFlight = Math.max(0, localDbWriteInFlight - 1);
    }
  }

  // Transientes 60fps Drag Preview
  const dragPreview = ref<{
    kind: 'group' | 'edge';
    key: string;
    dx: number;
    dy: number;
    segmentId?: string;
    snapGuide?: {
      axis: 'x' | 'y';
      coord: number;
      spanMin: number;
      spanMax: number;
      kind: 'same_edge' | 'foreign_disjoint' | 'foreign_parallel';
    } | null;
  } | null>(null);

  // Undo / Redo Stack auf aktives Dokument
  const undoStack = ref<DesignDocumentModel[]>([]);
  const redoStack = ref<DesignDocumentModel[]>([]);
  const layoutRevision = ref<number>(0);

  const effectiveRootId = computed<string>(() => {
    if (activeProbandId.value) return activeProbandId.value;
    if (rootAncestors.value.length > 0) return rootAncestors.value[0].person_id;
    return persons.value[0]?.id || '';
  });

  const activeStammahnMemberIds = computed<Set<string>>(() => {
    const rootId = effectiveRootId.value;
    const result = new Set<string>();
    if (!rootId) return result;

    const childrenByParent = new Map<string, string[]>();
    for (const p of persons.value) {
      if (p.proband_data && p.proband_data[rootId]) {
        result.add(p.id);
      }
      for (const pid of p.parent_ids || []) {
        if (!childrenByParent.has(pid)) childrenByParent.set(pid, []);
        childrenByParent.get(pid)!.push(p.id);
      }
    }

    const queue: string[] = [rootId];
    if (!result.has(rootId)) result.add(rootId);
    while (queue.length > 0) {
      const cur = queue.shift()!;
      for (const cid of childrenByParent.get(cur) || []) {
        if (!result.has(cid)) {
          result.add(cid);
          queue.push(cid);
        }
      }
    }
    return result;
  });

  function henrySegmentRank(tok: string): number {
    if (!tok) return 0;
    const ch = tok[0];
    if (ch >= '1' && ch <= '9') return ch.charCodeAt(0) - 48;
    if (ch >= 'A' && ch <= 'K') return 10 + (ch.charCodeAt(0) - 65);
    if (ch === 'X') {
      const n = parseInt(tok.slice(1), 10);
      return Number.isFinite(n) ? 20 + n : 999;
    }
    return ch.charCodeAt(0) + 100;
  }

  function tokenizeHenryCode(code: string): string[] {
    const tokens: string[] = [];
    for (let i = 0; i < code.length; i++) {
      if (code[i] === 'X') {
        let j = i + 1;
        while (j < code.length && code[j] >= '0' && code[j] <= '9') j++;
        tokens.push(code.slice(i, j));
        i = j - 1;
      } else {
        tokens.push(code[i]);
      }
    }
    return tokens;
  }

  function compareHenryCodes(a: string, b: string): number {
    if (a === b) return 0;
    if (!a) return 1;
    if (!b) return -1;
    const ta = tokenizeHenryCode(a);
    const tb = tokenizeHenryCode(b);
    const len = Math.min(ta.length, tb.length);
    for (let i = 0; i < len; i++) {
      const diff = henrySegmentRank(ta[i]) - henrySegmentRank(tb[i]);
      if (diff !== 0) return diff;
    }
    return ta.length - tb.length;
  }

  const stammahnHenryMap = computed<Map<string, string>>(() => {
    const map = new Map<string, string>();
    const rootId = effectiveRootId.value;
    if (!rootId) return map;

    const rootDocId = breadcrumbStack.value[0]?.documentId;
    const baseMaster =
      (rootDocId && documentsById.value[rootDocId]) || activeDocument.value;
    const syntheticMaster =
      baseMaster && baseMaster.rootPersonId === rootId
        ? baseMaster
        : createFreshDocument(rootId, '', 'master');
    const resolved = resolveGenealogyTree(
      syntheticMaster,
      persons.value,
      resolveLocale(locale.value) ?? FALLBACK_LOCALE,
      rootId,
      activeDocument.value || syntheticMaster
    );
    for (const [pid, meta] of resolved.resolvedMeta.entries()) {
      map.set(pid, meta.henryCode);
    }
    return map;
  });

  const activeRootStartCode = computed<string>(() => {
    const rootId = effectiveRootId.value;
    if (!rootId) return '1';
    const r = rootAncestors.value.find(x => x.person_id === rootId);
    return r?.starting_code || '1';
  });

  const { allLineageBranches, upsertLineageBranch, useResolvedBranchIndex } = useLineageBranches();
  const resolvedBranchIndex = useResolvedBranchIndex(() => ({
    rootPersonId: effectiveRootId.value || activeDocument.value?.rootPersonId,
    lineagePolicy: activeDocument.value?.lineagePolicy || 'patrilinear',
    persons: persons.value,
    startCode: activeRootStartCode.value,
    locale: resolveLocale(locale.value) ?? FALLBACK_LOCALE,
  }));

  function getPersonHenryCode(personId: string): string {
    if (!personId) return '';
    const card = sceneGraph.value?.cards.find(c => c.personId === personId);
    if (card?.henryCode) return card.henryCode;
    const resolvedCode = stammahnHenryMap.value.get(personId);
    if (resolvedCode) return resolvedCode;
    const rootId = effectiveRootId.value;
    const p = persons.value.find(x => x.id === personId);
    return (rootId && p?.proband_data?.[rootId]?.henry_code) || '';
  }

  const savedSubtreeList = computed<DesignDocumentSummaryDto[]>(() => {
    const rootId = effectiveRootId.value;
    if (!rootId) return [];
    const members = activeStammahnMemberIds.value;
    return allSubtreeSummaries.value
      .filter(s => members.has(s.root_person_id))
      .slice()
      .sort((a, b) =>
        compareHenryCodes(getPersonHenryCode(a.root_person_id), getPersonHenryCode(b.root_person_id))
      );
  });

  const activeDocument = computed<DesignDocumentModel | null>(() => {
    void layoutRevision.value;
    if (!activeDocumentId.value) return null;
    return documentsById.value[activeDocumentId.value] || null;
  });

  const currentBundle = computed<DesignTreeBundle | null>(() => {
    void layoutRevision.value;
    const doc = activeDocument.value;
    if (!doc || !doc.rootPersonId) return null;
    const subs: Record<string, DesignDocumentModel> = {};
    for (const [id, d] of Object.entries(documentsById.value)) {
      if (id !== doc.id) subs[id] = d;
    }
    return {
      masterRootPersonId: effectiveRootId.value || doc.rootPersonId,
      rootDocument: doc,
      subDocuments: subs,
      mediaAssets: mediaAssets.value,
      mediaMetas: mediaMetas.value,
    };
  });

  const routedGlobalEdges = ref<Record<string, RoutedGlobalEdgeCacheEntry>>({});
  const isRoutingGlobalEdges = ref<boolean>(false);
  let routeSeqCounter = 0;
  let routeDebounceTimer: ReturnType<typeof setTimeout> | null = null;
  let pendingRoutePromise: Promise<void> | null = null;

  const sceneGraph = computed<DesignSceneGraph | null>(() => {
    void layoutRevision.value;
    const b = currentBundle.value;
    if (!b) return null;
    const branchMetaByAnchorId = new Map<string, { color?: string; shortCode?: string; henryCode?: string }>();
    const idx = resolvedBranchIndex.value;
    if (idx?.branchByAnchorId) {
      for (const [aid, br] of idx.branchByAnchorId.entries()) {
        branchMetaByAnchorId.set(aid, {
          color: br.color || undefined,
          shortCode: br.short_code || undefined,
          henryCode: br.henryCode || undefined,
        });
      }
    }
    let defaultQrBaseUrl: string | undefined;
    try {
      defaultQrBaseUrl = localStorage.getItem('lineagegraph_share_viewer_url') || undefined;
    } catch {
      defaultQrBaseUrl = undefined;
    }
    return buildDesignSceneGraph(
      b,
      persons.value,
      resolveLocale(locale.value) ?? FALLBACK_LOCALE,
      routedGlobalEdges.value,
      { branchMetaByAnchorId, defaultQrBaseUrl }
    );
  });

  async function runGlobalRoutingNow(): Promise<void> {
    const b = currentBundle.value;
    if (!b) return;
    const loc = resolveLocale(locale.value) ?? FALLBACK_LOCALE;
    const layout = computeSynchronizedContourLayout(b, persons.value, loc);
    const req = buildGlobalRoutingRequest(b, layout);
    if (req.edges.length === 0) {
      if (Object.keys(routedGlobalEdges.value).length > 0) {
        routedGlobalEdges.value = {};
      }
      return;
    }

    const seq = ++routeSeqCounter;
    isRoutingGlobalEdges.value = true;
    try {
      const res = await invoke<{
        document_id: string;
        edges: RoutedGlobalEdgeCacheEntry[];
      }>('route_design_edges_global', { request: req });
      if (seq !== routeSeqCounter) return;
      const next: Record<string, RoutedGlobalEdgeCacheEntry> = {};
      for (const re of res.edges || []) {
        next[re.edge_key] = re;
      }
      routedGlobalEdges.value = next;
    } catch {
      // Fallback-Geometrie im Frontend bleibt nahtlos aktiv
    } finally {
      if (seq === routeSeqCounter) {
        isRoutingGlobalEdges.value = false;
      }
    }
  }

  function scheduleGlobalRoutingRefresh(immediate = false) {
    if (routeDebounceTimer !== null) {
      clearTimeout(routeDebounceTimer);
      routeDebounceTimer = null;
    }
    if (immediate) {
      pendingRoutePromise = runGlobalRoutingNow();
      return;
    }
    routeDebounceTimer = setTimeout(() => {
      routeDebounceTimer = null;
      pendingRoutePromise = runGlobalRoutingNow();
    }, 90);
  }

  async function ensureGlobalRoutingSettled(): Promise<void> {
    if (routeDebounceTimer !== null) {
      clearTimeout(routeDebounceTimer);
      routeDebounceTimer = null;
      pendingRoutePromise = runGlobalRoutingNow();
    }
    if (pendingRoutePromise) {
      await pendingRoutePromise;
    } else {
      await runGlobalRoutingNow();
    }
  }

  watch(
    [() => layoutRevision.value, () => activeDocumentId.value, () => persons.value.length],
    () => {
      scheduleGlobalRoutingRefresh(false);
    }
  );

  const canUndo = computed(() => undoStack.value.length > 0);
  const canRedo = computed(() => redoStack.value.length > 0);
  const isInSubtreeMode = computed(() => breadcrumbStack.value.length > 1);

  function showStatus(msg: string) {
    errorToast.value = '';
    statusToast.value = msg;
    setTimeout(() => {
      if (statusToast.value === msg) statusToast.value = '';
    }, 4000);
  }

  function showError(msg: string) {
    errorToast.value = msg;
    setTimeout(() => {
      if (errorToast.value === msg) errorToast.value = '';
    }, 6000);
  }

  function pushUndoSnapshot() {
    const cur = activeDocument.value;
    if (!cur) return;
    undoStack.value.push(cloneDocModel(cur));
    if (undoStack.value.length > MAX_HISTORY) {
      undoStack.value.shift();
    }
    redoStack.value = [];
    isDirty.value = true;
  }

  function undo() {
    if (undoStack.value.length === 0 || !activeDocument.value) return;
    redoStack.value.push(cloneDocModel(activeDocument.value));
    const prev = undoStack.value.pop()!;
    documentsById.value[prev.id] = prev;
    isDirty.value = true;
    layoutRevision.value++;
    saveDraftToLocal();
  }

  function redo() {
    if (redoStack.value.length === 0 || !activeDocument.value) return;
    undoStack.value.push(cloneDocModel(activeDocument.value));
    const next = redoStack.value.pop()!;
    documentsById.value[next.id] = next;
    isDirty.value = true;
    layoutRevision.value++;
    saveDraftToLocal();
  }

  function getDraftStorageKey(rootPersonId: string): string {
    const treeScope = (activeTree?.value || 'default').trim() || 'default';
    return `${DRAFT_STORAGE_PREFIX}${treeScope}__${rootPersonId}`;
  }

  function saveDraftToLocal() {
    layoutRevision.value++;
    const rootDoc =
      breadcrumbStack.value[0]?.documentId
        ? documentsById.value[breadcrumbStack.value[0].documentId]
        : activeDocument.value;
    if (!rootDoc || !rootDoc.rootPersonId) return;
    if (!isDirty.value) {
      clearDraftForRoot(rootDoc.rootPersonId);
      return;
    }
    try {
      const payload = {
        isDirty: true,
        baseUpdatedAtById: baseUpdatedAtById.value,
        activeDocumentId: activeDocumentId.value,
        breadcrumbStack: breadcrumbStack.value,
        documentsById: documentsById.value,
      };
      localStorage.setItem(getDraftStorageKey(rootDoc.rootPersonId), JSON.stringify(payload));
    } catch {}
  }

  function clearDraftForRoot(rootPersonId: string) {
    try {
      localStorage.removeItem(getDraftStorageKey(rootPersonId));
      localStorage.removeItem(`${DRAFT_STORAGE_PREFIX}${rootPersonId}`);
    } catch {}
  }

  // Einmalige Übernahme alter IndexedDB-Hintergrundbilder in SQLite media_assets
  async function migrateLegacyIndexedDbIfPresent() {
    if (typeof window === 'undefined' || !window.indexedDB) return;
    const flagKey = 'lineagegraph_idb_migrated_v2';
    if (localStorage.getItem(flagKey) === '1') return;

    try {
      const req = window.indexedDB.open('stammbaum_design_db', 1);
      req.onupgradeneeded = () => {
        // Store existierte noch nicht -> keine Migration nötig
      };
      req.onsuccess = async () => {
        const db = req.result;
        if (!db.objectStoreNames.contains('bg_images')) {
          db.close();
          localStorage.setItem(flagKey, '1');
          return;
        }
        const tx = db.transaction('bg_images', 'readonly');
        const store = tx.objectStore('bg_images');
        const getAllReq = store.getAll();
        getAllReq.onsuccess = async () => {
          const items = (getAllReq.result || []) as { id: string; dataUrl: string; fileName?: string }[];
          for (const item of items) {
            if (item?.dataUrl && item.dataUrl.startsWith('data:')) {
              try {
                await invoke('upload_design_media_asset', {
                  fileName: item.fileName || `${item.id}.png`,
                  dataUrl: item.dataUrl,
                  width: 600,
                  height: 600,
                });
              } catch {}
            }
          }
          db.close();
          localStorage.setItem(flagKey, '1');
        };
      };
    } catch {
      localStorage.setItem(flagKey, '1');
    }
  }

  async function refreshDocumentCatalogs() {
    try {
      const [masters, subtrees] = await Promise.all([
        invoke<DesignDocumentSummaryDto[]>('list_design_documents', {
          rootPersonId: effectiveRootId.value || null,
          documentKind: 'master',
        }),
        invoke<DesignDocumentSummaryDto[]>('list_design_documents', {
          rootPersonId: null,
          documentKind: 'subtree',
        }),
      ]);
      savedMasterList.value = masters || [];
      allSubtreeSummaries.value = subtrees || [];
    } catch (err) {
      console.error('Fehler beim Laden der Design-Kataloge:', err);
    }
  }

  function syncLineageRulesToDocs(
    sourceDoc: DesignDocumentModel,
    targetDocs: DesignDocumentModel[]
  ) {
    for (const target of targetDocs) {
      if (!target || target.id === sourceDoc.id) continue;
      target.lineagePolicy = sourceDoc.lineagePolicy;
      for (const [pid, srcRule] of Object.entries(sourceDoc.personRules || {})) {
        if (srcRule?.implexActiveParentId) {
          const dstRule = ensurePersonRule(target, pid);
          dstRule.implexActiveParentId = srcRule.implexActiveParentId;
        }
      }
    }
  }

  function hydrateBundle(bundleDto: DesignTreeBundleDto) {
    const rootModel = dtoToModel(bundleDto.root_document);
    const docs: Record<string, DesignDocumentModel> = {
      [rootModel.id]: rootModel,
    };
    const subModels: DesignDocumentModel[] = [];
    for (const [sid, sdto] of Object.entries(bundleDto.sub_documents || {})) {
      const subModel = dtoToModel(sdto);
      docs[sid] = subModel;
      subModels.push(subModel);
    }
    syncLineageRulesToDocs(rootModel, subModels);
    documentsById.value = docs;

    const nextBase: Record<string, string> = {};
    if (rootModel.id && !rootModel.id.startsWith('draft_') && rootModel.updatedAt) {
      nextBase[rootModel.id] = rootModel.updatedAt;
    }
    for (const subModel of subModels) {
      if (subModel.id && !subModel.id.startsWith('draft_') && subModel.updatedAt) {
        nextBase[subModel.id] = subModel.updatedAt;
      }
    }
    baseUpdatedAtById.value = nextBase;
    lastSeenDbDesignTimestamps = { ...lastSeenDbDesignTimestamps, ...nextBase };
    hasExternalDesignConflict.value = false;

    const assets: Record<string, string> = {};
    for (const [aid, dataUrl] of Object.entries(bundleDto.media_assets || {})) {
      assets[aid] = dataUrl;
    }
    mediaAssets.value = assets;

    const metas: Record<string, MediaAssetMeta> = {};
    for (const [aid, m] of Object.entries(bundleDto.media_metas || {})) {
      metas[aid] = {
        id: m.id,
        fileName: m.file_name,
        mimeType: m.mime_type,
        width: m.width,
        height: m.height,
        byteSize: m.byte_size,
        createdAt: m.created_at,
      };
    }
    mediaMetas.value = metas;

    activeDocumentId.value = rootModel.id;
    breadcrumbStack.value = [
      {
        documentId: rootModel.id,
        name: rootModel.name,
        rootPersonId: rootModel.rootPersonId,
        documentKind: rootModel.documentKind,
      },
    ];
    undoStack.value = [];
    redoStack.value = [];
    isDirty.value = false;
    selectedPersonId.value = '';
    selectedGroupKey.value = '';
    selectedEdgeKey.value = '';
    syncKnownPersonsAndFlagNew();
  }

  async function initStudioForActiveRoot() {
    const rootId = effectiveRootId.value;
    if (!rootId) return;
    isLoading.value = true;
    try {
      await migrateLegacyIndexedDbIfPresent();
      await refreshDocumentCatalogs();

      // 1. Nur echte ungesicherte Entwürfe aus localStorage wiederherstellen (verhindert Überschreiben durch fremde PCs)
      const draftRaw = localStorage.getItem(getDraftStorageKey(rootId));
      if (draftRaw) {
        try {
          const parsed = JSON.parse(draftRaw);
          if (
            parsed?.isDirty === true &&
            parsed?.activeDocumentId &&
            parsed?.documentsById?.[parsed.activeDocumentId]
          ) {
            const restoredDocs = parsed.documentsById as Record<string, DesignDocumentModel>;
            for (const d of Object.values(restoredDocs)) {
              d.cardConfig = { ...DEFAULT_CARD_CONFIG, ...(d.cardConfig || {}) };
              if (!d.placementSettings) {
                d.placementSettings = createDefaultPlacementSettings();
              }
              if (!Array.isArray(d.knownPersonIds)) {
                d.knownPersonIds = [];
              }
              if (!Array.isArray(d.targetZones)) {
                d.targetZones = [];
              }
              for (const pr of Object.values(d.personRules || {})) {
                if (!pr.layoutOverride) pr.layoutOverride = createDefaultLayoutOverride();
                pr.needsReview = Boolean(pr.needsReview);
              }
              for (const gr of Object.values(d.groupRules || {})) {
                if (!gr.layoutOverride) {
                  gr.layoutOverride = {
                    ...createDefaultLayoutOverride(),
                    offsetX: gr.relativeDeltaX || 0,
                  };
                }
              }
              for (const sm of Object.values(d.subtreeMounts || {})) {
                if (!sm.autoTransform) sm.autoTransform = createDefaultTransform2D();
                if (!sm.layoutOverride) {
                  sm.layoutOverride = {
                    ...createDefaultLayoutOverride(),
                    offsetX: sm.relativeDeltaX || 0,
                  };
                }
              }
            }
            documentsById.value = restoredDocs;
            breadcrumbStack.value = parsed.breadcrumbStack || [];
            activeDocumentId.value = parsed.activeDocumentId;
            baseUpdatedAtById.value = parsed.baseUpdatedAtById || {};
            isDirty.value = true;

            const summaryMap = new Map<string, string>();
            for (const m of savedMasterList.value) summaryMap.set(m.id, m.updated_at);
            for (const s of allSubtreeSummaries.value) summaryMap.set(s.id, s.updated_at);
            hasExternalDesignConflict.value = Object.entries(baseUpdatedAtById.value).some(
              ([docId, baseTs]) => {
                if (docId.startsWith('draft_')) return false;
                const remoteTs = summaryMap.get(docId);
                return Boolean(baseTs && remoteTs !== baseTs);
              }
            );

            // Fehlende Media-Assets nachladen
            const assetIds = new Set<string>();
            for (const d of Object.values(documentsById.value)) {
              if (d.bgAssetId && !mediaAssets.value[d.bgAssetId]) assetIds.add(d.bgAssetId);
            }
            for (const aid of assetIds) {
              const res = await invoke<{ meta: MediaAssetMetaDto; data_url: string } | null>(
                'get_design_media_asset',
                { assetId: aid }
              );
              if (res) {
                mediaAssets.value[aid] = res.data_url;
                mediaMetas.value[aid] = {
                  id: res.meta.id,
                  fileName: res.meta.file_name,
                  mimeType: res.meta.mime_type,
                  width: res.meta.width,
                  height: res.meta.height,
                  byteSize: res.meta.byte_size,
                  createdAt: res.meta.created_at,
                };
              }
            }
            syncKnownPersonsAndFlagNew();
            isLoading.value = false;
            return;
          } else {
            clearDraftForRoot(rootId);
          }
        } catch {
          clearDraftForRoot(rootId);
        }
      } else {
        try {
          localStorage.removeItem(`${DRAFT_STORAGE_PREFIX}${rootId}`);
        } catch {}
      }

      // 2. Zuletzt gespeichertes Master-Design für diesen Spitzenahn aus SQLite laden
      if (savedMasterList.value.length > 0) {
        await loadDocumentById(savedMasterList.value[0].id);
        return;
      }

      // 3. Frisches Standard-Design initialisieren
      const rootPerson = persons.value.find(p => p.id === rootId);
      const defaultName = rootPerson
        ? `Stammtafel ${rootPerson.surname || rootPerson.given_name || rootId}`
        : 'Neue Stammtafel';
      const fresh = createFreshDocument(
        rootId,
        defaultName,
        'master',
        initialCardConfig?.value
      );
      fresh.id = `draft_master_${rootId}`;
      documentsById.value = { [fresh.id]: fresh };
      activeDocumentId.value = fresh.id;
      breadcrumbStack.value = [
        {
          documentId: fresh.id,
          name: fresh.name,
          rootPersonId: fresh.rootPersonId,
          documentKind: 'master',
        },
      ];
      undoStack.value = [];
      redoStack.value = [];
      isDirty.value = false;
      baseUpdatedAtById.value = {};
      hasExternalDesignConflict.value = false;
      syncKnownPersonsAndFlagNew();
    } finally {
      isLoading.value = false;
    }
  }

  async function loadDocumentById(documentId: string) {
    isLoading.value = true;
    try {
      const bundle = await invoke<DesignTreeBundleDto>('load_design_tree_bundle', {
        documentId,
      });
      isSplitToolActive.value = false;
      hydrateBundle(bundle);
      saveDraftToLocal();
      showStatus(`Design "${bundle.root_document.name}" geladen.`);
    } catch (err) {
      showError(`Laden fehlgeschlagen: ${String(err)}`);
    } finally {
      isLoading.value = false;
    }
  }

  async function saveActiveDocument(
    asNewName?: string,
    forceOverwrite = false
  ): Promise<DesignDocumentSummaryDto | null> {
    const doc = activeDocument.value;
    if (!doc) return null;
    if (cardConfigSyncTimer) {
      clearTimeout(cardConfigSyncTimer);
      cardConfigSyncTimer = null;
    }
    localDbWriteInFlight++;
    try {
      const toSave = cloneDocModel(doc);
      const isNewDraft = toSave.id.startsWith('draft_');
      if (asNewName) {
        toSave.id = '';
        toSave.name = asNewName.trim();
        toSave.createdAt = new Date().toISOString();
      } else if (isNewDraft) {
        toSave.id = '';
      }

      const expectedUpdatedAt =
        !asNewName && !isNewDraft ? baseUpdatedAtById.value[doc.id] || doc.updatedAt || null : null;

      const summary = await invoke<DesignDocumentSummaryDto>('save_design_document_v2', {
        document: modelToDto(toSave),
        overwriteSameName: !asNewName && isNewDraft,
        expectedUpdatedAt,
        forceOverwrite,
      });

      const prevId = doc.id;
      toSave.id = summary.id;
      toSave.updatedAt = summary.updated_at;

      if (prevId !== summary.id) {
        delete documentsById.value[prevId];
        delete baseUpdatedAtById.value[prevId];
        // Referenzen in Breadcrumbs & Parent-Mounts aktualisieren
        for (const bc of breadcrumbStack.value) {
          if (bc.documentId === prevId) {
            bc.documentId = summary.id;
            bc.name = summary.name;
          }
        }
        for (const otherDoc of Object.values(documentsById.value)) {
          for (const mount of Object.values(otherDoc.subtreeMounts)) {
            if (mount.subDocumentId === prevId) {
              mount.subDocumentId = summary.id;
            }
          }
        }
        activeDocumentId.value = summary.id;
      } else {
        const bc = breadcrumbStack.value.find(b => b.documentId === summary.id);
        if (bc) bc.name = summary.name;
      }

      documentsById.value[summary.id] = toSave;
      baseUpdatedAtById.value[summary.id] = summary.updated_at;
      lastSeenDbDesignTimestamps[summary.id] = summary.updated_at;

      // Mitgeänderte Sub-Bäume des aktuellen Bundles beim Speichern ebenfalls in SQLite sichern
      if (!asNewName) {
        for (const [otherId, otherDoc] of Object.entries(documentsById.value)) {
          if (otherId === prevId || otherId === summary.id || otherId.startsWith('draft_')) continue;
          const otherExpectedUpdatedAt =
            baseUpdatedAtById.value[otherDoc.id] || otherDoc.updatedAt || null;
          const otherSummary = await invoke<DesignDocumentSummaryDto>('save_design_document_v2', {
            document: modelToDto(cloneDocModel(otherDoc)),
            overwriteSameName: false,
            expectedUpdatedAt: otherExpectedUpdatedAt,
            forceOverwrite,
          });
          otherDoc.updatedAt = otherSummary.updated_at;
          baseUpdatedAtById.value[otherDoc.id] = otherSummary.updated_at;
          lastSeenDbDesignTimestamps[otherDoc.id] = otherSummary.updated_at;
        }
      }

      isDirty.value = false;
      hasExternalDesignConflict.value = false;
      saveDraftToLocal();
      await refreshDocumentCatalogs();
      showStatus(`Arbeitsstand "${summary.name}" gespeichert.`);
      return summary;
    } catch (err) {
      const errStr = String(err);
      if (errStr.includes('DESIGN_CONFLICT')) {
        hasExternalDesignConflict.value = true;
        showError('Speicherkonflikt: Dieses Design wurde zwischenzeitlich extern geändert.');
      } else {
        showError(`Speichern fehlgeschlagen: ${errStr}`);
      }
      return null;
    } finally {
      localDbWriteInFlight = Math.max(0, localDbWriteInFlight - 1);
    }
  }

  async function reloadActiveFromDisk() {
    const rootId = effectiveRootId.value;
    const currentId = activeDocumentId.value;
    if (rootId) {
      clearDraftForRoot(rootId);
    }
    isDirty.value = false;
    hasExternalDesignConflict.value = false;
    await refreshDocumentCatalogs();
    const stillExists =
      currentId &&
      !currentId.startsWith('draft_') &&
      (savedMasterList.value.some(m => m.id === currentId) ||
        allSubtreeSummaries.value.some(s => s.id === currentId));
    if (stillExists) {
      await loadDocumentById(currentId);
    } else {
      await initStudioForActiveRoot();
    }
  }

  async function forceOverwriteActiveDocument(): Promise<DesignDocumentSummaryDto | null> {
    return saveActiveDocument(undefined, true);
  }

  async function handleExternalDesignSync(dbTimestamps: Record<string, string>) {
    if (localDbWriteInFlight > 0) {
      return;
    }
    const prevEntries = Object.entries(lastSeenDbDesignTimestamps);
    const nextEntries = Object.entries(dbTimestamps || {});
    const timestampsChanged =
      prevEntries.length !== nextEntries.length ||
      nextEntries.some(([id, ts]) => lastSeenDbDesignTimestamps[id] !== ts);

    if (timestampsChanged) {
      lastSeenDbDesignTimestamps = { ...(dbTimestamps || {}) };
      await refreshDocumentCatalogs();
    }

    const activeDocsChanged = Object.entries(baseUpdatedAtById.value).some(([docId, baseTs]) => {
      if (docId.startsWith('draft_')) return false;
      return dbTimestamps[docId] !== baseTs;
    });

    if (activeDocsChanged) {
      if (!isDirty.value) {
        await reloadActiveFromDisk();
        showStatus('Design wurde extern aktualisiert und neu geladen.');
      } else {
        hasExternalDesignConflict.value = true;
      }
      return;
    }

    if (
      timestampsChanged &&
      !isDirty.value &&
      (!activeDocument.value || activeDocument.value.id.startsWith('draft_')) &&
      savedMasterList.value.length > 0
    ) {
      await loadDocumentById(savedMasterList.value[0].id);
      showStatus('Design wurde extern erstellt und geladen.');
    }
  }

  async function deleteSavedDocument(documentId: string) {
    try {
      await invoke('delete_design_document_v2', { documentId });
      await refreshDocumentCatalogs();
      showStatus('Gespeichertes Design gelöscht.');
      if (activeDocumentId.value === documentId) {
        clearDraftForRoot(effectiveRootId.value);
        await initStudioForActiveRoot();
      }
    } catch (err) {
      showError(`Löschen fehlgeschlagen: ${String(err)}`);
    }
  }

  function resetToDefaultLayout() {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    doc.personRules = {};
    doc.groupRules = {};
    doc.edgeWaypoints = {};
    if (doc.placementSettings) {
      doc.placementSettings.solvedOriginX = null;
      doc.placementSettings.solvedTopY = null;
    }
    doc.growthDirection = 'bottom_up';
    doc.lineagePolicy = 'patrilinear';
    doc.routingStyle = 'orthogonal_bus';
    saveDraftToLocal();
    showStatus('Layout auf Standardregeln zurückgesetzt.');
  }

  // ============================================================================
  // Dokument-weite Strategien & Kachel-Einstellungen
  // ============================================================================

  function setGrowthDirection(dir: GrowthDirection) {
    const doc = activeDocument.value;
    if (!doc || doc.growthDirection === dir) return;
    pushUndoSnapshot();
    doc.growthDirection = dir;
    saveDraftToLocal();
  }

  function setLineagePolicy(policy: LineagePolicy) {
    const doc = activeDocument.value;
    if (!doc) return;
    const allDocs = Object.values(documentsById.value);
    if (doc.lineagePolicy === policy && allDocs.every(d => d.lineagePolicy === policy)) return;
    pushUndoSnapshot();
    doc.lineagePolicy = policy;
    for (const d of allDocs) {
      d.lineagePolicy = policy;
    }
    saveDraftToLocal();
  }

  function setEnableLineBridges(enabled: boolean) {
    const doc = activeDocument.value;
    if (!doc || doc.enableLineBridges === enabled) return;
    pushUndoSnapshot();
    doc.enableLineBridges = enabled;
    saveDraftToLocal();
  }

  const PROFILE_DEFAULT_CARD_OVERRIDES: Record<CardDensityProfile, Partial<DesignCardConfig>> = {
    detail: {
      showOnlyYears: false,
      showBirthPlace: true,
      showDeathPlace: true,
      showMarriagePlace: true,
      showOccupation: true,
      lifeDatesLayout: 'multi',
    },
    standard: {
      showOnlyYears: false,
      showBirthPlace: false,
      showDeathPlace: false,
      showMarriagePlace: false,
      showOccupation: false,
      lifeDatesLayout: 'single',
    },
    compact_years: {
      showOnlyYears: true,
      showBirthPlace: false,
      showChrPlace: false,
      showDeathPlace: false,
      showMarriagePlace: false,
      showSpouseBirthPlace: false,
      showSpouseDeathPlace: false,
      showOccupation: false,
      lifeDatesLayout: 'single',
    },
    narrow: {
      showOnlyYears: true,
      showBirthPlace: false,
      showChrPlace: false,
      showDeathPlace: false,
      showMarriagePlace: false,
      showSpouseBirthPlace: false,
      showSpouseDeathPlace: false,
      showOccupation: false,
      lifeDatesLayout: 'single',
    },
  };

  function setCardDensityProfile(profile: CardDensityProfile) {
    const doc = activeDocument.value;
    if (!doc || doc.cardDensityProfile === profile) return;
    pushUndoSnapshot();
    const nextCfg: DesignCardConfig = {
      ...doc.cardConfig,
      ...PROFILE_DEFAULT_CARD_OVERRIDES[profile],
    };
    documentsById.value = {
      ...documentsById.value,
      [doc.id]: {
        ...doc,
        cardDensityProfile: profile,
        cardConfig: nextCfg,
      },
    };
    saveDraftToLocal();
  }

  let cardConfigSyncTimer: ReturnType<typeof setTimeout> | null = null;

  function updateCardConfig(partial: Partial<DesignCardConfig>) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    const nextCfg: DesignCardConfig = { ...doc.cardConfig, ...partial };
    const nextDocs: Record<string, DesignDocumentModel> = { ...documentsById.value };
    nextDocs[doc.id] = { ...doc, cardConfig: nextCfg };
    const syncTargets: { id: string; cfg: DesignCardConfig }[] = [];
    if (doc.id && !doc.id.startsWith('draft_')) {
      syncTargets.push({ id: doc.id, cfg: nextCfg });
    }
    // Bei Änderungen am Master-Baum auch geladene Sub-Dokumente synchronisieren,
    // sodass sichtbare Kacheln sofort reagieren.
    if (doc.documentKind === 'master') {
      for (const [id, other] of Object.entries(nextDocs)) {
        if (id !== doc.id) {
          const otherCfg = { ...other.cardConfig, ...partial };
          nextDocs[id] = {
            ...other,
            cardConfig: otherCfg,
          };
          if (id && !id.startsWith('draft_') && doc.placementSettings?.scaleHarmonization?.harmonizeCardProfile !== false) {
            syncTargets.push({ id, cfg: otherCfg });
          }
        }
      }
    }
    documentsById.value = nextDocs;
    saveDraftToLocal();

    if (syncTargets.length > 0) {
      if (cardConfigSyncTimer) clearTimeout(cardConfigSyncTimer);
      cardConfigSyncTimer = setTimeout(async () => {
        localDbWriteInFlight++;
        try {
          for (const item of syncTargets) {
            try {
              const ts = await invoke<string>('update_design_card_display_config', {
                documentId: item.id,
                config: item.cfg,
              });
              if (documentsById.value[item.id]) {
                documentsById.value[item.id].updatedAt = ts;
              }
              baseUpdatedAtById.value[item.id] = ts;
              lastSeenDbDesignTimestamps[item.id] = ts;
            } catch {}
          }
          saveDraftToLocal();
        } finally {
          localDbWriteInFlight = Math.max(0, localDbWriteInFlight - 1);
        }
      }, 250);
    }
  }

  async function persistPlacementSettingsToDb(doc: DesignDocumentModel) {
    if (!doc.id || doc.id.startsWith('draft_')) return;
    localDbWriteInFlight++;
    try {
      const ts = await invoke<string>('update_design_placement_settings', {
        documentId: doc.id,
        settings: placementSettingsToDto(doc.placementSettings),
      });
      doc.updatedAt = ts;
      baseUpdatedAtById.value[doc.id] = ts;
      lastSeenDbDesignTimestamps[doc.id] = ts;
      saveDraftToLocal();
    } catch {} finally {
      localDbWriteInFlight = Math.max(0, localDbWriteInFlight - 1);
    }
  }

  function updatePlacementSettings(partial: Partial<PlacementSettings>) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    doc.placementSettings = {
      ...(doc.placementSettings || createDefaultPlacementSettings()),
      ...partial,
    };
    saveDraftToLocal();
    void persistPlacementSettingsToDb(doc);
  }

  function updateScaleHarmonization(partial: Partial<CardScaleHarmonization>) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    const prev = doc.placementSettings || createDefaultPlacementSettings();
    doc.placementSettings = {
      ...prev,
      scaleHarmonization: {
        ...prev.scaleHarmonization,
        ...partial,
      },
    };
    saveDraftToLocal();
    void persistPlacementSettingsToDb(doc);
  }

  // ============================================================================
  // Knoten-, Gruppen-, Wrapping-, Implex- & Wegpunkt-Manipulationen
  // ============================================================================

  function ensurePersonRule(doc: DesignDocumentModel, personId: string): PersonDesignRule {
    if (!doc.personRules[personId]) {
      doc.personRules[personId] = {
        personId,
        isHidden: false,
        customGroupKey: null,
        levelOffset: 0,
        implexActiveParentId: null,
        splitChildrenByMarriage: false,
        layoutOverride: createDefaultLayoutOverride(),
        needsReview: false,
        reviewReason: null,
        autoPlacedAt: null,
      };
    } else if (!doc.personRules[personId].layoutOverride) {
      doc.personRules[personId].layoutOverride = createDefaultLayoutOverride();
    }
    return doc.personRules[personId];
  }

  function ensureGroupRule(
    doc: DesignDocumentModel,
    groupKey: string,
    anchorParentId?: string | null
  ): GroupDesignRule {
    if (!doc.groupRules[groupKey]) {
      doc.groupRules[groupKey] = {
        groupKey,
        anchorParentId: anchorParentId ?? null,
        maxColumnsPerRow: null,
        relativeDeltaX: 0,
        dockTargetGroupKey: null,
        customMemberIds: null,
        levelOverride: null,
        detachFromLevelBand: false,
        targetZoneId: null,
        autoTransform: null,
        layoutOverride: createDefaultLayoutOverride(),
      };
    } else if (!doc.groupRules[groupKey].layoutOverride) {
      doc.groupRules[groupKey].layoutOverride = createDefaultLayoutOverride();
    }
    return doc.groupRules[groupKey];
  }

  function setGroupMaxColumns(groupKey: string, maxCols: number | null, anchorParentId?: string | null) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    const rule = ensureGroupRule(doc, groupKey, anchorParentId);
    rule.maxColumnsPerRow = maxCols && maxCols > 0 ? maxCols : null;
    if (rule.detachFromLevelBand || rule.autoTransform) {
      rule.layoutOverride.isPinned = true;
    }
    saveDraftToLocal();
  }

  function shiftGroupLevel(groupKey: string, memberIds: string[], deltaLevel: number) {
    const doc = activeDocument.value;
    if (!doc || deltaLevel === 0) return;

    // Gesamten zusammengefassten/angedockten Gruppenverband (dockClusterKey) im selben Dokument ermitteln
    const allGroups = sceneGraph.value?.groups || [];
    const targetGrp = allGroups.find(
      g => g.ownerDocumentId === doc.id && g.groupKey === groupKey
    );
    const clusterKey = targetGrp?.dockClusterKey || groupKey;
    const clusterGroups = allGroups.filter(
      g => g.ownerDocumentId === doc.id && (g.dockClusterKey || g.groupKey) === clusterKey
    );

    const affectedGroupKeys = new Set<string>([groupKey]);
    const affectedMemberIds = new Set<string>();

    if (clusterGroups.length > 0) {
      for (const cg of clusterGroups) {
        affectedGroupKeys.add(cg.groupKey);
        for (const mid of cg.memberIds) {
          affectedMemberIds.add(mid);
        }
      }
    } else {
      for (const mid of memberIds) {
        affectedMemberIds.add(mid);
      }
    }

    if (affectedMemberIds.size === 0) return;

    // Bei deltaLevel < 0 muss das minimale levelOffset über alle Gruppen/Mitglieder des Verbunds > 0 sein,
    // damit kein Teilverbund bei 0 hängen bleibt und der angedockte Verbund nicht zerreißt
    if (deltaLevel < 0) {
      let minOffset = Infinity;
      for (const mid of affectedMemberIds) {
        const curOff = doc.personRules[mid]?.levelOffset || 0;
        if (curOff < minOffset) minOffset = curOff;
      }
      if (!Number.isFinite(minOffset) || minOffset <= 0) {
        return;
      }
    }

    pushUndoSnapshot();
    for (const mid of affectedMemberIds) {
      const pr = ensurePersonRule(doc, mid);
      pr.levelOffset = Math.max(0, (pr.levelOffset || 0) + deltaLevel);
    }
    for (const gk of affectedGroupKeys) {
      const existingRule = doc.groupRules[gk];
      if (existingRule) {
        existingRule.levelOverride = null;
        if (existingRule.detachFromLevelBand || existingRule.autoTransform) {
          existingRule.layoutOverride.isPinned = true;
        }
      }
    }
    saveDraftToLocal();
  }

  function resolveEditableGroupTarget(
    groupKey: string,
    anchorParentId?: string | null
  ): { headKey: string; anchorParentId: string | null } {
    const groups = sceneGraph.value?.groups || [];
    const sceneGrp = groups.find(g => g.groupKey === groupKey);
    const headKey = sceneGrp?.dockClusterKey || groupKey;
    const headSceneGrp = groups.find(g => g.groupKey === headKey);
    return {
      headKey,
      anchorParentId: headSceneGrp?.anchorParentId ?? anchorParentId ?? null,
    };
  }

  function beginInteractiveDrag() {
    pushUndoSnapshot();
  }

  function finishInteractiveDrag() {
    saveDraftToLocal();
  }

  function resolveOwnerDocForPerson(personId: string): DesignDocumentModel | null {
    const doc = activeDocument.value;
    if (!doc || !personId) return null;
    if (doc.personRules[personId]) return doc;
    const card = sceneGraph.value?.cards.find(c => c.personId === personId && !c.isCapsule);
    if (card?.ownerDocumentId && documentsById.value[card.ownerDocumentId]) {
      return documentsById.value[card.ownerDocumentId];
    }
    return doc;
  }

  function getCardManualOffset(personId: string): { x: number; y: number } {
    const doc = resolveOwnerDocForPerson(personId);
    if (!doc || !personId) return { x: 0, y: 0 };
    const pr = doc.personRules[personId];
    if (pr?.layoutOverride) {
      return {
        x: pr.layoutOverride.offsetX || 0,
        y: pr.layoutOverride.offsetY || 0,
      };
    }
    const rule = doc.groupRules[`__card_offset__::${personId}`];
    return {
      x: rule?.relativeDeltaX || 0,
      y: 0,
    };
  }

  function getGroupRelativeX(groupKey: string): number {
    const doc = activeDocument.value;
    if (!doc || !groupKey) return 0;
    const sceneGrp = sceneGraph.value?.groups.find(g => g.groupKey === groupKey);
    const headKey = sceneGrp?.dockClusterKey || groupKey;
    const rule = doc.groupRules[headKey];
    return rule?.layoutOverride?.offsetX ?? rule?.relativeDeltaX ?? 0;
  }

  function getGroupOffsetY(groupKey: string): number {
    const doc = activeDocument.value;
    if (!doc || !groupKey) return 0;
    const sceneGrp = sceneGraph.value?.groups.find(g => g.groupKey === groupKey);
    const headKey = sceneGrp?.dockClusterKey || groupKey;
    return doc.groupRules[headKey]?.layoutOverride?.offsetY ?? 0;
  }

  function setCardManualOffset(personId: string, offsetX: number, offsetY: number) {
    const doc = resolveOwnerDocForPerson(personId);
    if (!doc || !personId) return;
    const pr = ensurePersonRule(doc, personId);
    pr.layoutOverride.offsetX = Math.round(offsetX);
    pr.layoutOverride.offsetY = Math.round(offsetY);
    pr.layoutOverride.isPinned = true;
    // WICHTIG (Leitplanke 3): needsReview bleibt zwingend erhalten!
    delete doc.groupRules[`__card_offset__::${personId}`];
    isDirty.value = true;
    layoutRevision.value++;
  }

  function togglePersonPinned(personId: string) {
    const doc = resolveOwnerDocForPerson(personId);
    if (!doc || !personId) return;
    pushUndoSnapshot();
    const pr = ensurePersonRule(doc, personId);
    pr.layoutOverride.isPinned = !pr.layoutOverride.isPinned;
    saveDraftToLocal();
  }

  function setGroupRelativeXLive(groupKey: string, targetDeltaX: number, anchorParentId?: string | null, draggedPersonId?: string) {
    const doc = activeDocument.value;
    if (!doc || !groupKey) return;
    const target = resolveEditableGroupTarget(groupKey, anchorParentId);
    const rule = ensureGroupRule(doc, target.headKey, target.anchorParentId);
    const rounded = Math.round(targetDeltaX * 10) / 10;
    rule.relativeDeltaX = rounded;
    rule.layoutOverride.offsetX = rounded;
    rule.layoutOverride.isPinned = true;
    if (draggedPersonId) {
      const pr = ensurePersonRule(doc, draggedPersonId);
      pr.layoutOverride.isPinned = true;
    }
    isDirty.value = true;
    layoutRevision.value++;
  }

  function setGroup2DOffsetLive(
    groupKey: string,
    targetOffsetX: number,
    targetOffsetY: number,
    anchorParentId?: string | null,
    draggedPersonId?: string
  ) {
    const doc = activeDocument.value;
    if (!doc || !groupKey) return;
    const target = resolveEditableGroupTarget(groupKey, anchorParentId);
    const rule = ensureGroupRule(doc, target.headKey, target.anchorParentId);
    const rx = Math.round(targetOffsetX * 10) / 10;
    const ry = Math.round(targetOffsetY * 10) / 10;
    rule.relativeDeltaX = rx;
    rule.layoutOverride.offsetX = rx;
    rule.layoutOverride.offsetY = ry;
    rule.layoutOverride.isPinned = true;
    if (draggedPersonId) {
      const pr = ensurePersonRule(doc, draggedPersonId);
      pr.layoutOverride.isPinned = true;
    }
    isDirty.value = true;
    layoutRevision.value++;
  }

  function getLevelGapDelta(lowerLevel: number): number {
    const doc = activeDocument.value;
    if (!doc) return 0;
    return doc.groupRules[`__level_gap__::${lowerLevel}`]?.relativeDeltaX ?? 0;
  }

  function setLevelGapLive(lowerLevel: number, deltaPx: number) {
    const doc = activeDocument.value;
    if (!doc) return;
    const ruleKey = `__level_gap__::${lowerLevel}`;
    const rule = ensureGroupRule(doc, ruleKey, null);
    rule.relativeDeltaX = Math.round(deltaPx * 10) / 10;
    isDirty.value = true;
    layoutRevision.value++;
  }

  function adjustLevelGap(lowerLevel: number, stepPx: number) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    const cur = getLevelGapDelta(lowerLevel);
    const ruleKey = `__level_gap__::${lowerLevel}`;
    const rule = ensureGroupRule(doc, ruleKey, null);
    rule.relativeDeltaX = Math.round((cur + stepPx) * 10) / 10;
    saveDraftToLocal();
  }

  function resetLevelGap(lowerLevel: number) {
    const doc = activeDocument.value;
    if (!doc) return;
    const ruleKey = `__level_gap__::${lowerLevel}`;
    if (!doc.groupRules[ruleKey]) return;
    pushUndoSnapshot();
    delete doc.groupRules[ruleKey];
    saveDraftToLocal();
  }

  function dockGroupCluster(
    sourceGroupKey: string,
    targetGroupKey: string,
    preferredSide?: 'left' | 'right',
    skipUndo: boolean = false
  ) {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    if (!doc || !sg) return;
    const srcGrp = sg.groups.find(g => g.groupKey === sourceGroupKey);
    const tgtGrp = sg.groups.find(g => g.groupKey === targetGroupKey);
    if (!srcGrp || !tgtGrp) return;
    if (srcGrp.ownerDocumentId !== doc.id || tgtGrp.ownerDocumentId !== doc.id) return;
    if (srcGrp.level !== tgtGrp.level) return;

    const srcClusterKey = srcGrp.dockClusterKey || srcGrp.groupKey;
    const tgtClusterKey = tgtGrp.dockClusterKey || tgtGrp.groupKey;
    if (srcClusterKey === tgtClusterKey) return;

    const sameLevelOwned = sg.groups.filter(
      g => g.ownerDocumentId === doc.id && g.level === srcGrp.level
    );
    const srcClusterGroups = sameLevelOwned
      .filter(g => (g.dockClusterKey || g.groupKey) === srcClusterKey)
      .sort((a, b) => a.x - b.x);
    const tgtClusterGroups = sameLevelOwned
      .filter(g => (g.dockClusterKey || g.groupKey) === tgtClusterKey)
      .sort((a, b) => a.x - b.x);

    if (srcClusterGroups.length === 0 || tgtClusterGroups.length === 0) return;

    const srcHead = srcClusterGroups[0];
    const srcTail = srcClusterGroups[srcClusterGroups.length - 1];
    const tgtHead = tgtClusterGroups[0];
    const tgtTail = tgtClusterGroups[tgtClusterGroups.length - 1];

    const side: 'left' | 'right' =
      preferredSide ?? (srcGrp.x + srcGrp.width / 2 >= tgtGrp.x + tgtGrp.width / 2 ? 'left' : 'right');

    if (!skipUndo) pushUndoSnapshot();

    if (side === 'left') {
      // Ziel-Cluster steht LINKS vom Quell-Cluster -> Quell-Kopf dockt ans rechte Ende des Ziel-Clusters an
      const srcHeadRule = ensureGroupRule(doc, srcHead.groupKey, srcHead.anchorParentId);
      srcHeadRule.dockTargetGroupKey = tgtTail.groupKey;
      srcHeadRule.relativeDeltaX = 0;
    } else {
      // Ziel-Cluster steht RECHTS vom Quell-Cluster -> Quell-Cluster rückt bündig an Ziel-Kopf, Ziel-Kopf folgt Quell-Ende
      const srcRightEdge = Math.max(...srcClusterGroups.map(g => g.x + g.width));
      const shiftRight = tgtHead.x - DOCKED_GROUP_GAP_X - srcRightEdge;
      const srcHeadRule = ensureGroupRule(doc, srcHead.groupKey, srcHead.anchorParentId);
      srcHeadRule.relativeDeltaX = Math.round(((srcHeadRule.relativeDeltaX || 0) + shiftRight) * 10) / 10;

      const tgtHeadRule = ensureGroupRule(doc, tgtHead.groupKey, tgtHead.anchorParentId);
      tgtHeadRule.dockTargetGroupKey = srcTail.groupKey;
      tgtHeadRule.relativeDeltaX = 0;
    }

    isDirty.value = true;
    layoutRevision.value++;
    saveDraftToLocal();
  }

  function dockClusterToNeighbor(groupKey: string, direction: 'left' | 'right'): boolean {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    if (!doc || !sg) return false;
    const curGrp = sg.groups.find(g => g.groupKey === groupKey);
    if (!curGrp || curGrp.ownerDocumentId !== doc.id) return false;

    const curClusterKey = curGrp.dockClusterKey || curGrp.groupKey;
    const sameLevelOwned = sg.groups.filter(
      g => g.ownerDocumentId === doc.id && g.level === curGrp.level
    );
    const curClusterGroups = sameLevelOwned
      .filter(g => (g.dockClusterKey || g.groupKey) === curClusterKey)
      .sort((a, b) => a.x - b.x);
    if (curClusterGroups.length === 0) return false;

    const curMinX = curClusterGroups[0].x;
    const curMaxRight = Math.max(...curClusterGroups.map(g => g.x + g.width));

    const otherGroups = sameLevelOwned.filter(
      g => (g.dockClusterKey || g.groupKey) !== curClusterKey
    );

    if (direction === 'left') {
      const leftCandidates = otherGroups
        .filter(g => g.x + g.width <= curMinX + curGrp.width / 2)
        .sort((a, b) => b.x + b.width - (a.x + a.width));
      const neighbor = leftCandidates[0];
      if (!neighbor) return false;
      dockGroupCluster(groupKey, neighbor.groupKey, 'left');
      return true;
    } else {
      const rightCandidates = otherGroups
        .filter(g => g.x >= curMaxRight - curGrp.width / 2)
        .sort((a, b) => a.x - b.x);
      const neighbor = rightCandidates[0];
      if (!neighbor) return false;
      dockGroupCluster(groupKey, neighbor.groupKey, 'right');
      return true;
    }
  }

  function undockGroup(groupKey: string) {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    if (!doc || !sg) return;
    const grp = sg.groups.find(g => g.groupKey === groupKey);
    if (!grp || grp.ownerDocumentId !== doc.id) return;

    const curTarget = doc.groupRules[groupKey]?.dockTargetGroupKey ?? grp.dockTargetGroupKey ?? null;
    const followers = Object.values(doc.groupRules).filter(r => r.dockTargetGroupKey === groupKey);
    if (!curTarget && followers.length === 0) return;

    pushUndoSnapshot();
    if (curTarget) {
      // Kette sauber schließen, falls andere Gruppen direkt an dieser Gruppe angedockt waren
      for (const f of followers) {
        f.dockTargetGroupKey = curTarget;
      }
      if (doc.groupRules[groupKey]) {
        doc.groupRules[groupKey].dockTargetGroupKey = null;
      }
    } else {
      // Cluster-Kopf löst seine direkten Nachfolger
      for (const f of followers) {
        f.dockTargetGroupKey = null;
      }
    }
    isDirty.value = true;
    layoutRevision.value++;
    saveDraftToLocal();
  }

  function detachCardFromSiblingGroup(personId: string) {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    if (!doc || !sg) return;
    const card = sg.cards.find(c => c.personId === personId);
    if (!card || card.ownerDocumentId !== doc.id) return;
    const grp = sg.groups.find(g => g.groupKey === card.groupKey);
    if (!grp || grp.memberIds.length < 2) return;

    pushUndoSnapshot();
    const pr = ensurePersonRule(doc, personId);
    pr.customGroupKey = `${doc.id}::detached_${personId}`;
    saveDraftToLocal();
  }

  function reattachCardToSiblingGroup(personId: string) {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    if (!doc || !sg) return;
    const card = sg.cards.find(c => c.personId === personId);
    if (!card || card.ownerDocumentId !== doc.id) return;
    const pr = doc.personRules[personId];
    if (!pr?.customGroupKey) return;

    pushUndoSnapshot();
    const oldDetachedKey = pr.customGroupKey;
    pr.customGroupKey = null;

    // Verwaiste Dock-Ketten von der aufgelösten Einzelgruppe bereinigen
    const detachedRule = doc.groupRules[oldDetachedKey];
    const oldTarget = detachedRule?.dockTargetGroupKey ?? null;
    for (const r of Object.values(doc.groupRules)) {
      if (r.dockTargetGroupKey === oldDetachedKey) {
        r.dockTargetGroupKey = oldTarget;
      }
    }
    delete doc.groupRules[oldDetachedKey];
    saveDraftToLocal();
  }

  function splitSiblingGroupAtIndex(groupKey: string, splitAfterIndex: number) {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    if (!doc || !sg) return;
    const grp = sg.groups.find(g => g.groupKey === groupKey);
    if (!grp || grp.ownerDocumentId !== doc.id) return;
    if (grp.memberIds.length < 2 || splitAfterIndex < 0 || splitAfterIndex >= grp.memberIds.length - 1) {
      return;
    }

    pushUndoSnapshot();
    const leftMembers = grp.memberIds.slice(0, splitAfterIndex + 1);
    const rightMembers = grp.memberIds.slice(splitAfterIndex + 1);
    const basePrefix = grp.anchorParentId
      ? `${doc.id}::grp_${grp.anchorParentId}`
      : `${doc.id}::grp_root`;
    const rightGroupKey = `${basePrefix}::split_${rightMembers[0]}`;

    const leftAlreadyCustom = leftMembers.some(mid => Boolean(doc.personRules[mid]?.customGroupKey));
    if (leftAlreadyCustom || grp.groupKey !== basePrefix) {
      for (const mid of leftMembers) {
        ensurePersonRule(doc, mid).customGroupKey = grp.groupKey;
      }
    }
    for (const mid of rightMembers) {
      ensurePersonRule(doc, mid).customGroupKey = rightGroupKey;
    }

    const oldGroupRule = doc.groupRules[grp.groupKey];
    const rightRule = ensureGroupRule(doc, rightGroupKey, grp.anchorParentId);
    rightRule.maxColumnsPerRow = oldGroupRule?.maxColumnsPerRow ?? null;
    rightRule.levelOverride = oldGroupRule?.levelOverride ?? null;
    rightRule.dockTargetGroupKey = null;
    rightRule.relativeDeltaX = 0;

    // Rechts angedockte Nachbarn bleiben an der rechten Teilgruppe verankert
    for (const [k, r] of Object.entries(doc.groupRules)) {
      if (k !== rightGroupKey && r.dockTargetGroupKey === grp.groupKey) {
        r.dockTargetGroupKey = rightGroupKey;
      }
    }

    layoutRevision.value++;
    const updatedSg = sceneGraph.value;
    const newLeftGrp = updatedSg?.groups.find(g => g.groupKey === grp.groupKey);
    const newRightGrp = updatedSg?.groups.find(g => g.groupKey === rightGroupKey);
    if (newLeftGrp && newRightGrp) {
      const desiredRightX = newLeftGrp.x + newLeftGrp.width + BRANCH_GAP_X;
      rightRule.relativeDeltaX = Math.round((desiredRightX - newRightGrp.x) * 10) / 10;
      layoutRevision.value++;
    }

    isDirty.value = true;
    saveDraftToLocal();
    showStatus('Gruppe an der gewählten Stelle aufgetrennt.');
  }

  function splitDockedClusterAtGroup(rightGroupKey: string) {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    if (!doc || !sg) return;
    const rightGrp = sg.groups.find(g => g.groupKey === rightGroupKey);
    if (!rightGrp || rightGrp.ownerDocumentId !== doc.id) return;

    const leftTargetKey =
      doc.groupRules[rightGroupKey]?.dockTargetGroupKey ?? rightGrp.dockTargetGroupKey ?? null;
    if (!leftTargetKey) return;

    pushUndoSnapshot();
    const rightRule = ensureGroupRule(doc, rightGroupKey, rightGrp.anchorParentId);
    rightRule.dockTargetGroupKey = null;
    rightRule.relativeDeltaX = 0;
    layoutRevision.value++;

    const updatedSg = sceneGraph.value;
    const newLeftGrp = updatedSg?.groups.find(g => g.groupKey === leftTargetKey);
    const newRightGrp = updatedSg?.groups.find(g => g.groupKey === rightGroupKey);
    if (newLeftGrp && newRightGrp) {
      const desiredX = newLeftGrp.x + newLeftGrp.width + BRANCH_GAP_X;
      rightRule.relativeDeltaX = Math.round((desiredX - newRightGrp.x) * 10) / 10;
      layoutRevision.value++;
    }

    isDirty.value = true;
    saveDraftToLocal();
    showStatus('Angedockter Gruppen-Verband an der Trennstelle gelöst.');
  }

  function mergeSplitSiblingGroups(groupKey: string) {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    if (!doc || !sg) return;
    const grp = sg.groups.find(g => g.groupKey === groupKey);
    if (!grp || grp.ownerDocumentId !== doc.id) return;

    const siblingParts = sg.groups.filter(
      g =>
        g.ownerDocumentId === doc.id &&
        g.anchorParentId === grp.anchorParentId &&
        (g.marriageIndex ?? null) === (grp.marriageIndex ?? null)
    );
    const customKeysUsed = new Set<string>();
    for (const part of siblingParts) {
      for (const mid of part.memberIds) {
        const ck = doc.personRules[mid]?.customGroupKey;
        if (ck) customKeysUsed.add(ck);
      }
    }
    if (customKeysUsed.size === 0) return;

    pushUndoSnapshot();
    for (const part of siblingParts) {
      for (const mid of part.memberIds) {
        if (doc.personRules[mid]) {
          doc.personRules[mid].customGroupKey = null;
        }
      }
    }

    const basePrefix = grp.anchorParentId
      ? `${doc.id}::grp_${grp.anchorParentId}`
      : `${doc.id}::grp_root`;
    const naturalFallbackKey =
      siblingParts.find(p => !customKeysUsed.has(p.groupKey))?.groupKey || basePrefix;

    for (const r of Object.values(doc.groupRules)) {
      if (r.dockTargetGroupKey && customKeysUsed.has(r.dockTargetGroupKey)) {
        r.dockTargetGroupKey =
          r.groupKey === naturalFallbackKey ? null : naturalFallbackKey;
      }
    }
    for (const oldKey of customKeysUsed) {
      if (oldKey !== naturalFallbackKey) {
        delete doc.groupRules[oldKey];
      }
    }

    isDirty.value = true;
    layoutRevision.value++;
    saveDraftToLocal();
    showStatus('Getrennte Geschwister-Teilgruppen wieder zusammengeführt.');
  }

  function hasManualOffset(personId?: string | null, groupKey?: string | null): boolean {
    const doc = activeDocument.value;
    if (!doc) return false;
    if (personId) {
      const pDoc = resolveOwnerDocForPerson(personId) || doc;
      const pr = pDoc.personRules[personId];
      if (
        pr?.layoutOverride &&
        (Math.abs(pr.layoutOverride.offsetX || 0) >= 0.5 ||
          Math.abs(pr.layoutOverride.offsetY || 0) >= 0.5 ||
          Math.abs(pr.layoutOverride.rotationDeg || 0) >= 0.5 ||
          Math.abs((pr.layoutOverride.scale || 1) - 1) >= 0.01)
      ) {
        return true;
      }
      const c = pDoc.groupRules[`__card_offset__::${personId}`];
      if (c && Math.abs(c.relativeDeltaX || 0) >= 0.5) {
        return true;
      }
    }
    if (groupKey) {
      const sceneGrp = sceneGraph.value?.groups.find(g => g.groupKey === groupKey);
      const headKey = sceneGrp?.dockClusterKey || groupKey;
      const g = doc.groupRules[headKey];
      if (g && (Math.abs(g.layoutOverride?.offsetX ?? g.relativeDeltaX ?? 0) >= 0.5 || Math.abs(g.layoutOverride?.offsetY || 0) >= 0.5)) {
        return true;
      }
    }
    return false;
  }

  function resetManualOffset(personId?: string | null, groupKey?: string | null) {
    const doc = activeDocument.value;
    if (!doc) return;
    if (!hasManualOffset(personId, groupKey)) return;
    pushUndoSnapshot();
    if (personId) {
      const pDoc = resolveOwnerDocForPerson(personId) || doc;
      const pr = pDoc.personRules[personId];
      if (pr) {
        pr.layoutOverride = createDefaultLayoutOverride();
      }
      const c = pDoc.groupRules[`__card_offset__::${personId}`];
      if (c) {
        c.relativeDeltaX = 0;
        c.layoutOverride.offsetX = 0;
        c.levelOverride = null;
      }
    }
    if (groupKey) {
      const sceneGrp = sceneGraph.value?.groups.find(g => g.groupKey === groupKey);
      const headKey = sceneGrp?.dockClusterKey || groupKey;
      const g = doc.groupRules[headKey];
      if (g) {
        g.relativeDeltaX = 0;
        g.layoutOverride = createDefaultLayoutOverride();
      }
    }
    saveDraftToLocal();
  }

  function togglePersonHidden(personId: string) {
    const doc = activeDocument.value;
    if (!doc || personId === doc.rootPersonId) return;
    pushUndoSnapshot();
    const pr = ensurePersonRule(doc, personId);
    pr.isHidden = !pr.isHidden;
    saveDraftToLocal();
  }

  function unhideAllPersons() {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    for (const pr of Object.values(doc.personRules)) {
      pr.isHidden = false;
    }
    saveDraftToLocal();
  }

  function toggleSplitChildrenByMarriage(personId: string) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    const pr = ensurePersonRule(doc, personId);
    pr.splitChildrenByMarriage = !pr.splitChildrenByMarriage;
    saveDraftToLocal();
  }

  function switchImplexBranchParent(affectedChildIds: string[], chosenParentId: string) {
    const doc = activeDocument.value;
    if (!doc || affectedChildIds.length === 0) return;
    pushUndoSnapshot();
    for (const d of Object.values(documentsById.value)) {
      for (const cid of affectedChildIds) {
        const pr = ensurePersonRule(d, cid);
        pr.implexActiveParentId = chosenParentId;
      }
    }
    saveDraftToLocal();
    showStatus('Implex-Kinderzweig zum gewählten Elternteil umgehängt.');
  }

  function resolveOwnerDocForEdge(edgeKey: string): DesignDocumentModel | null {
    const doc = activeDocument.value;
    if (!doc || !edgeKey) return null;
    const edge = sceneGraph.value?.edges.find(e => e.edgeKey === edgeKey);
    if (edge?.ownerDocumentId && documentsById.value[edge.ownerDocumentId]) {
      return documentsById.value[edge.ownerDocumentId];
    }
    return doc;
  }

  function ensureEdgeWaypointRule(
    doc: DesignDocumentModel,
    edgeKey: string,
    parentPersonId: string
  ): EdgeWaypointRule {
    if (!doc.edgeWaypoints[edgeKey]) {
      doc.edgeWaypoints[edgeKey] = {
        edgeKey,
        parentPersonId,
        laneOffsetDelta: 0,
        verticalChannelDeltaX: 0,
        busOffsetDelta: 0,
        customWaypoints: [],
        isPinned: false,
      };
    } else if (!Array.isArray(doc.edgeWaypoints[edgeKey].customWaypoints)) {
      doc.edgeWaypoints[edgeKey].customWaypoints = [];
    }
    return doc.edgeWaypoints[edgeKey];
  }

  async function persistEdgeWaypointToDb(doc: DesignDocumentModel, wp: EdgeWaypointRule) {
    if (!doc.id || doc.id.startsWith('draft_')) return;
    try {
      await withLocalDbWrite([doc.id], () =>
        invoke('upsert_edge_waypoint', {
          documentId: doc.id,
          waypoint: {
            edge_key: wp.edgeKey,
            parent_person_id: wp.parentPersonId,
            lane_offset_delta: wp.laneOffsetDelta || 0,
            vertical_channel_delta_x: wp.verticalChannelDeltaX || 0,
            bus_offset_delta: wp.busOffsetDelta || 0,
            custom_waypoints: wp.customWaypoints || [],
            is_pinned: Boolean(wp.isPinned),
          },
        })
      );
    } catch {}
  }

  function updateEdgeWaypoint(
    edgeKey: string,
    parentPersonId: string,
    deltaLaneY: number,
    deltaChannelX: number = 0
  ) {
    const doc = resolveOwnerDocForEdge(edgeKey) || activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    const wp = ensureEdgeWaypointRule(doc, edgeKey, parentPersonId);
    wp.laneOffsetDelta = Math.round((wp.laneOffsetDelta + deltaLaneY) * 10) / 10;
    wp.verticalChannelDeltaX = Math.round((wp.verticalChannelDeltaX + deltaChannelX) * 10) / 10;
    wp.isPinned = true;
    saveDraftToLocal();
    void persistEdgeWaypointToDb(doc, wp);
    scheduleGlobalRoutingRefresh(true);
  }

  function updateEdgeBusOffset(
    edgeKey: string,
    parentPersonId: string,
    deltaBusY: number
  ) {
    const doc = resolveOwnerDocForEdge(edgeKey) || activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    const wp = ensureEdgeWaypointRule(doc, edgeKey, parentPersonId);
    wp.busOffsetDelta = Math.round(((wp.busOffsetDelta || 0) + deltaBusY) * 10) / 10;
    wp.isPinned = true;
    saveDraftToLocal();
    void persistEdgeWaypointToDb(doc, wp);
    scheduleGlobalRoutingRefresh(true);
  }

  function applyEdgeSegmentShift(
    edgeKey: string,
    parentPersonId: string,
    nextCustomWaypoints: [number, number][],
    nextLaneOffsetDelta?: number
  ) {
    const doc = resolveOwnerDocForEdge(edgeKey) || activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    const wp = ensureEdgeWaypointRule(doc, edgeKey, parentPersonId);
    wp.customWaypoints = nextCustomWaypoints.map(([x, y]) => [
      Math.round(x * 10) / 10,
      Math.round(y * 10) / 10,
    ]);
    if (nextLaneOffsetDelta !== undefined) {
      wp.laneOffsetDelta = Math.round(nextLaneOffsetDelta * 10) / 10;
    }
    wp.isPinned = true;
    saveDraftToLocal();
    void persistEdgeWaypointToDb(doc, wp);
    scheduleGlobalRoutingRefresh(true);
  }

  function setEdgeCustomWaypointsLive(
    edgeKey: string,
    parentPersonId: string,
    waypoints: [number, number][]
  ) {
    const doc = resolveOwnerDocForEdge(edgeKey) || activeDocument.value;
    if (!doc) return;
    const wp = ensureEdgeWaypointRule(doc, edgeKey, parentPersonId);
    wp.customWaypoints = waypoints.map(([x, y]) => [
      Math.round(x * 10) / 10,
      Math.round(y * 10) / 10,
    ]);
    wp.isPinned = true;
    isDirty.value = true;
    layoutRevision.value++;
  }

  async function commitEdgeWaypoint(edgeKey: string) {
    const doc = resolveOwnerDocForEdge(edgeKey) || activeDocument.value;
    const wp = doc?.edgeWaypoints[edgeKey];
    if (!doc || !wp) return;
    saveDraftToLocal();
    await persistEdgeWaypointToDb(doc, wp);
    scheduleGlobalRoutingRefresh(true);
  }

  async function removeEdgeCustomWaypoint(edgeKey: string, index: number) {
    const doc = resolveOwnerDocForEdge(edgeKey) || activeDocument.value;
    const wp = doc?.edgeWaypoints[edgeKey];
    if (!doc || !wp || index < 0 || index >= wp.customWaypoints.length) return;
    pushUndoSnapshot();
    wp.customWaypoints.splice(index, 1);
    saveDraftToLocal();
    await persistEdgeWaypointToDb(doc, wp);
    scheduleGlobalRoutingRefresh(true);
  }

  async function toggleEdgePinned(edgeKey: string, parentPersonId: string) {
    const doc = resolveOwnerDocForEdge(edgeKey) || activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    const wp = ensureEdgeWaypointRule(doc, edgeKey, parentPersonId);
    wp.isPinned = !wp.isPinned;
    saveDraftToLocal();
    await persistEdgeWaypointToDb(doc, wp);
  }

  async function resetEdgeWaypoint(edgeKey: string) {
    const doc = resolveOwnerDocForEdge(edgeKey) || activeDocument.value;
    if (!doc || !doc.edgeWaypoints[edgeKey]) return;
    pushUndoSnapshot();
    delete doc.edgeWaypoints[edgeKey];
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([doc.id], () =>
          invoke('delete_edge_waypoint', {
            documentId: doc.id,
            edgeKey,
          })
        );
      } catch {}
    }
    scheduleGlobalRoutingRefresh(true);
  }

  // ============================================================================
  // Sub-Bäume (Beliebig schachtelbar, Dual-Modus Inline vs. Verweis-Kapsel)
  // ============================================================================

  async function saveSubtreeAnchorAsCentralBranch(
    anchorPersonId: string,
    subtreeName?: string
  ): Promise<boolean> {
    const rootId = effectiveRootId.value || activeDocument.value?.rootPersonId;
    if (!rootId || !anchorPersonId || anchorPersonId === rootId) return false;
    if (resolvedBranchIndex.value?.branchByAnchorId.has(anchorPersonId)) {
      return false;
    }
    const existingCount = allLineageBranches.value.filter(b => b.root_person_id === rootId).length;
    const rawName = (subtreeName || '').trim();
    const isAutoSubtreeName = /^\[[^\]]+\]\s*Zweig\s+/i.test(rawName) || /^Zweig\s+/i.test(rawName);
    const branchName = rawName && !isAutoSubtreeName ? rawName : '';
    const paletteColor = LINEAGE_BRANCH_COLOR_PALETTE[existingCount % LINEAGE_BRANCH_COLOR_PALETTE.length];

    try {
      await upsertLineageBranch({
        root_person_id: rootId,
        anchor_person_id: anchorPersonId,
        name: branchName,
        color: paletteColor,
      });
      showStatus(
        branchName
          ? `Zentraler Stamm "${branchName}" gespeichert.`
          : `Zentraler Stamm für ${anchorPersonId} gespeichert.`
      );
      return true;
    } catch (err) {
      showError(`Zentraler Stamm konnte nicht gespeichert werden: ${String(err)}`);
      return false;
    }
  }

  async function createAndMountSubtree(
    anchorPersonId: string,
    customName?: string,
    opts?: { saveAsCentralBranch?: boolean }
  ) {
    const doc = activeDocument.value;
    if (!doc || !anchorPersonId || anchorPersonId === doc.rootPersonId) return;

    if (!activeStammahnMemberIds.value.has(anchorPersonId)) {
      showError('Sub-Bäume können nur für Nachkommen des aktiven Stammahns angelegt werden.');
      return;
    }

    const p = persons.value.find(x => x.id === anchorPersonId);
    const pName = p ? `${p.given_name || ''} ${p.surname || ''}`.trim() : anchorPersonId;
    const henry = getPersonHenryCode(anchorPersonId);
    const defaultSubName = henry ? `[${henry}] Zweig ${pName}` : `Zweig ${pName}`;
    const knownBranchName = (resolvedBranchIndex.value?.branchByAnchorId.get(anchorPersonId)?.name || '').trim();
    const resolvedCustomName = (customName ?? knownBranchName).trim();
    const subName = (resolvedCustomName || defaultSubName).trim();

    try {
      // Sofort ein echtes Sub-Dokument in SQLite anlegen, damit IDs & Foreign Keys konsistent sind
      const freshSub = createFreshDocument(anchorPersonId, subName, 'subtree', doc.cardConfig);
      freshSub.growthDirection = doc.growthDirection;
      freshSub.lineagePolicy = doc.lineagePolicy;
      freshSub.routingStyle = doc.routingStyle;
      freshSub.cardDensityProfile = doc.cardDensityProfile;

      // Bestehende Implex- & Level-Regeln von Personen unterhalb von anchorPersonId in den Sub-Baum mitnehmen
      const descLineage = resolveGenealogyTree(
        freshSub,
        persons.value,
        resolveLocale(locale.value) ?? FALLBACK_LOCALE,
        effectiveRootId.value,
        doc
      );
      syncLineageRulesToDocs(doc, [freshSub]);
      for (const pid of descLineage.resolvedMeta.keys()) {
        if (doc.personRules[pid]) {
          freshSub.personRules[pid] = {
            ...doc.personRules[pid],
            customGroupKey: null,
          };
        }
      }

      const summary = await invoke<DesignDocumentSummaryDto>('save_design_document_v2', {
        document: modelToDto(freshSub),
        overwriteSameName: false,
        expectedUpdatedAt: null,
        forceOverwrite: false,
      });
      freshSub.id = summary.id;
      freshSub.updatedAt = summary.updated_at;
      baseUpdatedAtById.value[freshSub.id] = summary.updated_at;
      lastSeenDbDesignTimestamps[freshSub.id] = summary.updated_at;

      pushUndoSnapshot();
      documentsById.value[freshSub.id] = freshSub;
      doc.subtreeMounts[anchorPersonId] = {
        anchorPersonId,
        subDocumentId: freshSub.id,
        displayMode: 'inline',
        relativeDeltaX: 0,
        targetZoneId: null,
        detachFromLevelBands: false,
        autoTransform: createDefaultTransform2D(),
        layoutOverride: createDefaultLayoutOverride(),
      };
      // Übergeordnetes Design mitspeichern oder zumindest Draft sichern
      saveDraftToLocal();
      await refreshDocumentCatalogs();
      showStatus(`Sub-Baum "${subName}" erstellt und an ${pName} eingebunden.`);
      if (opts?.saveAsCentralBranch) {
        await saveSubtreeAnchorAsCentralBranch(anchorPersonId, resolvedCustomName || subName);
      }
    } catch (err) {
      showError(`Sub-Baum konnte nicht erstellt werden: ${String(err)}`);
    }
  }

  async function mountExistingSubtree(anchorPersonId: string, subDocumentId: string) {
    const doc = activeDocument.value;
    if (!doc || !anchorPersonId) return;
    try {
      const bundle = await invoke<DesignTreeBundleDto>('load_design_tree_bundle', {
        documentId: subDocumentId,
      });
      const subRoot = dtoToModel(bundle.root_document);
      if (subRoot.id === doc.id) {
        showError('Selbstreferenz nicht möglich.');
        return;
      }
      if (!activeStammahnMemberIds.value.has(subRoot.rootPersonId || anchorPersonId)) {
        showError('Dieser Sub-Baum gehört nicht zum aktuell gewählten Stammahn.');
        return;
      }
      pushUndoSnapshot();
      const loadedSubs: DesignDocumentModel[] = [subRoot];
      documentsById.value[subRoot.id] = subRoot;
      if (subRoot.updatedAt) {
        baseUpdatedAtById.value[subRoot.id] = subRoot.updatedAt;
      }
      for (const [sid, sdto] of Object.entries(bundle.sub_documents || {})) {
        const subModel = dtoToModel(sdto);
        documentsById.value[sid] = subModel;
        if (subModel.updatedAt) {
          baseUpdatedAtById.value[sid] = subModel.updatedAt;
        }
        loadedSubs.push(subModel);
      }
      syncLineageRulesToDocs(doc, loadedSubs);
      for (const [aid, dataUrl] of Object.entries(bundle.media_assets || {})) {
        mediaAssets.value[aid] = dataUrl;
      }
      for (const [aid, m] of Object.entries(bundle.media_metas || {})) {
        mediaMetas.value[aid] = {
          id: m.id,
          fileName: m.file_name,
          mimeType: m.mime_type,
          width: m.width,
          height: m.height,
          byteSize: m.byte_size,
          createdAt: m.created_at,
        };
      }
      const targetAnchorId = subRoot.rootPersonId || anchorPersonId;
      doc.subtreeMounts[targetAnchorId] = {
        anchorPersonId: targetAnchorId,
        subDocumentId: subRoot.id,
        displayMode: 'inline',
        relativeDeltaX: 0,
        targetZoneId: null,
        detachFromLevelBands: false,
        autoTransform: createDefaultTransform2D(),
        layoutOverride: createDefaultLayoutOverride(),
      };
      saveDraftToLocal();
      showStatus(`Sub-Baum "${subRoot.name}" eingebunden.`);
    } catch (err) {
      showError(`Einbindung fehlgeschlagen: ${String(err)}`);
    }
  }

  async function openSubtreeFromCatalog(subDocumentId: string) {
    isLoading.value = true;
    try {
      const bundle = await invoke<DesignTreeBundleDto>('load_design_tree_bundle', {
        documentId: subDocumentId,
      });
      const subRoot = dtoToModel(bundle.root_document);
      if (!activeStammahnMemberIds.value.has(subRoot.rootPersonId)) {
        showError('Dieser Sub-Baum gehört nicht zum aktuell gewählten Stammahn.');
        return;
      }
      const henry = getPersonHenryCode(subRoot.rootPersonId);
      const currentMaster =
        (breadcrumbStack.value[0]?.documentId && documentsById.value[breadcrumbStack.value[0].documentId]) ||
        null;

      const loadedSubs: DesignDocumentModel[] = [subRoot];
      documentsById.value[subRoot.id] = subRoot;
      if (subRoot.updatedAt) {
        baseUpdatedAtById.value[subRoot.id] = subRoot.updatedAt;
      }
      for (const [sid, sdto] of Object.entries(bundle.sub_documents || {})) {
        const subModel = dtoToModel(sdto);
        documentsById.value[sid] = subModel;
        if (subModel.updatedAt) {
          baseUpdatedAtById.value[sid] = subModel.updatedAt;
        }
        loadedSubs.push(subModel);
      }
      const syncSource = currentMaster || activeDocument.value;
      if (syncSource) {
        syncLineageRulesToDocs(syncSource, loadedSubs);
      }
      for (const [aid, dataUrl] of Object.entries(bundle.media_assets || {})) {
        mediaAssets.value[aid] = dataUrl;
      }
      for (const [aid, m] of Object.entries(bundle.media_metas || {})) {
        mediaMetas.value[aid] = {
          id: m.id,
          fileName: m.file_name,
          mimeType: m.mime_type,
          width: m.width,
          height: m.height,
          byteSize: m.byte_size,
          createdAt: m.created_at,
        };
      }

      if (currentMaster && currentMaster.documentKind === 'master') {
        breadcrumbStack.value = [
          {
            documentId: currentMaster.id,
            name: currentMaster.name,
            rootPersonId: currentMaster.rootPersonId,
            documentKind: 'master',
          },
          {
            documentId: subRoot.id,
            name: subRoot.name,
            rootPersonId: subRoot.rootPersonId,
            documentKind: 'subtree',
          },
        ];
      } else {
        breadcrumbStack.value = [
          {
            documentId: subRoot.id,
            name: subRoot.name,
            rootPersonId: subRoot.rootPersonId,
            documentKind: 'subtree',
          },
        ];
      }

      activeDocumentId.value = subRoot.id;
      isSplitToolActive.value = false;
      undoStack.value = [];
      redoStack.value = [];
      isDirty.value = false;
      hasExternalDesignConflict.value = false;
      selectedPersonId.value = '';
      selectedGroupKey.value = '';
      selectedEdgeKey.value = '';
      saveDraftToLocal();
      showStatus(
        henry
          ? `Sub-Baum "${subRoot.name}" ([${henry}]) geöffnet.`
          : `Sub-Baum "${subRoot.name}" geöffnet.`
      );
    } catch (err) {
      showError(`Sub-Baum konnte nicht geladen werden: ${String(err)}`);
    } finally {
      isLoading.value = false;
    }
  }

  function unmountSubtree(anchorPersonId: string) {
    // Design-Layout != genealogische Stammdaten: zentrale lineage_branches bleiben unberührt.
    const doc = activeDocument.value;
    if (!doc || !doc.subtreeMounts[anchorPersonId]) return;
    pushUndoSnapshot();
    delete doc.subtreeMounts[anchorPersonId];
    saveDraftToLocal();
  }

  function setSubtreeDisplayMode(anchorPersonId: string, mode: SubtreeDisplayMode) {
    const doc = activeDocument.value;
    const mount = doc?.subtreeMounts[anchorPersonId];
    if (!doc || !mount || mount.displayMode === mode) return;
    pushUndoSnapshot();
    mount.displayMode = mode;
    if (mode === 'detached_panel') {
      mount.detachFromLevelBands = true;
    }
    saveDraftToLocal();
  }

  function setShowMasterRootTree(show: boolean) {
    const doc = activeDocument.value;
    if (!doc || (doc.showMasterRootTree !== false) === show) return;
    pushUndoSnapshot();
    doc.showMasterRootTree = show;
    saveDraftToLocal();
  }

  function setShowPanelQrCodes(enabled: boolean, baseUrl?: string) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    if (!doc.placementSettings) {
      doc.placementSettings = createDefaultPlacementSettings();
    }
    doc.placementSettings.showPanelQrCodes = enabled;
    if (baseUrl !== undefined) {
      doc.placementSettings.panelQrBaseUrl = baseUrl.trim() || undefined;
    } else if (enabled && !doc.placementSettings.panelQrBaseUrl) {
      try {
        const synced = localStorage.getItem('lineagegraph_share_viewer_url');
        if (synced) doc.placementSettings.panelQrBaseUrl = synced;
      } catch {}
    }
    saveDraftToLocal();
  }

  function setAllSubtreesDisplayMode(mode: SubtreeDisplayMode) {
    const doc = activeDocument.value;
    if (!doc) return;
    const mounts = Object.values(doc.subtreeMounts || {});
    if (mounts.length === 0) return;
    pushUndoSnapshot();
    for (const m of mounts) {
      m.displayMode = mode;
      if (mode === 'detached_panel') {
        m.detachFromLevelBands = true;
      }
    }
    saveDraftToLocal();
  }

  function autoArrangeDetachedPanelsGrid(columns?: number) {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    if (!doc || !sg) return;
    const detachedFrames = sg.subtreeFrames.filter(
      f => f.parentDocumentId === doc.id && f.displayMode === 'detached_panel'
    );
    if (detachedFrames.length === 0) return;

    let masterBounds: { minX: number; minY: number; maxX: number; maxY: number } | null = null;
    if (doc.showMasterRootTree !== false) {
      let minX = Infinity;
      let minY = Infinity;
      let maxX = -Infinity;
      let maxY = -Infinity;
      for (const c of sg.cards) {
        if (c.ownerDocumentId !== doc.id) continue;
        if (c.worldAabb.minX < minX) minX = c.worldAabb.minX;
        if (c.worldAabb.minY < minY) minY = c.worldAabb.minY;
        if (c.worldAabb.maxX > maxX) maxX = c.worldAabb.maxX;
        if (c.worldAabb.maxY > maxY) maxY = c.worldAabb.maxY;
      }
      if (Number.isFinite(minX)) {
        masterBounds = { minX, minY, maxX, maxY };
      }
    }

    const placements = computeAutoGridPlacements(
      detachedFrames.map(f => ({
        anchorPersonId: f.anchorPersonId,
        subDocumentId: f.subDocumentId,
        name: f.subDocumentName,
        baseX: f.x,
        baseY: f.y,
        width: f.width,
        height: f.height,
        isPinned: f.isPinned,
      })),
      masterBounds,
      { columns, gapX: 80, gapY: 90, masterGapY: 110, originX: 100, originY: 100 }
    );
    if (placements.length === 0) return;

    pushUndoSnapshot();
    for (const pl of placements) {
      const mount = doc.subtreeMounts[pl.anchorPersonId];
      if (!mount) continue;
      mount.detachFromLevelBands = true;
      mount.autoTransform = {
        x: pl.autoTransformX,
        y: pl.autoTransformY,
        rotationDeg: 0,
        scale: 1,
      };
      mount.layoutOverride = {
        ...mount.layoutOverride,
        offsetX: 0,
        offsetY: 0,
        rotationDeg: 0,
        scale: 1,
      };
    }
    saveDraftToLocal();
  }

  async function enterSubtree(subDocumentId: string) {
    if (!documentsById.value[subDocumentId]) {
      try {
        const bundle = await invoke<DesignTreeBundleDto>('load_design_tree_bundle', {
          documentId: subDocumentId,
        });
        const loadedRoot = dtoToModel(bundle.root_document);
        const loadedSubs: DesignDocumentModel[] = [loadedRoot];
        documentsById.value[subDocumentId] = loadedRoot;
        if (loadedRoot.updatedAt) {
          baseUpdatedAtById.value[subDocumentId] = loadedRoot.updatedAt;
        }
        for (const [sid, sdto] of Object.entries(bundle.sub_documents || {})) {
          const subModel = dtoToModel(sdto);
          documentsById.value[sid] = subModel;
          if (subModel.updatedAt) {
            baseUpdatedAtById.value[sid] = subModel.updatedAt;
          }
          loadedSubs.push(subModel);
        }
        if (activeDocument.value) {
          syncLineageRulesToDocs(activeDocument.value, loadedSubs);
        }
        for (const [aid, dataUrl] of Object.entries(bundle.media_assets || {})) {
          mediaAssets.value[aid] = dataUrl;
        }
      } catch (err) {
        showError(`Sub-Baum konnte nicht geöffnet werden: ${String(err)}`);
        return;
      }
    }

    const target = documentsById.value[subDocumentId];
    if (!target) return;

    // Verhindern, dass Breadcrumb denselben Eintrag doppelt pusht
    const existingIdx = breadcrumbStack.value.findIndex(b => b.documentId === subDocumentId);
    if (existingIdx !== -1) {
      breadcrumbStack.value = breadcrumbStack.value.slice(0, existingIdx + 1);
    } else {
      breadcrumbStack.value.push({
        documentId: target.id,
        name: target.name,
        rootPersonId: target.rootPersonId,
        documentKind: target.documentKind,
      });
    }
    activeDocumentId.value = target.id;
    isSplitToolActive.value = false;
    undoStack.value = [];
    redoStack.value = [];
    selectedPersonId.value = '';
    selectedGroupKey.value = '';
    saveDraftToLocal();
  }

  function navigateBreadcrumb(index: number) {
    if (index < 0 || index >= breadcrumbStack.value.length) return;
    const target = breadcrumbStack.value[index];
    breadcrumbStack.value = breadcrumbStack.value.slice(0, index + 1);
    activeDocumentId.value = target.documentId;
    isSplitToolActive.value = false;
    undoStack.value = [];
    redoStack.value = [];
    selectedPersonId.value = '';
    selectedGroupKey.value = '';
    saveDraftToLocal();
  }

  // ============================================================================
  // Hintergrundbild / Wappen (Direkt in SQLite media_assets mit SHA-256!)
  // ============================================================================

  async function uploadBackgroundAsset(file: File) {
    const doc = activeDocument.value;
    if (!doc) return;
    try {
      const dataUrl = await new Promise<string>((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(String(reader.result));
        reader.onerror = () => reject(new Error('Datei konnte nicht gelesen werden.'));
        reader.readAsDataURL(file);
      });

      const dims = await new Promise<{ w: number; h: number }>(resolve => {
        const img = new Image();
        img.onload = () => resolve({ w: img.naturalWidth || 600, h: img.naturalHeight || 600 });
        img.onerror = () => resolve({ w: 600, h: 600 });
        img.src = dataUrl;
      });

      const meta = await invoke<MediaAssetMetaDto>('upload_design_media_asset', {
        fileName: file.name,
        dataUrl,
        width: dims.w,
        height: dims.h,
      });

      mediaAssets.value[meta.id] = dataUrl;
      mediaMetas.value[meta.id] = {
        id: meta.id,
        fileName: meta.file_name,
        mimeType: meta.mime_type,
        width: meta.width,
        height: meta.height,
        byteSize: meta.byte_size,
        createdAt: meta.created_at,
      };

      pushUndoSnapshot();
      doc.bgAssetId = meta.id;
      doc.bgConfig = {
        ...doc.bgConfig,
        visible: true,
        fileName: file.name,
        naturalWidth: dims.w,
        naturalHeight: dims.h,
        lockAspectRatio: true,
      };
      saveDraftToLocal();
      showStatus(`Bild "${file.name}" direkt in Projekt-Datenbank gespeichert.`);
    } catch (err) {
      showError(`Bild-Upload fehlgeschlagen: ${String(err)}`);
    }
  }

  function updateBackgroundConfig(partial: Partial<DesignBackgroundConfig>, recordUndo = false) {
    const doc = activeDocument.value;
    if (!doc) return;
    if (recordUndo) pushUndoSnapshot();
    doc.bgConfig = { ...doc.bgConfig, ...partial, lockAspectRatio: true };
    saveDraftToLocal();
  }

  function removeBackgroundAsset() {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    doc.bgAssetId = null;
    doc.bgConfig = { ...DEFAULT_BACKGROUND_CONFIG };
    saveDraftToLocal();
  }

  // ============================================================================
  // Datei-Export/-Import (JSON Design & AES-256 Verschlüsseltes Projekt .lgproj)
  // ============================================================================

  async function exportDesignToJsonFile() {
    const b = currentBundle.value;
    if (!b) return;
    try {
      const cleanName = b.rootDocument.name.replace(/[^a-zA-Z0-9äöüÄÖÜß_-]+/g, '_');
      const filePath = await save({
        title: 'Design-Vorlage als JSON speichern',
        defaultPath: `${cleanName || 'stammbaum_design'}.json`,
        filters: [{ name: 'Design-Dokument (*.json)', extensions: ['json'] }],
      });
      if (!filePath || typeof filePath !== 'string') return;
      const payload = {
        format: 'lineagegraph-design-v2',
        rootDocument: modelToDto(b.rootDocument),
        subDocuments: Object.fromEntries(
          Object.entries(b.subDocuments).map(([k, v]) => [k, modelToDto(v)])
        ),
        mediaAssets: b.mediaAssets,
        mediaMetas: b.mediaMetas,
      };
      await invoke('save_design_file', {
        filePath,
        content: JSON.stringify(payload, null, 2),
      });
      showStatus(`Design nach ${filePath} exportiert.`);
    } catch (err) {
      showError(`JSON-Export fehlgeschlagen: ${String(err)}`);
    }
  }

  async function importDesignFromJsonFile() {
    try {
      const selected = await open({
        title: 'Design-JSON laden',
        multiple: false,
        filters: [{ name: 'Design-Dokument (*.json)', extensions: ['json'] }],
      });
      if (!selected || typeof selected !== 'string') return;
      const content = await invoke<string>('read_design_file', { filePath: selected });
      const parsed = JSON.parse(content);
      if (parsed?.format !== 'lineagegraph-design-v2' || !parsed?.rootDocument) {
        showError('Unbekanntes oder altes Design-JSON-Format.');
        return;
      }
      const rootModel = dtoToModel(parsed.rootDocument);
      const docs: Record<string, DesignDocumentModel> = { [rootModel.id]: rootModel };
      for (const [k, v] of Object.entries(parsed.subDocuments || {})) {
        docs[k] = dtoToModel(v as DesignDocumentDto);
      }
      documentsById.value = docs;
      mediaAssets.value = { ...mediaAssets.value, ...(parsed.mediaAssets || {}) };
      activeDocumentId.value = rootModel.id;
      breadcrumbStack.value = [
        {
          documentId: rootModel.id,
          name: rootModel.name,
          rootPersonId: rootModel.rootPersonId,
          documentKind: rootModel.documentKind,
        },
      ];
      isDirty.value = true;
      saveDraftToLocal();
      showStatus(`Design "${rootModel.name}" aus Datei geladen.`);
    } catch (err) {
      showError(`Import fehlgeschlagen: ${String(err)}`);
    }
  }

  async function exportEncryptedProjectPackage(password: string): Promise<boolean> {
    if (!password || password.length < 4) {
      showError('Bitte ein Passwort mit mindestens 4 Zeichen eingeben.');
      return false;
    }
    try {
      const baseName = (activeDocument.value?.name || 'lineagegraph_projekt').replace(
        /[^a-zA-Z0-9äöüÄÖÜß_-]+/g,
        '_'
      );
      const filePath = await save({
        title: 'Verschlüsseltes Projektpaket exportieren (.lgproj)',
        defaultPath: `${baseName}.lgproj`,
        filters: [{ name: 'Verschlüsseltes LineageGraph-Projekt (*.lgproj)', extensions: ['lgproj'] }],
      });
      if (!filePath || typeof filePath !== 'string') return false;
      const savedPath = await invoke<string>('export_encrypted_project', {
        filePath,
        password,
      });
      showStatus(`Verschlüsseltes Projekt exportiert: ${savedPath}`);
      return true;
    } catch (err) {
      showError(`Verschlüsselter Export fehlgeschlagen: ${String(err)}`);
      return false;
    }
  }

  async function importEncryptedProjectPackage(
    filePath: string,
    targetTreeName: string,
    password: string
  ): Promise<string | null> {
    try {
      const importedTreeName = await invoke<string>('import_encrypted_project', {
        filePath,
        targetTreeName,
        password,
      });
      showStatus(`Projekt "${importedTreeName}" entschlüsselt und geladen!`);
      return importedTreeName;
    } catch (err) {
      showError(String(err));
      return null;
    } finally {
      localDbWriteInFlight = Math.max(0, localDbWriteInFlight - 1);
    }
  }

  const filterNeedsReviewOnly = ref<boolean>(false);

  const openReviewCards = computed<ScenePersonCard[]>(() => {
    const sg = sceneGraph.value;
    if (!sg) return [];
    return sg.cards
      .filter(c => c.needsReview && !c.isCapsule)
      .slice()
      .sort((a, b) => compareHenryCodes(a.henryCode, b.henryCode));
  });

  const openReviewCount = computed<number>(() => openReviewCards.value.length);

  function syncKnownPersonsAndFlagNew() {
    if (persons.value.length === 0) return;
    const allDocs = Object.values(documentsById.value);
    if (allDocs.length === 0) return;
    const loc = resolveLocale(locale.value) ?? FALLBACK_LOCALE;
    const masterRootId = effectiveRootId.value;
    let changedAny = false;

    for (const doc of allDocs) {
      if (!doc || !doc.rootPersonId) continue;
      const resolved = resolveGenealogyTree(
        doc,
        persons.value,
        loc,
        masterRootId || doc.rootPersonId,
        activeDocument.value || doc
      );
      const visibleIds = Array.from(resolved.visiblePersonIds);
      if (visibleIds.length === 0) continue;

      if (!Array.isArray(doc.knownPersonIds)) {
        doc.knownPersonIds = [];
      }
      const hasExistingReviewFlags = Object.values(doc.personRules).some(r => r.needsReview);
      if (doc.knownPersonIds.length === 0 && !hasExistingReviewFlags) {
        // Erste Baseline dieses Dokuments festhalten, ohne Bestandspersonen zu markieren
        doc.knownPersonIds = visibleIds;
        continue;
      }

      const knownSet = new Set(doc.knownPersonIds);
      const nowIso = new Date().toISOString();
      let docChanged = false;

      for (const pid of visibleIds) {
        if (knownSet.has(pid)) continue;
        knownSet.add(pid);
        doc.knownPersonIds.push(pid);
        if (pid !== doc.rootPersonId) {
          const pr = ensurePersonRule(doc, pid);
          if (!pr.needsReview) {
            pr.needsReview = true;
            pr.reviewReason = 'incremental_insert';
            pr.autoPlacedAt = nowIso;
            docChanged = true;
          }
        }
      }

      if (docChanged) {
        changedAny = true;
      }
    }

    if (changedAny) {
      isDirty.value = true;
      layoutRevision.value++;
      saveDraftToLocal();
    }
  }

  async function resolvePersonReview(personId: string) {
    const doc = activeDocument.value;
    if (!doc || !personId) return;
    const targetDoc =
      Object.values(documentsById.value).find(d => d.personRules[personId]?.needsReview) || doc;
    pushUndoSnapshot();
    const pr = ensurePersonRule(targetDoc, personId);
    pr.needsReview = false;
    pr.reviewReason = null;
    if (!targetDoc.knownPersonIds.includes(personId)) {
      targetDoc.knownPersonIds.push(personId);
    }
    if (filterNeedsReviewOnly.value && openReviewCount.value <= 1) {
      filterNeedsReviewOnly.value = false;
    }
    saveDraftToLocal();

    if (targetDoc.id && !targetDoc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([targetDoc.id], () =>
          invoke('resolve_review_flag', {
            documentId: targetDoc.id,
            personIds: [personId],
            markResolved: true,
            reason: null,
          })
        );
      } catch {}
    }
    showStatus('Eintrag als geprüft bestätigt.');
  }

  async function resolveAllReviews() {
    const cards = openReviewCards.value;
    if (cards.length === 0) return;
    pushUndoSnapshot();
    const byDocId = new Map<string, string[]>();
    for (const c of cards) {
      const targetDoc = documentsById.value[c.ownerDocumentId] || activeDocument.value;
      if (!targetDoc) continue;
      const pr = ensurePersonRule(targetDoc, c.personId);
      pr.needsReview = false;
      pr.reviewReason = null;
      if (!targetDoc.knownPersonIds.includes(c.personId)) {
        targetDoc.knownPersonIds.push(c.personId);
      }
      if (!byDocId.has(targetDoc.id)) byDocId.set(targetDoc.id, []);
      byDocId.get(targetDoc.id)!.push(c.personId);
    }
    filterNeedsReviewOnly.value = false;
    saveDraftToLocal();

    const docIds = Array.from(byDocId.keys()).filter(id => id && !id.startsWith('draft_'));
    if (docIds.length > 0) {
      await withLocalDbWrite(docIds, async () => {
        for (const docId of docIds) {
          try {
            await invoke('resolve_review_flag', {
              documentId: docId,
              personIds: byDocId.get(docId)!,
              markResolved: true,
              reason: null,
            });
          } catch {}
        }
      });
    }
    showStatus(`${cards.length} neue(r) Eintrag/Einträge als geprüft bestätigt.`);
  }

  async function flagPersonForReview(personId: string) {
    const doc = activeDocument.value;
    if (!doc || !personId) return;
    pushUndoSnapshot();
    const pr = ensurePersonRule(doc, personId);
    pr.needsReview = true;
    pr.reviewReason = 'manual';
    pr.autoPlacedAt = pr.autoPlacedAt || new Date().toISOString();
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([doc.id], () =>
          invoke('resolve_review_flag', {
            documentId: doc.id,
            personIds: [personId],
            markResolved: false,
            reason: 'manual',
          })
        );
      } catch {}
    }
  }

  function ensureVirtualZoneRefAnchored(doc: DesignDocumentModel) {
    if (doc.bgAssetId) return;
    if (doc.bgConfig?.naturalWidth && doc.bgConfig.naturalWidth > 0 && doc.bgConfig?.naturalHeight && doc.bgConfig.naturalHeight > 0) {
      return;
    }
    const ref = sceneGraph.value?.zoneReferenceRect;
    if (!ref) return;
    doc.bgConfig = {
      ...doc.bgConfig,
      x: Math.round(ref.x),
      y: Math.round(ref.y),
      naturalWidth: Math.max(200, Math.round(ref.naturalWidth)),
      naturalHeight: Math.max(200, Math.round(ref.naturalHeight)),
    };
    isDirty.value = true;
  }

  async function upsertTargetZone(zone: DesignTargetZone) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    ensureVirtualZoneRefAnchored(doc);
    const nextZone: DesignTargetZone = {
      ...zone,
      id: zone.id || `zone_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`,
    };
    const idx = doc.targetZones.findIndex(z => z.id === nextZone.id);
    if (idx >= 0) {
      doc.targetZones[idx] = nextZone;
    } else {
      doc.targetZones.push(nextZone);
    }
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([doc.id], () =>
          invoke('upsert_design_target_zone', {
            documentId: doc.id,
            zone: targetZoneToDto(nextZone),
          })
        );
      } catch {}
    }
  }

  async function deleteTargetZone(zoneId: string) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    doc.targetZones = doc.targetZones.filter(z => z.id !== zoneId);
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([doc.id], () =>
          invoke('delete_design_target_zone', {
            documentId: doc.id,
            zoneId,
          })
        );
      } catch {}
    }
  }

  function setSubtreeTransformLive(anchorPersonId: string, partialOvr: Partial<LayoutOverride>) {
    const doc = activeDocument.value;
    const mount = doc?.subtreeMounts[anchorPersonId];
    if (!doc || !mount) return;
    const prev = mount.layoutOverride || createDefaultLayoutOverride();
    const nextScale =
      partialOvr.scale !== undefined
        ? Math.max(0.2, Math.min(4, partialOvr.scale))
        : prev.scale;
    const nextRot =
      partialOvr.rotationDeg !== undefined
        ? normalizeAngleDeg(partialOvr.rotationDeg)
        : prev.rotationDeg;
    const nextX =
      partialOvr.offsetX !== undefined
        ? Math.round(partialOvr.offsetX * 10) / 10
        : prev.offsetX;
    const nextY =
      partialOvr.offsetY !== undefined
        ? Math.round(partialOvr.offsetY * 10) / 10
        : prev.offsetY;

    mount.layoutOverride = {
      offsetX: nextX,
      offsetY: nextY,
      rotationDeg: nextRot,
      scale: Math.round(nextScale * 1000) / 1000,
      isPinned: partialOvr.isPinned !== undefined ? partialOvr.isPinned : true,
    };
    mount.relativeDeltaX = nextX;
    isDirty.value = true;
    layoutRevision.value++;
  }

  async function commitSubtreeTransform(anchorPersonId: string) {
    const doc = activeDocument.value;
    const mount = doc?.subtreeMounts[anchorPersonId];
    if (!doc || !mount) return;
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([doc.id], () =>
          invoke('upsert_subtree_mount_override', {
            parentDocumentId: doc.id,
            anchorPersonId,
            layoutOverride: overrideToDto(mount.layoutOverride),
            targetZoneId: mount.targetZoneId ?? null,
            detachFromLevelBands: mount.detachFromLevelBands,
            autoPinOnChange: Boolean(mount.layoutOverride.isPinned),
          })
        );
      } catch {}
    }
  }

  async function toggleSubtreePinned(anchorPersonId: string) {
    const doc = activeDocument.value;
    const mount = doc?.subtreeMounts[anchorPersonId];
    if (!doc || !mount) return;
    pushUndoSnapshot();
    mount.layoutOverride.isPinned = !mount.layoutOverride.isPinned;
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([doc.id], () =>
          invoke('upsert_subtree_mount_override', {
            parentDocumentId: doc.id,
            anchorPersonId,
            layoutOverride: overrideToDto(mount.layoutOverride),
            targetZoneId: mount.targetZoneId ?? null,
            detachFromLevelBands: mount.detachFromLevelBands,
            autoPinOnChange: false,
          })
        );
      } catch {}
    }
  }

  async function resetSubtreeTransform(anchorPersonId: string) {
    const doc = activeDocument.value;
    const mount = doc?.subtreeMounts[anchorPersonId];
    if (!doc || !mount) return;
    pushUndoSnapshot();
    mount.layoutOverride = createDefaultLayoutOverride();
    mount.relativeDeltaX = 0;
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([doc.id], () =>
          invoke('upsert_subtree_mount_override', {
            parentDocumentId: doc.id,
            anchorPersonId,
            layoutOverride: overrideToDto(mount.layoutOverride),
            targetZoneId: mount.targetZoneId ?? null,
            detachFromLevelBands: mount.detachFromLevelBands,
            autoPinOnChange: false,
          })
        );
      } catch {}
    }
  }

  async function setSubtreeTargetZone(anchorPersonId: string, zoneId: string | null) {
    const doc = activeDocument.value;
    const mount = doc?.subtreeMounts[anchorPersonId];
    if (!doc || !mount) return;
    pushUndoSnapshot();
    mount.targetZoneId = zoneId || null;
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([doc.id], () =>
          invoke('upsert_subtree_mount_override', {
            parentDocumentId: doc.id,
            anchorPersonId,
            layoutOverride: overrideToDto(mount.layoutOverride),
            targetZoneId: mount.targetZoneId ?? null,
            detachFromLevelBands: mount.detachFromLevelBands,
            autoPinOnChange: false,
          })
        );
      } catch {}
    }
  }

  function updateTargetZoneLive(zoneId: string, mutator: (z: DesignTargetZone) => void) {
    const doc = activeDocument.value;
    if (!doc) return;
    const z = doc.targetZones.find(item => item.id === zoneId);
    if (!z) return;
    mutator(z);
    isDirty.value = true;
    layoutRevision.value++;
  }

  async function commitTargetZone(zoneId: string) {
    const doc = activeDocument.value;
    if (!doc) return;
    const z = doc.targetZones.find(item => item.id === zoneId);
    if (!z) return;
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      try {
        await withLocalDbWrite([doc.id], () =>
          invoke('upsert_design_target_zone', {
            documentId: doc.id,
            zone: targetZoneToDto(z),
          })
        );
      } catch {}
    }
  }

  async function moveTargetZoneOrder(zoneId: string, delta: -1 | 1) {
    const doc = activeDocument.value;
    if (!doc) return;
    const sorted = [...doc.targetZones].sort((a, b) => a.sortOrder - b.sortOrder);
    const idx = sorted.findIndex(z => z.id === zoneId);
    const swapIdx = idx + delta;
    if (idx < 0 || swapIdx < 0 || swapIdx >= sorted.length) return;
    pushUndoSnapshot();
    const tmp = sorted[idx];
    sorted[idx] = sorted[swapIdx];
    sorted[swapIdx] = tmp;
    sorted.forEach((z, i) => {
      z.sortOrder = i;
    });
    doc.targetZones = sorted;
    saveDraftToLocal();
    if (doc.id && !doc.id.startsWith('draft_')) {
      await withLocalDbWrite([doc.id], async () => {
        for (const z of [sorted[idx], sorted[swapIdx]]) {
          try {
            await invoke('upsert_design_target_zone', {
              documentId: doc.id,
              zone: targetZoneToDto(z),
            });
          } catch {}
        }
      });
    }
  }

  function exportZonesAsSvgDocument(): {
    svgContent: string;
    zones: { id: string; name: string; d: string; viewBox: [number, number, number, number] }[];
  } {
    const doc = activeDocument.value;
    const sg = sceneGraph.value;
    const natW = sg?.zoneReferenceRect.naturalWidth || doc?.bgConfig?.naturalWidth || 1200;
    const natH = sg?.zoneReferenceRect.naturalHeight || doc?.bgConfig?.naturalHeight || 900;
    const zones = (doc?.targetZones || [])
      .slice()
      .sort((a, b) => a.sortOrder - b.sortOrder)
      .map(z => targetZoneToExportSvgPath(z, natW, natH));
    const paths = zones
      .map(
        z =>
          `  <path id="${z.id}" data-name="${z.name.replace(/"/g, '&quot;')}" d="${z.d}" fill="rgba(59,130,246,0.25)" stroke="#2563eb" stroke-width="2" />`
      )
      .join('\n');
    const svgContent = `<svg xmlns="http://www.w3.org/2000/svg" width="${natW}" height="${natH}" viewBox="0 0 ${natW} ${natH}">\n${paths}\n</svg>`;
    return { svgContent, zones };
  }

  async function saveZonesAsSvgFile() {
    const doc = activeDocument.value;
    if (!doc || doc.targetZones.length === 0) return;
    try {
      const cleanName = (doc.name || 'zielzonen').replace(/[^a-zA-Z0-9äöüÄÖÜß_-]+/g, '_');
      const filePath = await save({
        title: 'Zielzonen als SVG-Maske speichern (ComfyUI)',
        defaultPath: `${cleanName}_zones.svg`,
        filters: [{ name: 'SVG-Masken (*.svg)', extensions: ['svg'] }],
      });
      if (!filePath || typeof filePath !== 'string') return;
      const { svgContent } = exportZonesAsSvgDocument();
      await invoke('save_design_file', { filePath, content: svgContent });
      showStatus(`Zielzonen als SVG nach ${filePath} exportiert.`);
    } catch (err) {
      showError(`SVG-Zonenexport fehlgeschlagen: ${String(err)}`);
    }
  }

  async function importZonesFromSvgInput(rawText: string, fallbackName?: string): Promise<number> {
    const doc = activeDocument.value;
    if (!doc) return 0;
    const sg = sceneGraph.value;
    const natW = sg?.zoneReferenceRect.naturalWidth || doc.bgConfig?.naturalWidth || 1200;
    const natH = sg?.zoneReferenceRect.naturalHeight || doc.bgConfig?.naturalHeight || 900;
    const parsed = parseSvgSnippetForZoneImport(rawText, { width: natW, height: natH });
    if (parsed.length === 0) {
      showError('Kein gültiger SVG-Pfad (`d="..."` oder `<svg>...<path d="..."/>`) gefunden.');
      return 0;
    }
    pushUndoSnapshot();
    ensureVirtualZoneRefAnchored(doc);
    let count = 0;
    for (const item of parsed) {
      const zName =
        item.name ||
        (parsed.length > 1
          ? `${fallbackName || 'SVG-Maske'} ${count + 1}`
          : fallbackName || 'SVG-Maske');
      const nextZone: DesignTargetZone = {
        id: `zone_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`,
        name: zName,
        sortOrder: doc.targetZones.length,
        shape: { kind: 'svg_path', d: item.d, viewBox: item.viewBox },
        guideAxis: null,
        allowAutoRotation: false,
        targetFillRatio: 0.65,
      };
      doc.targetZones.push(nextZone);
      selectedZoneId.value = nextZone.id;
      count++;
      if (doc.id && !doc.id.startsWith('draft_')) {
        try {
          await withLocalDbWrite([doc.id], () =>
            invoke('upsert_design_target_zone', {
              documentId: doc.id,
              zone: targetZoneToDto(nextZone),
            })
          );
        } catch {}
      }
    }
    saveDraftToLocal();
    showStatus(`${count} SVG-Maske(n) als Zielzone importiert.`);
    return count;
  }

  async function importZoneFromPngMaskFile(
    file: File
  ): Promise<{ zoneName: string; pointCount: number } | null> {
    const doc = activeDocument.value;
    if (!doc) return null;
    try {
      const { points } = await extractPolygonFromPngFile(file, 512, {
        minCurvedPoints: 24,
        maxPoints: 120,
      });
      const baseName = file.name.replace(/\.[^.]+$/, '').trim() || 'PNG-Konturmaske';
      pushUndoSnapshot();
      ensureVirtualZoneRefAnchored(doc);
      const nextZone: DesignTargetZone = {
        id: `zone_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`,
        name: baseName,
        sortOrder: doc.targetZones.length,
        shape: { kind: 'polygon', points },
        guideAxis: null,
        allowAutoRotation: false,
        targetFillRatio: 0.65,
      };
      doc.targetZones.push(nextZone);
      selectedZoneId.value = nextZone.id;
      showTargetZones.value = true;
      if (doc.id && !doc.id.startsWith('draft_')) {
        try {
          await withLocalDbWrite([doc.id], () =>
            invoke('upsert_design_target_zone', {
              documentId: doc.id,
              zone: targetZoneToDto(nextZone),
            })
          );
        } catch {}
      }
      isDirty.value = true;
      layoutRevision.value++;
      saveDraftToLocal();
      showStatus(`PNG-Konturmaske „${baseName}“ als Vektor-Zielzone (${points.length} Punkte) importiert.`);
      return { zoneName: baseName, pointCount: points.length };
    } catch (err) {
      showError(
        `PNG-Konturmaske konnte nicht importiert werden: ${
          err instanceof Error ? err.message : String(err)
        }`
      );
      return null;
    }
  }

  interface PinnedItemEntry {
    kind: 'person' | 'group' | 'subtree' | 'edge';
    key: string;
    label: string;
    henryCode: string;
    summary: string;
    personId?: string;
  }

  const pinnedItems = computed<PinnedItemEntry[]>(() => {
    void layoutRevision.value;
    const doc = activeDocument.value;
    if (!doc) return [];
    const items: PinnedItemEntry[] = [];
    const fmtSummary = (ovr: LayoutOverride) => {
      const parts: string[] = [];
      if (Math.abs(ovr.offsetX) >= 0.5 || Math.abs(ovr.offsetY) >= 0.5) {
        parts.push(`Δ(${Math.round(ovr.offsetX)}, ${Math.round(ovr.offsetY)})`);
      }
      if (Math.abs(ovr.rotationDeg) >= 0.5) {
        parts.push(`${Math.round(ovr.rotationDeg)}°`);
      }
      if (Math.abs((ovr.scale || 1) - 1) >= 0.01) {
        parts.push(`${(ovr.scale || 1).toFixed(2)}×`);
      }
      return parts.join(' · ') || 'fixiert';
    };

    for (const sm of Object.values(doc.subtreeMounts)) {
      if (!sm.layoutOverride?.isPinned) continue;
      const subDoc = documentsById.value[sm.subDocumentId];
      const p = persons.value.find(x => x.id === sm.anchorPersonId);
      const pName = p ? `${p.given_name || ''} ${p.surname || ''}`.trim() : sm.anchorPersonId;
      items.push({
        kind: 'subtree',
        key: sm.anchorPersonId,
        label: subDoc ? `🌿 ${subDoc.name}` : `🌿 ${pName}`,
        henryCode: getPersonHenryCode(sm.anchorPersonId),
        summary: fmtSummary(sm.layoutOverride),
        personId: sm.anchorPersonId,
      });
    }

    for (const pr of Object.values(doc.personRules)) {
      if (!pr.layoutOverride?.isPinned) continue;
      const p = persons.value.find(x => x.id === pr.personId);
      const pName = p ? `${p.given_name || ''} ${p.surname || ''}`.trim() : pr.personId;
      items.push({
        kind: 'person',
        key: pr.personId,
        label: pName || pr.personId,
        henryCode: getPersonHenryCode(pr.personId),
        summary: fmtSummary(pr.layoutOverride),
        personId: pr.personId,
      });
    }

    for (const gr of Object.values(doc.groupRules)) {
      if (!gr.layoutOverride?.isPinned || gr.groupKey.startsWith('__')) continue;
      const parentName = gr.anchorParentId
        ? (() => {
            const p = persons.value.find(x => x.id === gr.anchorParentId);
            return p ? `${p.given_name || ''} ${p.surname || ''}`.trim() : gr.anchorParentId;
          })()
        : 'Wurzelgruppe';
      items.push({
        kind: 'group',
        key: gr.groupKey,
        label: `Gruppe (${parentName})`,
        henryCode: gr.anchorParentId ? getPersonHenryCode(gr.anchorParentId) : '',
        summary: fmtSummary(gr.layoutOverride),
        personId: gr.anchorParentId || doc.rootPersonId,
      });
    }

    for (const ew of Object.values(doc.edgeWaypoints)) {
      if (!ew.isPinned) continue;
      const p = persons.value.find(x => x.id === ew.parentPersonId);
      const parentName = p ? `${p.given_name || ''} ${p.surname || ''}`.trim() : ew.parentPersonId;
      const wpCount = ew.customWaypoints?.length || 0;
      const summary =
        wpCount > 0
          ? `${wpCount} Wegpunkt(e)`
          : `Δ(${Math.round(ew.verticalChannelDeltaX)}, ${Math.round(ew.laneOffsetDelta)})`;
      items.push({
        kind: 'edge',
        key: ew.edgeKey,
        label: `Linie (${parentName})`,
        henryCode: getPersonHenryCode(ew.parentPersonId),
        summary,
        personId: ew.parentPersonId,
      });
    }

    return items;
  });

  async function unpinItem(kind: 'person' | 'group' | 'subtree' | 'edge', key: string) {
    const doc = activeDocument.value;
    if (!doc) return;
    pushUndoSnapshot();
    if (kind === 'person') {
      const pr = doc.personRules[key];
      if (!pr) return;
      pr.layoutOverride.isPinned = false;
      saveDraftToLocal();
      if (doc.id && !doc.id.startsWith('draft_')) {
        try {
          await withLocalDbWrite([doc.id], () =>
            invoke('upsert_person_layout_override', {
              documentId: doc.id,
              personId: key,
              layoutOverride: overrideToDto(pr.layoutOverride),
              autoPinOnChange: false,
            })
          );
        } catch {}
      }
    } else if (kind === 'subtree') {
      const sm = doc.subtreeMounts[key];
      if (!sm) return;
      sm.layoutOverride.isPinned = false;
      saveDraftToLocal();
      if (doc.id && !doc.id.startsWith('draft_')) {
        try {
          await withLocalDbWrite([doc.id], () =>
            invoke('upsert_subtree_mount_override', {
              parentDocumentId: doc.id,
              anchorPersonId: key,
              layoutOverride: overrideToDto(sm.layoutOverride),
              targetZoneId: sm.targetZoneId ?? null,
              detachFromLevelBands: sm.detachFromLevelBands,
              autoPinOnChange: false,
            })
          );
        } catch {}
      }
    } else if (kind === 'group') {
      const gr = doc.groupRules[key];
      if (!gr) return;
      gr.layoutOverride.isPinned = false;
      saveDraftToLocal();
      if (doc.id && !doc.id.startsWith('draft_')) {
        try {
          await withLocalDbWrite([doc.id], () =>
            invoke('upsert_group_layout_override', {
              documentId: doc.id,
              groupKey: key,
              layoutOverride: overrideToDto(gr.layoutOverride),
              autoPinOnChange: false,
            })
          );
        } catch {}
      }
    } else if (kind === 'edge') {
      const ew = doc.edgeWaypoints[key];
      if (!ew) return;
      ew.isPinned = false;
      saveDraftToLocal();
      await persistEdgeWaypointToDb(doc, ew);
    }
  }

  async function resetPinnedItemOverride(
    kind: 'person' | 'group' | 'subtree' | 'edge',
    key: string
  ) {
    if (kind === 'subtree') {
      await resetSubtreeTransform(key);
    } else if (kind === 'person') {
      resetManualOffset(key, null);
    } else if (kind === 'edge') {
      await resetEdgeWaypoint(key);
    } else {
      resetManualOffset(null, key);
    }
  }

  async function unpinAllItems() {
    const list = [...pinnedItems.value];
    for (const item of list) {
      await unpinItem(item.kind, item.key);
    }
  }

  function openInspectorTab(tab: 'cards' | 'zones' | 'reviews') {
    activeInspectorTab.value = tab;
    isInspectorCollapsed.value = false;
  }

  async function solveDesignLayout(
    mode: 'full' | 'incremental' = 'full',
    explicitNewPersonIds?: string[]
  ): Promise<DesignSolveResultDto | null> {
    const current = activeDocument.value;
    if (!current || isSolvingLayout.value) return null;

    const rootDocId = breadcrumbStack.value[0]?.documentId || current.id;
    const solveDoc =
      mode === 'incremental'
        ? documentsById.value[rootDocId] || current
        : current;

    // Einheitlicher aufrechter 0°-Kontur-Solver ohne Kraft-Relaxation
    if (mode === 'full') {
      const ps = solveDoc.placementSettings;
      if (
        ps.layoutMode !== 'shape_packed' ||
        !ps.breakGenerationLevels ||
        ps.enableForceRelaxation
      ) {
        solveDoc.placementSettings = {
          ...ps,
          layoutMode: 'shape_packed',
          breakGenerationLevels: true,
          enableForceRelaxation: false,
        };
        isDirty.value = true;
      }
    }

    if (solveDoc.id.startsWith('draft_') || isDirty.value) {
      const saved = await saveActiveDocument();
      if (!saved) return null;
    }

    const updatedTargetDoc =
      mode === 'incremental'
        ? documentsById.value[breadcrumbStack.value[0]?.documentId || activeDocumentId.value] ||
          activeDocument.value
        : activeDocument.value;
    if (!updatedTargetDoc || updatedTargetDoc.id.startsWith('draft_')) {
      return null;
    }

    const sg = sceneGraph.value;
    const subtreeHints =
      sg?.subtreeFrames
        .filter(f => f.parentDocumentId === updatedTargetDoc.id && f.displayMode === 'inline')
        .map(f => {
          const subDoc = documentsById.value[f.subDocumentId];
          const prof = (subDoc?.cardDensityProfile || 'standard') as CardDensityProfile;
          const spec = DENSITY_PROFILE_SPECS[prof] || DENSITY_PROFILE_SPECS.standard;
          const grp = sg.groups.find(g => g.subDocumentId === f.subDocumentId);
          return {
            anchor_person_id: f.anchorPersonId,
            sub_document_id: f.subDocumentId,
            parent_document_id: f.parentDocumentId,
            local_x: f.x,
            local_y: f.y,
            width: f.width,
            height: f.height,
            pivot_x: f.pivotX,
            pivot_y: f.pivotY,
            person_count: f.personCount,
            parent_in_master_id: grp?.anchorParentId ?? null,
            card_density_profile: prof,
            name_font_size_px: spec.nameFontSize,
          };
        }) || [];

    const cardHints =
      sg?.cards
        .filter(c => !c.isCapsule)
        .map(c => {
          const ownerDoc = documentsById.value[c.ownerDocumentId] || updatedTargetDoc;
          const ovr = ownerDoc.personRules[c.personId]?.layoutOverride;
          return {
            person_id: c.personId,
            owner_document_id: c.ownerDocumentId,
            base_x: c.x - (ovr?.offsetX || 0),
            base_y: c.y - (ovr?.offsetY || 0),
            width: c.width,
            height: c.height,
            parent_person_id: null,
            children_ids: [],
          };
        }) || [];

    const capsuleGroupKeys = new Set(
      (sg?.cards || [])
        .filter(c => c.ownerDocumentId === updatedTargetDoc.id && c.isCapsule)
        .map(c => c.groupKey)
    );

    const ownerGroups =
      sg?.groups.filter(
        g => g.ownerDocumentId === updatedTargetDoc.id && (!g.isSubtree || capsuleGroupKeys.has(g.groupKey))
      ) || [];
    const topoDepthByPerson = new Map<string, number>();
    const topoDepthByGroupKey = new Map<string, number>();
    for (const g of ownerGroups) {
      const parentDepth = g.anchorParentId ? topoDepthByPerson.get(g.anchorParentId) ?? 1 : 0;
      const gDepth = parentDepth + 1;
      topoDepthByGroupKey.set(g.groupKey, gDepth);
      for (const mid of g.memberIds) {
        if (!topoDepthByPerson.has(mid)) topoDepthByPerson.set(mid, gDepth);
      }
    }

    const groupHints = ownerGroups.map((g, idx) => {
      const rule = updatedTargetDoc.groupRules[g.groupKey];
      const isGrpPinned = Boolean(
        rule?.layoutOverride?.isPinned ||
          g.memberIds.some(mid => Boolean(updatedTargetDoc.personRules[mid]?.layoutOverride?.isPinned))
      );
      return {
        group_key: g.groupKey,
        anchor_parent_id: g.anchorParentId ?? null,
        level: g.level,
        base_generation: topoDepthByGroupKey.get(g.groupKey) ?? g.level,
        topo_order: idx,
        member_ids: [...g.memberIds],
        member_local_centers_x: (g.colCentersX || []).map(cx => Math.round((cx - g.x) * 10) / 10),
        block_w: g.width,
        block_h: g.height,
        is_pinned: isGrpPinned,
        current_x: g.x,
        current_y: g.y,
        has_capsule: capsuleGroupKeys.has(g.groupKey),
      };
    });

    const zoneRefRect = sg?.zoneReferenceRect
      ? [
          sg.zoneReferenceRect.x,
          sg.zoneReferenceRect.y,
          sg.zoneReferenceRect.width,
          sg.zoneReferenceRect.height,
        ]
      : null;

    const masterBgMeta = updatedTargetDoc.bgAssetId
      ? mediaMetas.value[updatedTargetDoc.bgAssetId]
      : null;

    isSolvingLayout.value = true;
    solverProgress.value = {
      document_id: updatedTargetDoc.id,
      phase: 'loading',
      percent: 0,
      processed: 0,
      total: sg?.cards.length || 0,
      message: 'Starte Rust Layout-Solver…',
    };

    const unlisten = await listen<DesignSolveProgressPayload>('design-solver-progress', ev => {
      if (ev.payload?.document_id === updatedTargetDoc.id) {
        solverProgress.value = ev.payload;
      }
    });

    localDbWriteInFlight++;
    try {
      pushUndoSnapshot();
      const result = await invoke<DesignSolveResultDto>('solve_design_layout', {
        request: {
          document_id: updatedTargetDoc.id,
          mode,
          bg_natural_width:
            updatedTargetDoc.bgConfig?.naturalWidth || masterBgMeta?.width || 1200,
          bg_natural_height:
            updatedTargetDoc.bgConfig?.naturalHeight || masterBgMeta?.height || 900,
          bg_user_scale: (updatedTargetDoc.bgConfig?.scale ?? 100) / 100,
          bg_origin: [updatedTargetDoc.bgConfig?.x || 0, updatedTargetDoc.bgConfig?.y || 0],
          subtree_hints: subtreeHints,
          card_hints: cardHints,
          group_hints: groupHints,
          zone_reference_rect: zoneRefRect,
          new_person_ids: explicitNewPersonIds ?? null,
        },
      });

      const solvedRoot = dtoToModel(result.bundle.root_document);
      const nextDocs: Record<string, DesignDocumentModel> = {
        ...documentsById.value,
        [solvedRoot.id]: solvedRoot,
      };
      if (solvedRoot.updatedAt) {
        baseUpdatedAtById.value[solvedRoot.id] = solvedRoot.updatedAt;
        lastSeenDbDesignTimestamps[solvedRoot.id] = solvedRoot.updatedAt;
      }
      for (const [sid, sdto] of Object.entries(result.bundle.sub_documents || {})) {
        const subModel = dtoToModel(sdto);
        nextDocs[sid] = subModel;
        if (subModel.updatedAt) {
          baseUpdatedAtById.value[sid] = subModel.updatedAt;
          lastSeenDbDesignTimestamps[sid] = subModel.updatedAt;
        }
      }
      documentsById.value = nextDocs;

      const nextResolvedMap: Record<
        string,
        { zoneId: string | null; reason: string; appliedCardScale: number }
      > = {};
      for (const rep of result.subtree_reports || []) {
        nextResolvedMap[rep.anchor_person_id] = {
          zoneId: rep.resolved_zone_id,
          reason: rep.assignment_reason,
          appliedCardScale: rep.applied_card_scale,
        };
      }
      resolvedZoneBySubtree.value = nextResolvedMap;
      lastSolveSummary.value = {
        computedWorldScale: result.computed_world_scale,
        masterCardScale: result.master_card_scale,
        overlaps: result.overlap_count_after_relaxation,
        crossingsBefore: result.edge_crossing_estimate_before,
        crossingsAfter: result.edge_crossing_estimate_after,
        elapsedMs: result.elapsed_ms,
        incrementalCount: result.incremental_placements?.length || 0,
      };

      isDirty.value = false;
      layoutRevision.value++;
      saveDraftToLocal();
      await runGlobalRoutingNow();

      if (mode === 'incremental') {
        showStatus(
          `${result.incremental_placements.length} neue/ungeprüfte Person(en) kollisionsfrei nachplatziert (${result.elapsed_ms} ms).`
        );
      } else {
        const contourGroups = Object.values(solvedRoot.groupRules || {}).filter(
          gr => Boolean(gr.autoTransform)
        ).length;
        const unitText =
          result.subtree_reports.length > 0
            ? `${result.subtree_reports.length} Subbaum-Container`
            : `${contourGroups} Gruppen in Kontur`;
        showStatus(
          `Auto-Placement gelöst: Weltfaktor ${result.computed_world_scale.toFixed(2)}× · ${unitText} · ${result.elapsed_ms} ms`
        );
      }
      return result;
    } catch (err) {
      showError(`Layout-Solver fehlgeschlagen: ${String(err)}`);
      return null;
    } finally {
      localDbWriteInFlight = Math.max(0, localDbWriteInFlight - 1);
      unlisten();
      isSolvingLayout.value = false;
    }
  }

  // ============================================================================
  // Zero-PII KI-Layout-Austausch (.lgai.json / Wireframe-SVG / Companion-Prompt)
  // ============================================================================

  async function ensureActiveDocSavedForAi(): Promise<DesignDocumentModel | null> {
    const current = activeDocument.value;
    if (!current) return null;
    if (current.id.startsWith('draft_') || isDirty.value) {
      const saved = await saveActiveDocument();
      if (!saved) return null;
    }
    const fresh = activeDocument.value;
    if (!fresh || fresh.id.startsWith('draft_')) return null;
    return fresh;
  }

  function collectMeasuredSceneGeometryForAi(
    targetDoc: DesignDocumentModel,
    includeLocalLabels: boolean
  ) {
    const sg = sceneGraph.value;
    const refRect = sg?.zoneReferenceRect;
    const canvas = {
      x: refRect?.x ?? 0,
      y: refRect?.y ?? 0,
      width: Math.max(400, refRect?.width ?? 1600),
      height: Math.max(300, refRect?.height ?? 1200),
      growthDirection: targetDoc.growthDirection || 'bottom_up',
    };

    const groupByKey = new Map((sg?.groups || []).map(g => [g.groupKey, g]));

    const subtrees = (sg?.subtreeFrames || []).map(f => {
      const parentDoc = documentsById.value[f.parentDocumentId] || targetDoc;
      const mount = parentDoc.subtreeMounts[f.anchorPersonId];
      return {
        sub_document_id: f.subDocumentId,
        anchor_person_id: f.anchorPersonId,
        parent_document_id: f.parentDocumentId,
        display_mode: f.displayMode,
        node_count: f.personCount,
        generation_span: f.generationSpan,
        is_pinned: Boolean(f.isPinned || mount?.layoutOverride?.isPinned),
        current_zone_id: f.targetZoneId ?? mount?.targetZoneId ?? null,
        current_scale: f.localTransform?.scale ?? 1,
        current_x: f.localTransform?.x ?? 0,
        current_y: f.localTransform?.y ?? 0,
        local_x: f.x,
        local_y: f.y,
        width: f.width,
        height: f.height,
        pivot_x: f.pivotX,
        pivot_y: f.pivotY,
        local_name: includeLocalLabels ? f.subDocumentName : null,
      };
    });

    const groups = (sg?.groups || []).map(g => {
      const ownerDoc = documentsById.value[g.ownerDocumentId] || targetDoc;
      const rule = ownerDoc.groupRules[g.groupKey];
      return {
        group_key: g.groupKey,
        owner_document_id: g.ownerDocumentId,
        anchor_parent_id: g.anchorParentId ?? null,
        level: g.level,
        member_ids: [...g.memberIds],
        max_columns_per_row: g.maxColumnsPerRow ?? null,
        is_pinned: Boolean(rule?.layoutOverride?.isPinned),
        current_zone_id: rule?.targetZoneId ?? null,
        x: g.x,
        y: g.y,
        width: g.width,
        height: g.height,
      };
    });

    const nodes = (sg?.cards || []).map(c => {
      const ownerDoc = documentsById.value[c.ownerDocumentId] || targetDoc;
      const grp = groupByKey.get(c.groupKey);
      const ovr = ownerDoc.personRules[c.personId]?.layoutOverride;
      const dx = ovr?.offsetX || 0;
      const dy = ovr?.offsetY || 0;
      const siblingOrder = grp ? Math.max(0, grp.memberIds.indexOf(c.personId)) : c.colIndex;
      const slotLocalX = grp ? c.x - grp.x - dx : 0;
      const slotLocalY = grp ? c.y - grp.y - dy : 0;
      return {
        person_id: c.personId,
        group_key: c.groupKey,
        owner_document_id: c.ownerDocumentId,
        level: c.level,
        sibling_order: siblingOrder,
        width: c.width,
        height: c.height,
        is_capsule: c.isCapsule,
        is_pinned: Boolean(c.isPinned || ovr?.isPinned),
        x: c.x,
        y: c.y,
        scale: c.scale || 1,
        slot_local_x: slotLocalX,
        slot_local_y: slotLocalY,
        local_label: includeLocalLabels ? c.fullName : null,
      };
    });

    const edges = (sg?.edges || []).map(e => {
      const ownerDoc = documentsById.value[e.ownerDocumentId] || targetDoc;
      const wp = ownerDoc.edgeWaypoints[e.edgeKey] || targetDoc.edgeWaypoints[e.edgeKey];
      return {
        edge_key: e.edgeKey,
        owner_document_id: e.ownerDocumentId,
        parent_person_id: e.parentPersonId,
        target_group_key: e.targetGroupKey,
        is_pinned: Boolean(e.isPinned || wp?.isPinned),
        current_waypoints: wp?.customWaypoints?.length
          ? wp.customWaypoints
          : e.polylinePoints || [],
      };
    });

    return { canvas, subtrees, groups, nodes, edges };
  }

  async function generateAiEnvelopePreview(
    options: AiExportOptions
  ): Promise<LgAiEnvelopeV1 | null> {
    try {
      const doc = await ensureActiveDocSavedForAi();
      if (!doc) return null;
      const measured = collectMeasuredSceneGeometryForAi(doc, options.privacyMode === 'local_full');
      const envelope = await invoke<LgAiEnvelopeV1>('build_design_ai_envelope', {
        request: {
          document_id: doc.id,
          privacy_mode: options.privacyMode,
          dimension_rounding_px: options.dimensionRoundingPx,
          canvas: measured.canvas,
          rules: options.rules
            ? {
                strictOuterShapeContainment: true,
                uprightCardsOnly: true,
                preventCardOverlaps: true,
                minCardGapPx: 10,
                minimizeEdgeBridges: true,
                compactParentChildDistance: true,
                respectPinnedElements: true,
                allowedSubtreeScaleRange: [0.75, 1.15],
                treatSubtreesAsRigidBlocks: false,
                ...options.rules,
              }
            : null,
          subtrees: measured.subtrees,
          groups: measured.groups,
          nodes: measured.nodes,
          edges: measured.edges,
        },
      });
      return envelope;
    } catch (err) {
      showError(`KI-Paket konnte nicht erstellt werden: ${String(err)}`);
      return null;
    }
  }

  async function exportAiLayoutFiles(
    options: AiExportOptions
  ): Promise<{ jsonPath: string; pngPath?: string; svgPath?: string; promptPath?: string } | null> {
    const envelope = await generateAiEnvelopePreview(options);
    if (!envelope) return null;
    const doc = activeDocument.value;
    const cleanName = (doc?.name || 'stammbaum').replace(/[^a-zA-Z0-9äöüÄÖÜß_-]+/g, '_');
    const baseSuggestion =
      options.privacyMode === 'zero_pii'
        ? `lineagegraph_${envelope.documentToken}.lgai.json`
        : `${cleanName}_local.lgai.json`;
    try {
      const filePath = await save({
        title: 'KI-Layout-Paket (.lgai.json) speichern',
        defaultPath: baseSuggestion,
        filters: [{ name: 'LineageGraph KI-Layout (*.lgai.json)', extensions: ['json'] }],
      });
      if (!filePath || typeof filePath !== 'string') return null;

      await invoke('save_design_file', {
        filePath,
        content: JSON.stringify(envelope, null, 2),
      });

      const stem = filePath.replace(/\.lgai\.json$/i, '').replace(/\.json$/i, '');
      const fileName = filePath.split(/[\\/]/).pop() || baseSuggestion;
      const result: { jsonPath: string; pngPath?: string; svgPath?: string; promptPath?: string } = {
        jsonPath: filePath,
      };

      if (options.includeWireframePng) {
        const pngPath = `${stem}.lgai.wireframe.png`;
        const rendered = await renderAnonymizedWireframePng(envelope, 1400);
        const bytes = Array.from(new Uint8Array(await rendered.blob.arrayBuffer()));
        await invoke('save_binary_file', { filePath: pngPath, data: bytes });
        result.pngPath = pngPath;
      }

      if (options.includeWireframeSvg) {
        const svgPath = `${stem}.lgai.wireframe.svg`;
        const svgContent = generateAnonymizedWireframeSvg(envelope);
        await invoke('save_design_file', { filePath: svgPath, content: svgContent });
        result.svgPath = svgPath;
      }

      if (options.includeCompanionPrompt) {
        const promptPath = `${stem}.lgai.prompt.md`;
        const promptContent = generateCompanionAiPrompt(envelope, fileName, {
          wireframePngFileName: result.pngPath?.split(/[\\/]/).pop(),
          wireframeSvgFileName: result.svgPath?.split(/[\\/]/).pop(),
        });
        await invoke('save_design_file', { filePath: promptPath, content: promptContent });
        result.promptPath = promptPath;
      }

      showStatus(`KI-Layout-Paket nach ${filePath} exportiert.`);
      return result;
    } catch (err) {
      showError(`KI-Export fehlgeschlagen: ${String(err)}`);
      return null;
    }
  }

  async function previewAiLayoutFile(
    explicitPath?: string
  ): Promise<{ filePath: string; report: AiImportValidationReport } | null> {
    try {
      const doc = await ensureActiveDocSavedForAi();
      if (!doc) return null;
      let filePath = explicitPath;
      if (!filePath) {
        const selected = await open({
          title: 'KI-Layout-Ergebnis (.lgai.json) auswählen',
          multiple: false,
          filters: [{ name: 'LineageGraph KI-Layout (*.json)', extensions: ['json'] }],
        });
        if (!selected || typeof selected !== 'string') return null;
        filePath = selected;
      }

      const content = await invoke<string>('read_design_file', { filePath });
      const measured = collectMeasuredSceneGeometryForAi(doc, false);
      const report = await invoke<AiImportValidationReport>('preview_design_ai_import', {
        request: {
          document_id: doc.id,
          envelope_json: content,
          current_nodes: measured.nodes,
          current_groups: measured.groups,
          current_edges: measured.edges,
          canvas: measured.canvas,
        },
      });
      return { filePath, report };
    } catch (err) {
      showError(`KI-Prüfung fehlgeschlagen: ${String(err)}`);
      return null;
    }
  }

  async function applyAiLayoutFile(
    filePath: string
  ): Promise<AiImportValidationReport | null> {
    const doc = await ensureActiveDocSavedForAi();
    if (!doc) return null;
    localDbWriteInFlight++;
    try {
      const content = await invoke<string>('read_design_file', { filePath });
      const measured = collectMeasuredSceneGeometryForAi(doc, false);
      pushUndoSnapshot();

      const res = await invoke<{
        bundle: DesignTreeBundleDto;
        report: AiImportValidationReport;
      }>('apply_design_ai_import', {
        request: {
          document_id: doc.id,
          envelope_json: content,
          current_nodes: measured.nodes,
          current_groups: measured.groups,
          current_edges: measured.edges,
          canvas: measured.canvas,
        },
      });

      const importedBundle = bundleDtoToModel(res.bundle);
      const nextDocs: Record<string, DesignDocumentModel> = {
        ...documentsById.value,
        [importedBundle.rootDocument.id]: importedBundle.rootDocument,
      };
      if (importedBundle.rootDocument.updatedAt) {
        baseUpdatedAtById.value[importedBundle.rootDocument.id] =
          importedBundle.rootDocument.updatedAt;
        lastSeenDbDesignTimestamps[importedBundle.rootDocument.id] =
          importedBundle.rootDocument.updatedAt;
      }
      for (const [sid, subModel] of Object.entries(importedBundle.subDocuments || {})) {
        nextDocs[sid] = subModel;
        if (subModel.updatedAt) {
          baseUpdatedAtById.value[sid] = subModel.updatedAt;
          lastSeenDbDesignTimestamps[sid] = subModel.updatedAt;
        }
      }
      documentsById.value = nextDocs;
      mediaAssets.value = { ...mediaAssets.value, ...importedBundle.mediaAssets };
      mediaMetas.value = { ...mediaMetas.value, ...importedBundle.mediaMetas };

      isDirty.value = false;
      layoutRevision.value++;
      saveDraftToLocal();
      await runGlobalRoutingNow();

      showStatus(
        `KI-Layout übernommen: ${res.report.appliedGroups} Gruppen, ${res.report.appliedNodes} Kacheln, ${res.report.appliedEdges} Kanten.`
      );
      return res.report;
    } catch (err) {
      showError(`KI-Layout-Import fehlgeschlagen: ${String(err)}`);
      return null;
    } finally {
      localDbWriteInFlight = Math.max(0, localDbWriteInFlight - 1);
    }
  }

  async function resetAiTokensForActiveDoc(): Promise<number> {
    try {
      const doc = await ensureActiveDocSavedForAi();
      if (!doc) return 0;
      const count = await invoke<number>('reset_design_ai_tokens', {
        documentId: doc.id,
      });
      showStatus(`${count} Pseudonym-Token(s) zurückgesetzt.`);
      return count;
    } catch (err) {
      showError(`Token-Reset fehlgeschlagen: ${String(err)}`);
      return 0;
    }
  }

  const isRunningLocalAi = ref(false);
  const lastLocalAiRun = ref<{
    modelUsed: string;
    aiRationale: string;
    optimizerEngine: string;
    iterations: number;
    usedVision: boolean;
    report: AiImportValidationReport;
  } | null>(null);

  async function runLocalAiLayoutPass(params: {
    endpointUrl: string;
    modelId: string;
    userPrompt: string;
    privacyMode: 'zero_pii' | 'local_full';
    forceGenerateTrees: boolean;
    treatSubtreesAsRigidBlocks?: boolean;
    sendWireframePng?: boolean;
  }): Promise<AiImportValidationReport | null> {
    if (isRunningLocalAi.value) return null;
    const doc = await ensureActiveDocSavedForAi();
    if (!doc) return null;

    isRunningLocalAi.value = true;
    localDbWriteInFlight++;
    try {
      const measured = collectMeasuredSceneGeometryForAi(doc, params.privacyMode === 'local_full');
      const rulesPayload = params.treatSubtreesAsRigidBlocks
        ? {
            strictOuterShapeContainment: true,
            uprightCardsOnly: true,
            preventCardOverlaps: true,
            minCardGapPx: 10,
            minimizeEdgeBridges: true,
            compactParentChildDistance: true,
            respectPinnedElements: true,
            allowedSubtreeScaleRange: [0.75, 1.15],
            treatSubtreesAsRigidBlocks: true,
          }
        : null;

      // Strikt PII-freies Wireframe-PNG (nur neutrale Pseudonym-Boxen, Kanten & Konturen)
      let wireframePngDataUrl: string | null = null;
      if (params.sendWireframePng !== false) {
        try {
          const anonMeasured =
            params.privacyMode === 'zero_pii'
              ? measured
              : collectMeasuredSceneGeometryForAi(doc, false);
          const previewEnvelope = await invoke<LgAiEnvelopeV1>('build_design_ai_envelope', {
            request: {
              document_id: doc.id,
              privacy_mode: 'zero_pii',
              dimension_rounding_px: 4,
              canvas: anonMeasured.canvas,
              rules: rulesPayload,
              subtrees: anonMeasured.subtrees,
              groups: anonMeasured.groups,
              nodes: anonMeasured.nodes,
              edges: anonMeasured.edges,
            },
          });
          const renderedPng = await renderAnonymizedWireframePng(previewEnvelope, 1400);
          if (renderedPng.dataUrl.startsWith('data:image/png;base64,')) {
            wireframePngDataUrl = renderedPng.dataUrl;
          }
        } catch {
          // Best-Effort: Bei Canvas-/Rasterfehler sauber im Text-Only-Modus fortfahren
          wireframePngDataUrl = null;
        }
      }

      pushUndoSnapshot();

      const res = await invoke<{
        applyResult: {
          bundle: DesignTreeBundleDto;
          report: AiImportValidationReport;
        };
        aiRationale: string;
        optimizerEngine: string;
        iterations: number;
        modelUsed: string;
        usedVision?: boolean;
      }>('run_local_ai_layout_pass', {
        request: {
          endpoint_url: params.endpointUrl,
          model_id: params.modelId,
          user_prompt: params.userPrompt,
          force_generate_trees: params.forceGenerateTrees,
          wireframe_png_data_url: wireframePngDataUrl,
          export_request: {
            document_id: doc.id,
            privacy_mode: params.privacyMode,
            dimension_rounding_px: 4,
            canvas: measured.canvas,
            rules: rulesPayload,
            subtrees: measured.subtrees,
            groups: measured.groups,
            nodes: measured.nodes,
            edges: measured.edges,
          },
        },
      });

      const importedBundle = bundleDtoToModel(res.applyResult.bundle);
      const nextDocs: Record<string, DesignDocumentModel> = {
        ...documentsById.value,
        [importedBundle.rootDocument.id]: importedBundle.rootDocument,
      };
      if (importedBundle.rootDocument.updatedAt) {
        baseUpdatedAtById.value[importedBundle.rootDocument.id] =
          importedBundle.rootDocument.updatedAt;
        lastSeenDbDesignTimestamps[importedBundle.rootDocument.id] =
          importedBundle.rootDocument.updatedAt;
      }
      for (const [sid, subModel] of Object.entries(importedBundle.subDocuments || {})) {
        nextDocs[sid] = subModel;
        if (subModel.updatedAt) {
          baseUpdatedAtById.value[sid] = subModel.updatedAt;
          lastSeenDbDesignTimestamps[sid] = subModel.updatedAt;
        }
      }
      documentsById.value = nextDocs;
      mediaAssets.value = { ...mediaAssets.value, ...importedBundle.mediaAssets };
      mediaMetas.value = { ...mediaMetas.value, ...importedBundle.mediaMetas };

      lastLocalAiRun.value = {
        modelUsed: res.modelUsed,
        aiRationale: res.aiRationale,
        optimizerEngine: res.optimizerEngine,
        iterations: res.iterations,
        usedVision: Boolean(res.usedVision),
        report: res.applyResult.report,
      };

      isDirty.value = false;
      layoutRevision.value++;
      saveDraftToLocal();
      await runGlobalRoutingNow();

      showStatus(
        `Lokale KI (${res.modelUsed}): ${res.applyResult.report.appliedNodes} Kacheln platziert (${res.applyResult.report.overlapCount} Überlappungen).`
      );
      return res.applyResult.report;
    } catch (err) {
      showError(`Lokale KI fehlgeschlagen: ${String(err)}`);
      return null;
    } finally {
      localDbWriteInFlight = Math.max(0, localDbWriteInFlight - 1);
      isRunningLocalAi.value = false;
    }
  }

  watch(
    persons,
    () => {
      syncKnownPersonsAndFlagNew();
    },
    { deep: false }
  );

  watch(effectiveRootId, (nextRoot, prevRoot) => {
    if (nextRoot && nextRoot !== prevRoot) {
      initStudioForActiveRoot();
    }
  });

  if (activeTree) {
    watch(activeTree, (nextTree, prevTree) => {
      if (nextTree && nextTree !== prevTree) {
        baseUpdatedAtById.value = {};
        hasExternalDesignConflict.value = false;
        lastSeenDbDesignTimestamps = {};
        initStudioForActiveRoot();
      }
    });
  }

  return {
    // State
    activeDocument,
    activeDocumentId,
    documentsById,
    mediaAssets,
    mediaMetas,
    breadcrumbStack,
    savedMasterList,
    savedSubtreeList,
    sceneGraph,
    selectedPersonId,
    selectedGroupKey,
    selectedEdgeKey,
    selectedZoneId,
    selectedSubtreeAnchorId,
    showLevelGrid,
    showTargetZones,
    isSplitToolActive,
    isInspectorCollapsed,
    activeInspectorTab,
    activeZoneTool,
    dragPreview,
    statusToast,
    errorToast,
    isDirty,
    isLoading,
    isSolvingLayout,
    isRoutingGlobalEdges,
    routedGlobalEdges,
    solverProgress,
    resolvedZoneBySubtree,
    lastSolveSummary,
    canUndo,
    canRedo,
    isInSubtreeMode,
    effectiveRootId,
    hasExternalDesignConflict,
    filterNeedsReviewOnly,
    openReviewCards,
    openReviewCount,

    // Lifecycle & Persistence
    initStudioForActiveRoot,
    refreshDocumentCatalogs,
    loadDocumentById,
    saveActiveDocument,
    reloadActiveFromDisk,
    forceOverwriteActiveDocument,
    handleExternalDesignSync,
    deleteSavedDocument,
    resetToDefaultLayout,

    // History
    undo,
    redo,

    // Policies & Card Config
    setGrowthDirection,
    setLineagePolicy,
    setEnableLineBridges,
    setCardDensityProfile,
    updateCardConfig,
    updatePlacementSettings,
    updateScaleHarmonization,
    solveDesignLayout,

    // Layout & Graph Editing
    setGroupMaxColumns,
    shiftGroupLevel,
    beginInteractiveDrag,
    finishInteractiveDrag,
    getCardManualOffset,
    getGroupRelativeX,
    setCardManualOffset,
    togglePersonPinned,
    setGroupRelativeXLive,
    getLevelGapDelta,
    setLevelGapLive,
    adjustLevelGap,
    resetLevelGap,
    hasManualOffset,
    resetManualOffset,
    dockGroupCluster,
    dockClusterToNeighbor,
    undockGroup,
    detachCardFromSiblingGroup,
    reattachCardToSiblingGroup,
    splitSiblingGroupAtIndex,
    splitDockedClusterAtGroup,
    mergeSplitSiblingGroups,
    togglePersonHidden,
    unhideAllPersons,
    toggleSplitChildrenByMarriage,
    switchImplexBranchParent,
    updateEdgeWaypoint,
    updateEdgeBusOffset,
    applyEdgeSegmentShift,
    setEdgeCustomWaypointsLive,
    commitEdgeWaypoint,
    removeEdgeCustomWaypoint,
    toggleEdgePinned,
    resetEdgeWaypoint,
    ensureGlobalRoutingSettled,
    scheduleGlobalRoutingRefresh,

    // Subtrees & Henry Lookup
    resolvedBranchIndex,
    allLineageBranches,
    saveSubtreeAnchorAsCentralBranch,
    getPersonHenryCode,
    createAndMountSubtree,
    mountExistingSubtree,
    openSubtreeFromCatalog,
    unmountSubtree,
    setSubtreeDisplayMode,
    setShowMasterRootTree,
    setShowPanelQrCodes,
    setAllSubtreesDisplayMode,
    autoArrangeDetachedPanelsGrid,
    setSubtreeTransformLive,
    commitSubtreeTransform,
    toggleSubtreePinned,
    resetSubtreeTransform,
    setSubtreeTargetZone,
    enterSubtree,
    navigateBreadcrumb,

    // Assets & Encrypted Export
    uploadBackgroundAsset,
    updateBackgroundConfig,
    removeBackgroundAsset,
    exportDesignToJsonFile,
    importDesignFromJsonFile,
    exportEncryptedProjectPackage,
    importEncryptedProjectPackage,
    // Lebende Dokumente & Zielzonen (v3)
    resolvePersonReview,
    resolveAllReviews,
    flagPersonForReview,
    upsertTargetZone,
    updateTargetZoneLive,
    commitTargetZone,
    moveTargetZoneOrder,
    deleteTargetZone,
    exportZonesAsSvgDocument,
    saveZonesAsSvgFile,
    importZonesFromSvgInput,
    importZoneFromPngMaskFile,
    // Zero-PII KI-Layout-Austausch (Stufe 1) & Lokale Direkt-KI (Stufe 2)
    generateAiEnvelopePreview,
    exportAiLayoutFiles,
    previewAiLayoutFile,
    applyAiLayoutFile,
    resetAiTokensForActiveDoc,
    isRunningLocalAi,
    lastLocalAiRun,
    runLocalAiLayoutPass,
    pinnedItems,
    unpinItem,
    unpinAllItems,
    resetPinnedItemOverride,
    getGroupOffsetY,
    setGroup2DOffsetLive,
    openInspectorTab,
    // UI visibility state
    setShowTargetZones: (val: boolean) => {
      showTargetZones.value = val;
    },
    setSplitToolActive: (val: boolean) => {
      isSplitToolActive.value = val;
    },
    toggleSplitTool: () => {
      isSplitToolActive.value = !isSplitToolActive.value;
    },
  };
}

export function bundleDtoToModel(bundleDto: DesignTreeBundleDto): DesignTreeBundle {
  const rootDocument = dtoToModel(bundleDto.root_document);
  const subDocuments: Record<string, DesignDocumentModel> = {};
  for (const [sid, sdto] of Object.entries(bundleDto.sub_documents || {})) {
    subDocuments[sid] = dtoToModel(sdto);
  }
  const mediaMetas: Record<string, MediaAssetMeta> = {};
  for (const [aid, m] of Object.entries(bundleDto.media_metas || {})) {
    mediaMetas[aid] = {
      id: m.id,
      fileName: m.file_name,
      mimeType: m.mime_type,
      width: m.width,
      height: m.height,
      byteSize: m.byte_size,
      createdAt: m.created_at,
    };
  }
  return {
    rootDocument,
    subDocuments,
    mediaAssets: bundleDto.media_assets || {},
    mediaMetas,
  };
}

export type DesignStudioStore = ReturnType<typeof useDesignStudioStore>;
