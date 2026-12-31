import type { Person } from '../../composables/usePersons';
import { targetZoneToWorldSvg, type ZoneReferenceRect } from './affineTransform';
import { computeSynchronizedContourLayout, type ContourLayoutOptions } from './contourLayoutEngine';
import { routeSceneEdges } from './edgeRouter';
import type {
  DesignSceneGraph,
  DesignTreeBundle,
  RoutedGlobalEdgeCacheEntry,
  SceneTargetZone,
} from './sceneTypes';

export function buildDesignSceneGraph(
  bundle: DesignTreeBundle,
  persons: Person[],
  locale: string = 'de',
  globalRoutedCache?: Record<string, RoutedGlobalEdgeCacheEntry>,
  options?: ContourLayoutOptions
): DesignSceneGraph {
  const layout = computeSynchronizedContourLayout(bundle, persons, locale, options);
  const edges = routeSceneEdges(bundle, layout, globalRoutedCache);
  const masterDoc = bundle.rootDocument;

  const masterBg = layout.backgrounds.find(
    bg => bg.scope === 'master' && bg.ownerDocumentId === masterDoc.id
  );
  const worldScale = masterDoc.placementSettings?.computedWorldScale || 1;
  const userScale = (masterDoc.bgConfig?.scale ?? 100) / 100;

  let contentMinX = Infinity;
  let contentMinY = Infinity;
  let contentMaxX = -Infinity;
  let contentMaxY = -Infinity;

  for (const c of layout.cards) {
    if (c.worldAabb.minX < contentMinX) contentMinX = c.worldAabb.minX;
    if (c.worldAabb.minY < contentMinY) contentMinY = c.worldAabb.minY;
    if (c.worldAabb.maxX > contentMaxX) contentMaxX = c.worldAabb.maxX;
    if (c.worldAabb.maxY > contentMaxY) contentMaxY = c.worldAabb.maxY;
  }

  for (const f of layout.subtreeFrames) {
    if (f.worldAabb.minX < contentMinX) contentMinX = f.worldAabb.minX;
    if (f.worldAabb.minY < contentMinY) contentMinY = f.worldAabb.minY;
    if (f.worldAabb.maxX > contentMaxX) contentMaxX = f.worldAabb.maxX;
    if (f.worldAabb.maxY > contentMaxY) contentMaxY = f.worldAabb.maxY;
  }

  const storedNatW = masterDoc.bgConfig?.naturalWidth || 0;
  const storedNatH = masterDoc.bgConfig?.naturalHeight || 0;

  const zoneReferenceRect: ZoneReferenceRect = masterBg
    ? {
        x: masterBg.x,
        y: masterBg.y,
        width: masterBg.width,
        height: masterBg.height,
        naturalWidth: masterBg.naturalWidth,
        naturalHeight: masterBg.naturalHeight,
      }
    : storedNatW > 0 && storedNatH > 0
      ? {
          x: masterDoc.bgConfig?.x || 0,
          y: masterDoc.bgConfig?.y || 0,
          width: storedNatW * worldScale * userScale,
          height: storedNatH * worldScale * userScale,
          naturalWidth: storedNatW,
          naturalHeight: storedNatH,
        }
      : (() => {
          // Ohne Hintergrundbild und ohne gespeicherte virtuelle Referenz verankern wir
          // das Referenzrechteck zentriert um den realen Stammbaum statt starr bei (0,0).
          const pad = 120;
          const hasContent = Number.isFinite(contentMinX) && Number.isFinite(contentMinY);
          const rawW = hasContent ? Math.max(900, contentMaxX - contentMinX + pad * 2) : 1200;
          const rawH = hasContent ? Math.max(700, contentMaxY - contentMinY + pad * 2) : 900;
          const rawX = hasContent
            ? (contentMinX + contentMaxX) / 2 - rawW / 2
            : masterDoc.bgConfig?.x || 0;
          const rawY = hasContent
            ? (contentMinY + contentMaxY) / 2 - rawH / 2
            : masterDoc.bgConfig?.y || 0;
          const denom = Math.max(0.05, worldScale * userScale);
          return {
            x: rawX,
            y: rawY,
            width: rawW,
            height: rawH,
            naturalWidth: Math.round(rawW / denom),
            naturalHeight: Math.round(rawH / denom),
          };
        })();

  const targetZones: SceneTargetZone[] = (masterDoc.targetZones || [])
    .slice()
    .sort((a, b) => a.sortOrder - b.sortOrder)
    .map(z => {
      const projected = targetZoneToWorldSvg(z, zoneReferenceRect);
      return {
        id: z.id,
        name: z.name,
        sortOrder: z.sortOrder,
        shape: z.shape,
        svgPath: projected.svgPath,
        pathTransform: projected.pathTransform,
        guidePointsWorld: projected.guidePointsWorld,
        centerWorld: projected.centerWorld,
        allowAutoRotation: z.allowAutoRotation,
        targetFillRatio: z.targetFillRatio,
      };
    });

  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;

  for (const c of layout.cards) {
    if (c.worldAabb.minX < minX) minX = c.worldAabb.minX;
    if (c.worldAabb.minY < minY) minY = c.worldAabb.minY;
    if (c.worldAabb.maxX > maxX) maxX = c.worldAabb.maxX;
    if (c.worldAabb.maxY > maxY) maxY = c.worldAabb.maxY;
  }

  for (const f of layout.subtreeFrames) {
    if (f.worldAabb.minX < minX) minX = f.worldAabb.minX;
    if (f.worldAabb.minY < minY) minY = f.worldAabb.minY;
    if (f.worldAabb.maxX > maxX) maxX = f.worldAabb.maxX;
    if (f.worldAabb.maxY > maxY) maxY = f.worldAabb.maxY;
  }

  for (const bg of layout.backgrounds) {
    if (bg.worldAabb.minX < minX) minX = bg.worldAabb.minX;
    if (bg.worldAabb.minY < minY) minY = bg.worldAabb.minY;
    if (bg.worldAabb.maxX > maxX) maxX = bg.worldAabb.maxX;
    if (bg.worldAabb.maxY > maxY) maxY = bg.worldAabb.maxY;
  }

  for (const l of layout.levels) {
    if (l.topY < minY) minY = l.topY;
    if (l.bottomY > maxY) maxY = l.bottomY;
  }

  if (!Number.isFinite(minX) || !Number.isFinite(minY)) {
    minX = 0;
    minY = 0;
    maxX = 800;
    maxY = 600;
  }

  const PAD = 60;
  const paddedMinX = Math.floor(minX - PAD);
  const paddedMinY = Math.floor(minY - PAD);
  const paddedMaxX = Math.ceil(maxX + PAD);
  const paddedMaxY = Math.ceil(maxY + PAD);

  return {
    documentId: masterDoc.id,
    documentName: masterDoc.name,
    rootPersonId: masterDoc.rootPersonId,
    growthDirection: masterDoc.growthDirection,
    lineagePolicy: masterDoc.lineagePolicy,
    routingStyle: masterDoc.routingStyle,
    enableLineBridges: masterDoc.enableLineBridges,
    levels: layout.levels,
    backgrounds: layout.backgrounds,
    zoneReferenceRect,
    targetZones,
    subtreeFrames: layout.subtreeFrames,
    groups: layout.groups,
    cards: layout.cards,
    edges,
    bounds: {
      minX: paddedMinX,
      minY: paddedMinY,
      maxX: paddedMaxX,
      maxY: paddedMaxY,
      width: Math.max(400, paddedMaxX - paddedMinX),
      height: Math.max(300, paddedMaxY - paddedMinY),
    },
  };
}
