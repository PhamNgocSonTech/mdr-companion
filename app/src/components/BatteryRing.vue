<script setup lang="ts">
import { computed } from "vue";

type Side = { percent: number; charging: boolean } | undefined | null;
const props = defineProps<{ value: Side }>();

const CIRCUM = 2 * Math.PI * 28; // r = 28
const dash = computed(() => {
  const pct = Math.max(0, Math.min(100, props.value?.percent ?? 0));
  return (pct / 100) * CIRCUM;
});
const stroke = computed(() => (props.value?.charging ? "url(#arcGradHi)" : "url(#arcGrad)"));
const show = computed(() => props.value && props.value.percent > 0);
</script>

<template>
  <div class="relative w-[72px] h-[72px] flex items-center justify-center">
    <svg width="72" height="72" viewBox="-36 -36 72 72">
      <defs>
        <linearGradient id="arcGrad" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stop-color="#059669" />
          <stop offset="100%" stop-color="#34d399" />
        </linearGradient>
        <linearGradient id="arcGradHi" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stop-color="#10b981" />
          <stop offset="100%" stop-color="#6ee7b7" />
        </linearGradient>
        <filter id="ringGlow" x="-50%" y="-50%" width="200%" height="200%">
          <feGaussianBlur stdDeviation="2.2" />
          <feMerge>
            <feMergeNode />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>
      </defs>
      <circle r="28" fill="none" stroke="#1e293b" stroke-width="4.5" />
      <g :filter="show ? 'url(#ringGlow)' : undefined">
        <circle
          r="28"
          fill="none"
          :stroke="stroke"
          stroke-width="4.5"
          stroke-linecap="round"
          :stroke-dasharray="`${dash} ${CIRCUM}`"
          transform="rotate(-90)"
          style="transition: stroke-dasharray 320ms cubic-bezier(0.25, 1, 0.5, 1)"
        />
      </g>
    </svg>
    <div class="absolute inset-0 flex flex-col items-center justify-center">
      <span class="text-[22px] font-semibold font-mono tracking-display text-slate-100 leading-none">
        {{ show ? value?.percent : "—" }}
      </span>
      <span v-if="show" class="text-[9px] font-mono text-slate-500 mt-0.5">
        <template v-if="value?.charging">
          <svg class="inline" width="7" height="10" viewBox="-2 0 7 12" fill="none" stroke="#6ee7b7" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
            <path d="M 1 0 L -1 7 L 2 7 L 0 12" />
          </svg>
        </template>
        <template v-else>%</template>
      </span>
    </div>
  </div>
</template>
