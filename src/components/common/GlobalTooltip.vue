<script setup lang="ts">
import { ref, nextTick, onMounted, onBeforeUnmount } from 'vue';

const HOVER_DELAY_MS = 380;
const MARGIN = 8;
const GAP = 8;

const visible = ref(false);
const positioned = ref(false);
const text = ref('');
const posX = ref(0);
const posY = ref(0);
const tooltipEl = ref<HTMLElement | null>(null);

let activeTarget: HTMLElement | null = null;
let showTimer: ReturnType<typeof setTimeout> | null = null;

function clearTimer() {
  if (showTimer !== null) {
    clearTimeout(showTimer);
    showTimer = null;
  }
}

function hide() {
  clearTimer();
  visible.value = false;
  positioned.value = false;
  activeTarget = null;
}

function computePosition(target: HTMLElement) {
  const tip = tooltipEl.value;
  if (!tip) return;

  const rect = target.getBoundingClientRect();
  if (rect.width === 0 && rect.height === 0) {
    hide();
    return;
  }

  const tipW = tip.offsetWidth;
  const tipH = tip.offsetHeight;
  const vw = window.innerWidth;
  const vh = window.innerHeight;

  let x = rect.left + rect.width / 2 - tipW / 2;
  let y = rect.top - tipH - GAP;

  // Flip nach unten, wenn oben kein Platz ist
  if (y < MARGIN) {
    const belowY = rect.bottom + GAP;
    if (belowY + tipH <= vh - MARGIN) {
      y = belowY;
    } else {
      // Fallback: rechts oder links neben dem Element platzieren
      const rightX = rect.right + GAP;
      const leftX = rect.left - tipW - GAP;
      if (rightX + tipW <= vw - MARGIN) {
        x = rightX;
        y = rect.top + rect.height / 2 - tipH / 2;
      } else if (leftX >= MARGIN) {
        x = leftX;
        y = rect.top + rect.height / 2 - tipH / 2;
      } else {
        y = belowY;
      }
    }
  }

  // Sicher innerhalb des Viewports halten (8 px Sicherheitsabstand)
  x = Math.max(MARGIN, Math.min(x, Math.max(MARGIN, vw - tipW - MARGIN)));
  y = Math.max(MARGIN, Math.min(y, Math.max(MARGIN, vh - tipH - MARGIN)));

  posX.value = Math.round(x);
  posY.value = Math.round(y);
  positioned.value = true;
}

async function showFor(target: HTMLElement) {
  if (!document.contains(target)) {
    hide();
    return;
  }
  const content = target.getAttribute('data-tooltip')?.trim();
  if (!content) {
    hide();
    return;
  }
  text.value = content;
  positioned.value = false;
  visible.value = true;
  await nextTick();
  if (activeTarget === target && visible.value) {
    computePosition(target);
  }
}

function findTooltipTarget(el: EventTarget | null): HTMLElement | null {
  if (!(el instanceof Element)) return null;
  const found = el.closest('[data-tooltip]');
  if (!(found instanceof HTMLElement)) return null;
  const val = found.getAttribute('data-tooltip')?.trim();
  return val ? found : null;
}

function onPointerOver(e: PointerEvent) {
  const target = findTooltipTarget(e.target);
  if (!target) {
    if (activeTarget) hide();
    return;
  }
  if (target === activeTarget) return;

  clearTimer();
  visible.value = false;
  positioned.value = false;
  activeTarget = target;

  showTimer = setTimeout(() => {
    showTimer = null;
    if (activeTarget === target) {
      showFor(target);
    }
  }, HOVER_DELAY_MS);
}

function onPointerOut(e: PointerEvent) {
  if (!activeTarget) return;
  const related = e.relatedTarget;
  if (related instanceof Node && activeTarget.contains(related)) return;
  const nextTarget = findTooltipTarget(related);
  if (nextTarget === activeTarget) return;
  hide();
}

function onFocusIn(e: FocusEvent) {
  const target = findTooltipTarget(e.target);
  if (!target) return;
  clearTimer();
  activeTarget = target;
  showFor(target);
}

function onFocusOut() {
  if (activeTarget) hide();
}

function onKeyDown(e: KeyboardEvent) {
  if (e.key === 'Escape' && (visible.value || showTimer !== null)) {
    hide();
  }
}

onMounted(() => {
  document.addEventListener('pointerover', onPointerOver, { passive: true });
  document.addEventListener('pointerout', onPointerOut, { passive: true });
  document.addEventListener('focusin', onFocusIn, { passive: true });
  document.addEventListener('focusout', onFocusOut, { passive: true });
  document.addEventListener('pointerdown', hide, { capture: true, passive: true });
  document.addEventListener('scroll', hide, { capture: true, passive: true });
  window.addEventListener('wheel', hide, { passive: true });
  window.addEventListener('keydown', onKeyDown);
});

onBeforeUnmount(() => {
  clearTimer();
  document.removeEventListener('pointerover', onPointerOver);
  document.removeEventListener('pointerout', onPointerOut);
  document.removeEventListener('focusin', onFocusIn);
  document.removeEventListener('focusout', onFocusOut);
  document.removeEventListener('pointerdown', hide, { capture: true });
  document.removeEventListener('scroll', hide, { capture: true });
  window.removeEventListener('wheel', hide);
  window.removeEventListener('keydown', onKeyDown);
});
</script>

<template>
  <Teleport to="body">
    <div
      v-if="visible"
      ref="tooltipEl"
      role="tooltip"
      class="lg-global-tooltip"
      :class="{ 'is-positioned': positioned }"
      :style="{ transform: `translate3d(${posX}px, ${posY}px, 0)` }"
    >
      {{ text }}
    </div>
  </Teleport>
</template>

<style>
.lg-global-tooltip {
  position: fixed;
  top: 0;
  left: 0;
  z-index: 99999;
  max-width: 280px;
  padding: 6px 10px;
  border-radius: 6px;
  background: rgba(15, 23, 42, 0.96);
  color: #f8fafc;
  font-size: 0.76rem;
  font-weight: 500;
  line-height: 1.4;
  white-space: pre-line;
  word-wrap: break-word;
  box-shadow: 0 8px 20px rgba(15, 23, 42, 0.28);
  border: 1px solid rgba(148, 163, 184, 0.22);
  pointer-events: none;
  opacity: 0;
  transition: opacity 0.12s ease;
  will-change: transform, opacity;
}

.lg-global-tooltip.is-positioned {
  opacity: 1;
}
</style>
