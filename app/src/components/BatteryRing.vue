<script setup lang="ts">
import { computed } from "vue";

type Side = { percent: number; charging: boolean } | undefined | null;
const props = defineProps<{ value: Side; label?: string }>();

const SIZE = 80;
const R = 34;
const STROKE = 2.5;
const CIRCUM = 2 * Math.PI * R;

const pct = computed(() => Math.max(0, Math.min(100, props.value?.percent ?? 0)));
const show = computed(() => !!props.value && pct.value > 0);
const dash = computed(() => (pct.value / 100) * CIRCUM);
const charging = computed(() => !!props.value?.charging);
</script>

<template>
  <div class="flex flex-col items-center gap-3">
    <div class="relative flex items-center justify-center" :style="{ width: `${SIZE}px`, height: `${SIZE}px` }">
      <svg :width="SIZE" :height="SIZE" :viewBox="`-${SIZE / 2} -${SIZE / 2} ${SIZE} ${SIZE}`">
        <defs>
          <linearGradient id="br-arc" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="#059669" />
            <stop offset="100%" stop-color="#34d399" />
          </linearGradient>
        </defs>

        <!-- Track: always very subtle -->
        <circle
          :r="R"
          fill="none"
          stroke="rgba(148,163,184,0.08)"
          :stroke-width="STROKE"
        />

        <!-- Arc: emerald, thin, clean -->
        <circle
          v-if="show"
          :r="R"
          fill="none"
          stroke="url(#br-arc)"
          :stroke-width="STROKE"
          stroke-linecap="round"
          :stroke-dasharray="`${dash} ${CIRCUM}`"
          transform="rotate(-90)"
          style="transition: stroke-dasharray 320ms cubic-bezier(0.25, 1, 0.5, 1)"
        />
      </svg>

      <!-- Center content -->
      <div class="absolute inset-0 flex items-center justify-center pointer-events-none">
        <template v-if="show">
          <div v-if="charging" class="flex items-center gap-1 text-emerald-300">
            <svg width="11" height="16" viewBox="-2 0 9 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
              <path d="M 2 0 L -1 8 L 3 8 L 0 16" />
            </svg>
            <span class="text-[15px] font-semibold font-mono tracking-display text-slate-100 leading-none">{{ pct }}</span>
          </div>
          <div v-else class="flex items-baseline">
            <span class="text-[18px] font-medium font-mono tracking-display text-slate-100 leading-none">{{ pct }}</span>
            <span class="text-[9px] font-mono text-slate-500 ml-0.5">%</span>
          </div>
        </template>
        <template v-else>
          <span class="text-[14px] font-mono text-slate-700 leading-none">·</span>
        </template>
      </div>
    </div>

    <!-- Label -->
    <span class="text-[10.5px] text-slate-400 leading-none">{{ label }}</span>
  </div>
</template>
