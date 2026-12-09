<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { LINEAGE_BRANCH_COLOR_PALETTE } from '../../domain/lineage/branchHierarchy';

const props = withDefaults(
  defineProps<{
    modelValue: string;
    size?: 'sm' | 'md';
  }>(),
  {
    size: 'md',
  }
);

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void;
}>();

const { t } = useI18n();

const normalizedColor = computed(() => (props.modelValue || '').trim().toLowerCase());

const paletteLowerSet = new Set(LINEAGE_BRANCH_COLOR_PALETTE.map(c => c.toLowerCase()));

const isCustomColorActive = computed(() => {
  const col = normalizedColor.value;
  return /^#[0-9a-f]{6}$/.test(col) && !paletteLowerSet.has(col);
});

const nativeInputValue = computed(() => {
  const col = normalizedColor.value;
  return /^#[0-9a-f]{6}$/.test(col) ? col : '#1d4ed8';
});

function toggleSwatch(swatch: string) {
  const next = normalizedColor.value === swatch.toLowerCase() ? '' : swatch;
  emit('update:modelValue', next);
}

function handleCustomInput(event: Event) {
  const target = event.target as HTMLInputElement | null;
  if (!target) return;
  emit('update:modelValue', target.value.trim().toLowerCase());
}

function clearColor() {
  emit('update:modelValue', '');
}
</script>

<template>
  <div class="branch-color-picker" :class="`size-${size}`">
    <button
      v-for="swatch in LINEAGE_BRANCH_COLOR_PALETTE"
      :key="swatch"
      type="button"
      class="branch-picker-swatch"
      :class="{ active: normalizedColor === swatch.toLowerCase() }"
      :style="{ backgroundColor: swatch }"
      :title="swatch"
      :aria-label="swatch"
      :aria-pressed="normalizedColor === swatch.toLowerCase()"
      @click="toggleSwatch(swatch)"
    ></button>

    <label
      class="branch-picker-custom"
      :class="{ active: isCustomColorActive }"
      :style="isCustomColorActive ? { background: normalizedColor } : undefined"
      :title="
        isCustomColorActive
          ? `${t('lineage_branch_color_custom_tt')} (${normalizedColor})`
          : t('lineage_branch_color_custom_tt')
      "
    >
      <span class="branch-picker-custom-icon" aria-hidden="true">+</span>
      <input
        type="color"
        class="branch-picker-native-input"
        :value="nativeInputValue"
        :aria-label="t('lineage_branch_color_custom_tt')"
        @input="handleCustomInput"
        @change="handleCustomInput"
      />
    </label>

    <button
      v-if="normalizedColor"
      type="button"
      class="branch-picker-clear"
      :title="t('lineage_branch_color_clear')"
      :aria-label="t('lineage_branch_color_clear')"
      @click="clearColor"
    >
      ✕
    </button>
  </div>
</template>

<style scoped>
.branch-color-picker {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  padding-top: 2px;
}

.branch-picker-swatch {
  width: 16px;
  height: 16px;
  border-radius: 50%;
  border: 2px solid transparent;
  padding: 0;
  cursor: pointer;
  flex-shrink: 0;
  transition: transform 0.1s ease, border-color 0.1s ease, box-shadow 0.1s ease;
}

.size-sm .branch-picker-swatch {
  width: 15px;
  height: 15px;
}

.branch-picker-swatch:hover {
  transform: scale(1.1);
}

.branch-picker-swatch.active {
  border-color: #0f172a;
  box-shadow: 0 0 0 1px #ffffff inset;
  transform: scale(1.14);
}

.branch-picker-custom {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 17px;
  height: 17px;
  border-radius: 50%;
  border: 1.5px dashed #64748b;
  background: conic-gradient(
    from 0deg,
    #ef4444,
    #f59e0b,
    #10b981,
    #3b82f6,
    #8b5cf6,
    #ec4899,
    #ef4444
  );
  cursor: pointer;
  flex-shrink: 0;
  transition: transform 0.1s ease, border-color 0.1s ease, box-shadow 0.1s ease;
}

.size-sm .branch-picker-custom {
  width: 16px;
  height: 16px;
}

.branch-picker-custom:hover {
  transform: scale(1.1);
  border-color: #0f172a;
}

.branch-picker-custom.active {
  border: 2px solid #0f172a;
  box-shadow: 0 0 0 1px #ffffff inset;
  transform: scale(1.14);
}

.branch-picker-custom-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 11px;
  height: 11px;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.88);
  color: #0f172a;
  font-size: 0.68rem;
  font-weight: 800;
  line-height: 1;
  pointer-events: none;
}

.branch-picker-custom.active .branch-picker-custom-icon {
  opacity: 0;
}

.branch-picker-native-input {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  opacity: 0;
  cursor: pointer;
  padding: 0;
  border: none;
}

.branch-picker-clear {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  border: 1px solid #cbd5e1;
  background: #f8fafc;
  color: #475569;
  font-size: 0.62rem;
  font-weight: 700;
  line-height: 1;
  padding: 0;
  cursor: pointer;
  flex-shrink: 0;
}

.branch-picker-clear:hover {
  background: #fee2e2;
  border-color: #fca5a5;
  color: #b91c1c;
}
</style>
