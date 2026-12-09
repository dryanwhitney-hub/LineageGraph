<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { openUrl } from '@tauri-apps/plugin-opener';
import {
  availableGuideLocales,
  loadUserGuide,
  type UserGuideTocItem,
} from 'virtual:user-guide';
import {
  getLocaleDefinition,
  LOCALE_STORAGE_KEY,
  resolveLocale,
} from '../locales/registry';

const FONT_SCALE_STORAGE_KEY = 'lineagegraph_guide_font_scale';
const MIN_FONT_SCALE = 80;
const MAX_FONT_SCALE = 150;
const FONT_SCALE_STEP = 10;

const { t, locale } = useI18n();

const sidebarOpen = ref(true);
const searchQuery = ref('');
const searchInputRef = ref<HTMLInputElement | null>(null);
const contentPaneRef = ref<HTMLElement | null>(null);
const articleRef = ref<HTMLElement | null>(null);

const guideHtml = ref('');
const guideToc = ref<UserGuideTocItem[]>([]);
const activeSectionId = ref<string>('');
const showBackToTop = ref(false);

const hitElements = ref<HTMLElement[]>([]);
const activeHitIndex = ref<number>(-1);

// Non-persistent per-window override: resets every time the User Guide window is opened.
const manualGuideLocale = ref<string | null>(null);

const currentAppLocale = computed(() => resolveLocale(locale.value) ?? 'en');

function resolveGuideLocale(requested: string): string {
  const normalized = (resolveLocale(requested) ?? requested).toLowerCase();
  if (availableGuideLocales.includes(normalized)) {
    return normalized;
  }
  if (availableGuideLocales.includes('en')) {
    return 'en';
  }
  if (availableGuideLocales.includes('de')) {
    return 'de';
  }
  return availableGuideLocales[0] ?? 'en';
}

const activeGuideLocale = computed(
  () => manualGuideLocale.value ?? resolveGuideLocale(currentAppLocale.value)
);

const isFallbackActive = computed(
  () => manualGuideLocale.value === null && activeGuideLocale.value !== currentAppLocale.value
);

const fallbackNoticeText = computed(() =>
  t('user_guide_fallback_notice', {
    requested: getLocaleDefinition(currentAppLocale.value).endonym,
    shown: getLocaleDefinition(activeGuideLocale.value).endonym,
  })
);

const guideLanguageOptions = computed(() =>
  availableGuideLocales.map((code) => ({
    code,
    label: getLocaleDefinition(code).endonym,
  }))
);

function onGuideLocaleSelect(event: Event) {
  const target = event.target as HTMLSelectElement;
  if (availableGuideLocales.includes(target.value)) {
    manualGuideLocale.value = target.value;
  }
}

function loadFontScale(): number {
  try {
    const raw = window.localStorage.getItem(FONT_SCALE_STORAGE_KEY);
    if (!raw) return 100;
    const parsed = Number.parseInt(raw, 10);
    if (Number.isFinite(parsed) && parsed >= MIN_FONT_SCALE && parsed <= MAX_FONT_SCALE) {
      return parsed;
    }
  } catch {
    // ignore storage errors
  }
  return 100;
}

const fontScale = ref<number>(loadFontScale());

watch(fontScale, (val) => {
  try {
    window.localStorage.setItem(FONT_SCALE_STORAGE_KEY, String(val));
  } catch {
    // ignore storage errors
  }
});

function decreaseFont() {
  fontScale.value = Math.max(MIN_FONT_SCALE, fontScale.value - FONT_SCALE_STEP);
}

function increaseFont() {
  fontScale.value = Math.min(MAX_FONT_SCALE, fontScale.value + FONT_SCALE_STEP);
}

function resetFont() {
  fontScale.value = 100;
}

const filteredToc = computed<UserGuideTocItem[]>(() => {
  const q = searchQuery.value.trim().toLowerCase();
  if (!q) return guideToc.value;
  return guideToc.value.filter((item) => item.text.toLowerCase().includes(q));
});

function scrollToAnchor(rawId: string, smooth = true) {
  const id = decodeURIComponent(rawId.trim().replace(/^#/, ''));
  if (!id) return;
  const target = document.getElementById(id);
  if (!target) return;
  target.scrollIntoView({ behavior: smooth ? 'smooth' : 'auto', block: 'start' });
  activeSectionId.value = id;
}

function scrollToTop() {
  contentPaneRef.value?.scrollTo({ top: 0, behavior: 'smooth' });
}

function handlePrint() {
  window.print();
}

async function handleArticleClick(event: MouseEvent) {
  const target = event.target as HTMLElement | null;
  const anchor = target?.closest('a') as HTMLAnchorElement | null;
  if (!anchor) return;

  const href = anchor.getAttribute('href');
  if (!href) return;

  if (href.startsWith('#')) {
    event.preventDefault();
    scrollToAnchor(href);
    return;
  }

  if (/^(https?:|mailto:)/i.test(href)) {
    event.preventDefault();
    try {
      await openUrl(href);
    } catch {
      window.open(href, '_blank', 'noopener,noreferrer');
    }
  }
}

// --- Full-text search highlighting ---
function clearHighlights() {
  const root = articleRef.value;
  if (!root) return;
  const marks = root.querySelectorAll('mark.guide-search-hit');
  for (const mark of marks) {
    const parent = mark.parentNode;
    if (!parent) continue;
    parent.replaceChild(document.createTextNode(mark.textContent ?? ''), mark);
    parent.normalize();
  }
  hitElements.value = [];
  activeHitIndex.value = -1;
}

function applySearchHighlight(rawQuery: string) {
  clearHighlights();
  const query = rawQuery.trim();
  const root = articleRef.value;
  if (!query || query.length < 2 || !root) return;

  const lowerQuery = query.toLowerCase();
  const textNodes: Text[] = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode(node) {
      const parent = node.parentElement;
      if (!parent) return NodeFilter.FILTER_REJECT;
      if (parent.tagName === 'SCRIPT' || parent.tagName === 'STYLE') {
        return NodeFilter.FILTER_REJECT;
      }
      if (!node.nodeValue || !node.nodeValue.toLowerCase().includes(lowerQuery)) {
        return NodeFilter.FILTER_SKIP;
      }
      return NodeFilter.FILTER_ACCEPT;
    },
  });

  let current = walker.nextNode();
  while (current) {
    textNodes.push(current as Text);
    current = walker.nextNode();
  }

  const createdMarks: HTMLElement[] = [];
  for (const textNode of textNodes) {
    const value = textNode.nodeValue ?? '';
    const lowerVal = value.toLowerCase();
    let startIdx = 0;
    let matchIdx = lowerVal.indexOf(lowerQuery, startIdx);
    if (matchIdx === -1) continue;

    const fragment = document.createDocumentFragment();
    while (matchIdx !== -1) {
      if (matchIdx > startIdx) {
        fragment.appendChild(document.createTextNode(value.slice(startIdx, matchIdx)));
      }
      const mark = document.createElement('mark');
      mark.className = 'guide-search-hit';
      mark.textContent = value.slice(matchIdx, matchIdx + query.length);
      fragment.appendChild(mark);
      createdMarks.push(mark);

      startIdx = matchIdx + query.length;
      matchIdx = lowerVal.indexOf(lowerQuery, startIdx);
    }
    if (startIdx < value.length) {
      fragment.appendChild(document.createTextNode(value.slice(startIdx)));
    }
    textNode.parentNode?.replaceChild(fragment, textNode);
  }

  hitElements.value = createdMarks;
  if (createdMarks.length > 0) {
    focusHit(0);
  }
}

function focusHit(index: number) {
  const hits = hitElements.value;
  if (hits.length === 0) return;

  if (activeHitIndex.value >= 0 && activeHitIndex.value < hits.length) {
    hits[activeHitIndex.value].classList.remove('guide-search-hit-active');
  }
  const normalized = ((index % hits.length) + hits.length) % hits.length;
  activeHitIndex.value = normalized;
  const target = hits[normalized];
  target.classList.add('guide-search-hit-active');
  target.scrollIntoView({ behavior: 'smooth', block: 'center' });
}

function nextHit() {
  focusHit(activeHitIndex.value + 1);
}

function prevHit() {
  focusHit(activeHitIndex.value - 1);
}

function clearSearch() {
  searchQuery.value = '';
  clearHighlights();
  searchInputRef.value?.focus();
}

let searchDebounceTimer: ReturnType<typeof setTimeout> | null = null;
watch(searchQuery, (val) => {
  if (searchDebounceTimer) clearTimeout(searchDebounceTimer);
  searchDebounceTimer = setTimeout(() => {
    applySearchHighlight(val);
  }, 140);
});

function handleSearchKeydown(event: KeyboardEvent) {
  if (event.key === 'Enter') {
    event.preventDefault();
    if (event.shiftKey) {
      prevHit();
    } else {
      nextHit();
    }
  } else if (event.key === 'Escape') {
    clearSearch();
  }
}

function handleGlobalKeydown(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f') {
    event.preventDefault();
    searchInputRef.value?.focus();
    searchInputRef.value?.select();
  }
}

function handleContentScroll() {
  const pane = contentPaneRef.value;
  if (!pane) return;
  showBackToTop.value = pane.scrollTop > 320;
}

// --- ScrollSpy, dynamic guide loading & Tauri window lifecycle ---
let sectionObserver: IntersectionObserver | null = null;
let unlistenNavigate: UnlistenFn | null = null;
let guideLoadSequence = 0;

function findMatchingAnchorAfterSwitch(
  prevId: string,
  nextToc: UserGuideTocItem[]
): string | null {
  if (!prevId) return null;
  if (nextToc.some((item) => item.id === prevId)) return prevId;

  const numMatch = prevId.match(/^(\d+|a\d+)-/i);
  if (numMatch) {
    const prefix = `${numMatch[1].toLowerCase()}-`;
    const found = nextToc.find((item) => item.id.toLowerCase().startsWith(prefix));
    if (found) return found.id;
  }

  const chapterMatch = prevId.match(/^(?:kapitel|chapter)-(\d+)-/i);
  if (chapterMatch) {
    const num = chapterMatch[1];
    const found = nextToc.find((item) =>
      new RegExp(`^(?:kapitel|chapter)-${num}-`, 'i').test(item.id)
    );
    if (found) return found.id;
  }

  return null;
}

async function loadGuideContent(targetLocale: string, explicitAnchor?: string | null) {
  const seq = ++guideLoadSequence;
  const previousSectionId = activeSectionId.value;
  const compiled = await loadUserGuide(targetLocale);
  if (seq !== guideLoadSequence) return;

  clearHighlights();
  sectionObserver?.disconnect();
  guideHtml.value = compiled.html;
  guideToc.value = compiled.toc;
  activeSectionId.value = compiled.toc[0]?.id ?? '';

  await nextTick();
  if (seq !== guideLoadSequence) return;

  setupScrollSpy();

  if (searchQuery.value.trim().length >= 2) {
    applySearchHighlight(searchQuery.value);
  }

  const anchorToScroll =
    explicitAnchor || findMatchingAnchorAfterSwitch(previousSectionId, compiled.toc);
  if (anchorToScroll) {
    scrollToAnchor(anchorToScroll, false);
  } else if (contentPaneRef.value) {
    contentPaneRef.value.scrollTop = 0;
  }
}

async function syncWindowTitle() {
  const title = t('user_guide_window_title');
  document.title = title;
  try {
    await getCurrentWindow().setTitle(title);
  } catch {
    // Running outside Tauri (e.g. Vite browser preview)
  }
}

function handleStorageSync(event: StorageEvent) {
  if (event.key !== LOCALE_STORAGE_KEY || !event.newValue) return;
  const resolved = resolveLocale(event.newValue);
  if (!resolved) return;
  locale.value = resolved;
  if (typeof document !== 'undefined' && document.documentElement) {
    document.documentElement.lang = getLocaleDefinition(resolved).bcp47;
  }
  // Follow the main app language when changed externally.
  manualGuideLocale.value = null;
  void syncWindowTitle();
}

function setupScrollSpy() {
  const pane = contentPaneRef.value;
  const article = articleRef.value;
  if (!pane || !article) return;

  const headings = Array.from(article.querySelectorAll('h1[id], h2[id], h3[id]'));
  if (headings.length === 0) return;

  sectionObserver = new IntersectionObserver(
    (entries) => {
      const visible = entries
        .filter((e) => e.isIntersecting)
        .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
      if (visible.length > 0 && visible[0].target.id) {
        activeSectionId.value = visible[0].target.id;
      }
    },
    {
      root: pane,
      rootMargin: '-10% 0px -75% 0px',
      threshold: 0,
    }
  );

  for (const h of headings) {
    sectionObserver.observe(h);
  }
}

watch(activeGuideLocale, (nextLocale, prevLocale) => {
  if (nextLocale && nextLocale !== prevLocale) {
    void loadGuideContent(nextLocale);
  }
});

onMounted(async () => {
  window.addEventListener('keydown', handleGlobalKeydown);
  window.addEventListener('storage', handleStorageSync);

  await syncWindowTitle();

  try {
    unlistenNavigate = await listen<string>('user-guide:navigate', (event) => {
      if (typeof event.payload === 'string' && event.payload.trim()) {
        scrollToAnchor(event.payload);
      }
    });
  } catch {
    // Running outside Tauri
  }

  await loadGuideContent(activeGuideLocale.value, window.location.hash || null);
});

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleGlobalKeydown);
  window.removeEventListener('storage', handleStorageSync);
  if (searchDebounceTimer) clearTimeout(searchDebounceTimer);
  sectionObserver?.disconnect();
  unlistenNavigate?.();
});
</script>

<template>
  <div class="guide-shell">
    <!-- Top Toolbar -->
    <header class="guide-toolbar">
      <div class="toolbar-left">
        <button
          type="button"
          class="toolbar-btn icon-only"
          :title="t('user_guide_toggle_toc')"
          :aria-label="t('user_guide_toggle_toc')"
          @click="sidebarOpen = !sidebarOpen"
        >
          ☰
        </button>
        <div class="toolbar-title">
          <span class="title-icon" aria-hidden="true">📖</span>
          <span>{{ t('user_guide_window_title') }}</span>
        </div>
      </div>

      <div class="toolbar-search">
        <input
          ref="searchInputRef"
          v-model="searchQuery"
          type="search"
          class="search-input"
          :placeholder="t('user_guide_search_placeholder')"
          @keydown="handleSearchKeydown"
        />
        <span v-if="searchQuery.trim().length >= 2" class="search-counter">
          <template v-if="hitElements.length > 0">
            {{ activeHitIndex + 1 }} / {{ hitElements.length }}
          </template>
          <template v-else>
            {{ t('user_guide_search_no_results') }}
          </template>
        </span>
        <div v-if="hitElements.length > 0" class="search-nav">
          <button
            type="button"
            class="toolbar-btn compact"
            :title="t('user_guide_search_prev')"
            @click="prevHit"
          >
            ↑
          </button>
          <button
            type="button"
            class="toolbar-btn compact"
            :title="t('user_guide_search_next')"
            @click="nextHit"
          >
            ↓
          </button>
        </div>
      </div>

      <div class="toolbar-actions">
        <div v-if="guideLanguageOptions.length > 1" class="guide-lang-switch">
          <select
            class="toolbar-select"
            :value="activeGuideLocale"
            :title="t('user_guide_language_tooltip')"
            :aria-label="t('user_guide_language_label')"
            @change="onGuideLocaleSelect"
          >
            <option
              v-for="opt in guideLanguageOptions"
              :key="opt.code"
              :value="opt.code"
            >
              🌐 {{ opt.label }}
            </option>
          </select>
        </div>

        <div class="font-controls" role="group" :aria-label="t('user_guide_font_size')">
          <button
            type="button"
            class="toolbar-btn compact"
            :disabled="fontScale <= MIN_FONT_SCALE"
            :title="t('user_guide_font_smaller')"
            @click="decreaseFont"
          >
            A−
          </button>
          <button
            type="button"
            class="toolbar-btn compact font-pct"
            :title="t('user_guide_font_reset')"
            @click="resetFont"
          >
            {{ fontScale }}%
          </button>
          <button
            type="button"
            class="toolbar-btn compact"
            :disabled="fontScale >= MAX_FONT_SCALE"
            :title="t('user_guide_font_larger')"
            @click="increaseFont"
          >
            A+
          </button>
        </div>

        <button
          type="button"
          class="toolbar-btn primary"
          :title="t('user_guide_print_tooltip')"
          @click="handlePrint"
        >
          🖨️ {{ t('user_guide_print') }}
        </button>
      </div>
    </header>

    <!-- Main Split Layout -->
    <div class="guide-body">
      <aside v-show="sidebarOpen" class="guide-sidebar" :aria-label="t('user_guide_toc_title')">
        <div class="sidebar-header">{{ t('user_guide_toc_title') }}</div>
        <nav class="toc-list">
          <button
            v-for="item in filteredToc"
            :key="item.id"
            type="button"
            class="toc-item"
            :class="[`toc-level-${item.level}`, { active: activeSectionId === item.id }]"
            @click="scrollToAnchor(item.id)"
          >
            {{ item.text }}
          </button>
        </nav>
      </aside>

      <main
        ref="contentPaneRef"
        class="guide-content-pane"
        @scroll.passive="handleContentScroll"
      >
        <div v-if="isFallbackActive" class="guide-lang-banner" role="status">
          ℹ️ {{ fallbackNoticeText }}
        </div>

        <article
          ref="articleRef"
          class="guide-article"
          :lang="activeGuideLocale"
          :style="{ fontSize: `${fontScale}%` }"
          @click="handleArticleClick"
          v-html="guideHtml"
        />

        <button
          v-show="showBackToTop"
          type="button"
          class="guide-back-to-top"
          :title="t('user_guide_back_to_top')"
          @click="scrollToTop"
        >
          ↑ {{ t('user_guide_back_to_top') }}
        </button>
      </main>
    </div>
  </div>
</template>

<style>
*, *::before, *::after {
  box-sizing: border-box;
}
html, body, #app {
  margin: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  overflow: hidden;
  font-family: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  background-color: #f8fafc;
  color: #0f172a;
}

@media print {
  html, body, #app {
    height: auto !important;
    overflow: visible !important;
    background: #ffffff !important;
  }
}
</style>

<style scoped>
.guide-shell {
  display: flex;
  flex-direction: column;
  width: 100vw;
  height: 100vh;
  overflow: hidden;
  background: #f8fafc;
}

/* Toolbar */
.guide-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  height: 54px;
  padding: 0 1rem;
  background: #0f172a;
  color: #f8fafc;
  border-bottom: 1px solid #1e293b;
  flex-shrink: 0;
}

.toolbar-left {
  display: flex;
  align-items: center;
  gap: 0.65rem;
  min-width: 0;
}

.toolbar-title {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  font-weight: 600;
  font-size: 0.96rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.toolbar-search {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  flex: 1;
  max-width: 420px;
}

.search-input {
  width: 100%;
  height: 32px;
  padding: 0 0.7rem;
  border-radius: 6px;
  border: 1px solid #334155;
  background: #1e293b;
  color: #f8fafc;
  font-size: 0.875rem;
  outline: none;
  transition: border-color 0.15s ease, background-color 0.15s ease;
}

.search-input::placeholder {
  color: #94a3b8;
}

.search-input:focus {
  border-color: #38bdf8;
  background: #0f172a;
}

.search-counter {
  font-size: 0.78rem;
  color: #cbd5e1;
  white-space: nowrap;
}

.search-nav {
  display: flex;
  gap: 0.2rem;
}

.toolbar-actions {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-shrink: 0;
}

.guide-lang-switch {
  display: flex;
  align-items: center;
}

.toolbar-select {
  height: 32px;
  padding: 0 0.55rem;
  border-radius: 6px;
  border: 1px solid #334155;
  background: #1e293b;
  color: #f1f5f9;
  font-size: 0.82rem;
  font-weight: 500;
  cursor: pointer;
  outline: none;
  transition: background-color 0.15s ease, border-color 0.15s ease;
}

.toolbar-select:hover {
  background: #334155;
  border-color: #475569;
}

.toolbar-select:focus {
  border-color: #38bdf8;
}

.font-controls {
  display: flex;
  align-items: center;
  gap: 0.2rem;
}

.toolbar-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.35rem;
  height: 32px;
  padding: 0 0.7rem;
  border-radius: 6px;
  border: 1px solid #334155;
  background: #1e293b;
  color: #f1f5f9;
  font-size: 0.84rem;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition: background-color 0.15s ease, border-color 0.15s ease;
}

.toolbar-btn:hover:not(:disabled) {
  background: #334155;
  border-color: #475569;
}

.toolbar-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.toolbar-btn.icon-only {
  width: 34px;
  padding: 0;
  font-size: 1rem;
}

.toolbar-btn.compact {
  padding: 0 0.45rem;
  font-size: 0.8rem;
}

.toolbar-btn.font-pct {
  min-width: 46px;
  font-variant-numeric: tabular-nums;
}

.toolbar-btn.primary {
  background: #2563eb;
  border-color: #3b82f6;
  color: #ffffff;
}

.toolbar-btn.primary:hover {
  background: #1d4ed8;
}

/* Split Body */
.guide-body {
  display: flex;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

/* Left Sidebar TOC */
.guide-sidebar {
  width: 310px;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  background: #ffffff;
  border-right: 1px solid #e2e8f0;
  overflow: hidden;
}

.sidebar-header {
  padding: 0.85rem 1rem 0.6rem;
  font-size: 0.75rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: #64748b;
  border-bottom: 1px solid #f1f5f9;
}

.toc-list {
  flex: 1;
  overflow-y: auto;
  padding: 0.5rem 0.45rem 1.5rem;
  display: flex;
  flex-direction: column;
  gap: 0.1rem;
}

.toc-item {
  display: block;
  width: 100%;
  text-align: left;
  border: none;
  background: transparent;
  color: #334155;
  border-radius: 6px;
  cursor: pointer;
  line-height: 1.35;
  transition: background-color 0.12s ease, color 0.12s ease;
}

.toc-item:hover {
  background: #f1f5f9;
  color: #0f172a;
}

.toc-item.active {
  background: #eff6ff;
  color: #1d4ed8;
  font-weight: 600;
}

.toc-level-1 {
  padding: 0.45rem 0.65rem;
  margin-top: 0.35rem;
  font-size: 0.86rem;
  font-weight: 700;
  color: #0f172a;
}

.toc-level-2 {
  padding: 0.35rem 0.65rem 0.35rem 1.2rem;
  font-size: 0.82rem;
  font-weight: 500;
}

.toc-level-3 {
  padding: 0.28rem 0.65rem 0.28rem 1.85rem;
  font-size: 0.78rem;
  color: #475569;
}

/* Right Content Pane */
.guide-content-pane {
  flex: 1;
  min-width: 0;
  overflow-y: auto;
  padding: 1.75rem 2rem 4rem;
  position: relative;
  scroll-behavior: smooth;
}

.guide-lang-banner {
  max-width: 820px;
  margin: 0 auto 1.1rem;
  padding: 0.75rem 1rem;
  border-radius: 8px;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  color: #1e3a8a;
  font-size: 0.88rem;
}

.guide-article {
  max-width: 820px;
  margin: 0 auto;
  padding: 2.25rem 2.75rem;
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 12px;
  box-shadow: 0 1px 3px rgba(15, 23, 42, 0.05);
  line-height: 1.68;
  color: #1e293b;
}

/* Rendered Markdown Typography */
.guide-article :deep(h1) {
  font-size: 1.75em;
  line-height: 1.25;
  margin: 2rem 0 1rem;
  padding-bottom: 0.45rem;
  border-bottom: 2px solid #e2e8f0;
  color: #0f172a;
  scroll-margin-top: 1rem;
}

.guide-article :deep(h1:first-child) {
  margin-top: 0;
}

.guide-article :deep(h2) {
  font-size: 1.35em;
  line-height: 1.3;
  margin: 2rem 0 0.75rem;
  padding-bottom: 0.3rem;
  border-bottom: 1px solid #f1f5f9;
  color: #0f172a;
  scroll-margin-top: 1rem;
}

.guide-article :deep(h3) {
  font-size: 1.1em;
  line-height: 1.35;
  margin: 1.4rem 0 0.5rem;
  color: #1e293b;
  scroll-margin-top: 1rem;
}

.guide-article :deep(h4) {
  font-size: 1em;
  margin: 1.1rem 0 0.4rem;
  color: #334155;
  scroll-margin-top: 1rem;
}

.guide-article :deep(p) {
  margin: 0.65rem 0;
}

.guide-article :deep(ul),
.guide-article :deep(ol) {
  margin: 0.6rem 0 0.9rem;
  padding-left: 1.55rem;
}

.guide-article :deep(li) {
  margin: 0.3rem 0;
}

.guide-article :deep(hr) {
  border: none;
  border-top: 1px solid #e2e8f0;
  margin: 1.8rem 0;
}

.guide-article :deep(a) {
  color: #2563eb;
  text-decoration: underline;
  text-underline-offset: 2px;
}

.guide-article :deep(a:hover) {
  color: #1d4ed8;
}

.guide-article :deep(code) {
  font-family: 'Cascadia Code', 'Fira Code', Consolas, monospace;
  font-size: 0.88em;
  background: #f1f5f9;
  color: #0f172a;
  padding: 0.12rem 0.35rem;
  border-radius: 4px;
  border: 1px solid #e2e8f0;
}

.guide-article :deep(blockquote) {
  margin: 1rem 0;
  padding: 0.75rem 1rem;
  border-left: 4px solid #94a3b8;
  background: #f8fafc;
  color: #334155;
  border-radius: 0 6px 6px 0;
}

.guide-article :deep(.guide-callout) {
  margin: 1.25rem 0;
  padding: 0.9rem 1.15rem;
  border-radius: 8px;
  border-left: 4px solid #2563eb;
  background: #eff6ff;
  color: #1e3a8a;
}

.guide-article :deep(.guide-callout-tip) {
  border-left-color: #16a34a;
  background: #f0fdf4;
  color: #14532d;
}

.guide-article :deep(.guide-callout-warning),
.guide-article :deep(.guide-callout-caution) {
  border-left-color: #d97706;
  background: #fffbeb;
  color: #78350f;
}

.guide-article :deep(.guide-callout-title) {
  font-weight: 700;
  margin-bottom: 0.35rem;
}

.guide-article :deep(.guide-callout-body p:last-child) {
  margin-bottom: 0;
}

.guide-article :deep(mark.guide-search-hit) {
  background: #fef08a;
  color: #0f172a;
  padding: 0 1px;
  border-radius: 2px;
}

.guide-article :deep(mark.guide-search-hit-active) {
  background: #f97316;
  color: #ffffff;
  outline: 2px solid #fb923c;
}

/* Back to Top */
.guide-back-to-top {
  position: fixed;
  right: 1.75rem;
  bottom: 1.5rem;
  padding: 0.5rem 0.85rem;
  border-radius: 999px;
  border: 1px solid #cbd5e1;
  background: #0f172a;
  color: #f8fafc;
  font-size: 0.82rem;
  font-weight: 600;
  cursor: pointer;
  box-shadow: 0 4px 12px rgba(15, 23, 42, 0.2);
  transition: transform 0.15s ease, background-color 0.15s ease;
}

.guide-back-to-top:hover {
  background: #1e293b;
  transform: translateY(-1px);
}

@media (max-width: 860px) {
  .guide-sidebar {
    width: 240px;
  }
  .guide-content-pane {
    padding: 1rem 1rem 3rem;
  }
  .guide-article {
    padding: 1.4rem 1.35rem;
  }
}

/* Print / Save as PDF */
@media print {
  .guide-shell,
  .guide-body,
  .guide-content-pane {
    display: block !important;
    width: auto !important;
    height: auto !important;
    overflow: visible !important;
    padding: 0 !important;
    background: #ffffff !important;
  }

  .guide-toolbar,
  .guide-sidebar,
  .guide-lang-banner,
  .guide-back-to-top {
    display: none !important;
  }

  .guide-article {
    max-width: none !important;
    padding: 0 !important;
    border: none !important;
    box-shadow: none !important;
    font-size: 10.5pt !important;
    color: #000000 !important;
  }

  .guide-article :deep(h1),
  .guide-article :deep(h2),
  .guide-article :deep(h3) {
    break-after: avoid;
    page-break-after: avoid;
  }

  .guide-article :deep(h1:not(:first-child)) {
    break-before: page;
    page-break-before: always;
  }

  .guide-article :deep(.guide-callout),
  .guide-article :deep(blockquote) {
    break-inside: avoid;
    page-break-inside: avoid;
  }
}
</style>
