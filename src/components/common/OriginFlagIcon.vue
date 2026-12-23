<script setup lang="ts">
import { computed } from 'vue';

const props = defineProps<{
  code?: string | null;
  title?: string;
}>();

const normalized = computed(() => (props.code || '').trim().toUpperCase());

const starAngles = Array.from({ length: 12 }, (_, i) => (i * 30 - 90) * (Math.PI / 180));
const euStars = starAngles.map(a => ({
  cx: (10 + Math.cos(a) * 4.4).toFixed(2),
  cy: (7 + Math.sin(a) * 4.4).toFixed(2),
}));
</script>

<template>
  <span
    class="origin-flag-wrap"
    :title="title || (normalized ? normalized : undefined)"
    role="img"
    :aria-label="title || normalized || 'Origin'"
  >
    <!-- EU-Flagge (z. B. Mistral AI) -->
    <svg
      v-if="normalized === 'EU'"
      viewBox="0 0 20 14"
      width="18"
      height="13"
      class="origin-flag-svg"
      aria-hidden="true"
    >
      <rect width="20" height="14" rx="2" fill="#003399" />
      <circle
        v-for="(s, idx) in euStars"
        :key="idx"
        :cx="s.cx"
        :cy="s.cy"
        r="0.72"
        fill="#FFCC00"
      />
    </svg>

    <!-- US-Flagge (z. B. Google Gemma, Microsoft Phi, Meta Llama) -->
    <svg
      v-else-if="normalized === 'US'"
      viewBox="0 0 20 14"
      width="18"
      height="13"
      class="origin-flag-svg"
      aria-hidden="true"
    >
      <rect width="20" height="14" rx="2" fill="#FFFFFF" />
      <g fill="#B22234">
        <rect y="0" width="20" height="2" />
        <rect y="4" width="20" height="2" />
        <rect y="8" width="20" height="2" />
        <rect y="12" width="20" height="2" />
      </g>
      <rect width="9" height="8" fill="#3C3B6E" />
      <g fill="#FFFFFF">
        <circle cx="2" cy="2" r="0.6" />
        <circle cx="4.5" cy="2" r="0.6" />
        <circle cx="7" cy="2" r="0.6" />
        <circle cx="3.25" cy="4" r="0.6" />
        <circle cx="5.75" cy="4" r="0.6" />
        <circle cx="2" cy="6" r="0.6" />
        <circle cx="4.5" cy="6" r="0.6" />
        <circle cx="7" cy="6" r="0.6" />
      </g>
    </svg>

    <!-- CN-Flagge (Hinweis bei manuell eingegebenen Custom-Tags) -->
    <svg
      v-else-if="normalized === 'CN'"
      viewBox="0 0 20 14"
      width="18"
      height="13"
      class="origin-flag-svg"
      aria-hidden="true"
    >
      <rect width="20" height="14" rx="2" fill="#DE2910" />
      <circle cx="4.2" cy="4.2" r="1.7" fill="#FFDE00" />
      <circle cx="7.4" cy="2.3" r="0.55" fill="#FFDE00" />
      <circle cx="8.6" cy="3.8" r="0.55" fill="#FFDE00" />
      <circle cx="8.5" cy="5.7" r="0.55" fill="#FFDE00" />
      <circle cx="7.2" cy="7.0" r="0.55" fill="#FFDE00" />
    </svg>

    <!-- Fallback für unbekannte Custom-Anbieter -->
    <span v-else class="origin-flag-fallback" aria-hidden="true">🌐</span>
  </span>
</template>

<style scoped>
.origin-flag-wrap {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  line-height: 0;
  flex-shrink: 0;
}

.origin-flag-svg {
  border-radius: 2px;
  box-shadow: 0 0 0 1px rgba(15, 23, 42, 0.14);
  display: block;
}

.origin-flag-fallback {
  font-size: 13px;
  line-height: 1;
}
</style>
