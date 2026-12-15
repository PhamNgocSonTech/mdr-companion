<script setup lang="ts">
import { computed } from "vue";

type Side = { percent: number; charging: boolean } | undefined | null;
const props = defineProps<{ value: Side; label?: string }>();

const SIZE = 84;
const R = 32;
const STROKE = 5;
const CIRCUM = 2 * Math.PI * R;

const pct = computed(() => Math.max(0, Math.min(100, props.value?.percent ?? 0)));
const show = computed(() => !!props.value && pct.value > 0);
const dash = computed(() => (pct.value / 100) * CIRCUM);
const charging = computed(() => !!props.value?.charging);

// Color by level for subtle status: emerald-full → amber-20 → rose-10
const toneGrad = computed(() => {
  if (charging.value) return "url(#arcHi)";
  if (pct.value <= 10) return "url(#arcLow)";
  if (pct.value <= 20) return "url(#arcWarn)";
  return "url(#arcGood)";
});
</script>

<template>
  <div class="flex flex-col items-center gap-2">
    <div class="relative flex items-center justify-center" :style="{ width: `${SIZE}px`, height: `${SIZE}px` }">
      <!-- Outer soft well — gives the ring a 'carved into card' feel -->
      <div
        class="absolute inset-0 rounded-full"
        :style="{
          background: 'radial-gradient(ellipse at 30% 30%, rgba(203,213,225,0.03), transparent 70%)',
          boxShadow: 'inset 0 1px 2px rgba(0,0,0,0.4)',
        }"
      ></div>

      <svg :width="SIZE" :height="SIZE" :viewBox="`-${SIZE / 2} -${SIZE / 2} ${SIZE} ${SIZE}`">
        <defs>
          <linearGradient id="arcGood" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="#059669" />
            <stop offset="100%" stop-color="#34d399" />
          </linearGradient>
          <linearGradient id="arcHi" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="#10b981" />
            <stop offset="100%" stop-color="#86efac" />
          </linearGradient>
          <linearGradient id="arcWarn" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="#b45309" />
            <stop offset="100%" stop-color="#fbbf24" />
          </linearGradient>
          <linearGradient id="arcLow" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="#9f1239" />
            <stop offset="100%" stop-color="#fb7185" />
          </linearGradient>
          <filter id="ringGlow" x="-50%" y="-50%" width="200%" height="200%">
            <feGaussianBlur stdDeviation="2" />
            <feMerge>
              <feMergeNode />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
        </defs>

        <!-- Track -->
        <circle
          :r="R"
          fill="none"
          stroke="rgba(148,163,184,0.10)"
          :stroke-width="STROKE"
        />

        <!-- Arc — ONLY rendered when there is a value. No linecap dot artifact. -->
        <g v-if="show" :filter="pct > 15 ? 'url(#ringGlow)' : undefined">
          <circle
            :r="R"
            fill="none"
            :stroke="toneGrad"
            :stroke-width="STROKE"
            stroke-linecap="round"
            :stroke-dasharray="`${dash} ${CIRCUM}`"
            transform="rotate(-90)"
            style="transition: stroke-dasharray 320ms cubic-bezier(0.25, 1, 0.5, 1)"
          />
        </g>
      </svg>

      <!-- Center content -->
      <div class="absolute inset-0 flex flex-col items-center justify-center pointer-events-none">
        <template v-if="show">
          <div class="flex items-baseline gap-0.5">
            <span class="text-[26px] font-semibold font-mono tracking-display text-slate-50 leading-none">
              {{ pct }}
            </span>
            <span class="text-[11px] font-mono text-slate-500 leading-none mb-0.5">%</span>
          </div>
          <div v-if="charging" class="mt-1 flex items-center gap-0.5 text-emerald-300">
            <svg width="7" height="10" viewBox="-2 0 7 12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
              <path d="M 1 0 L -1 7 L 2 7 L 0 12" />
            </svg>
            <span class="text-[8px] font-mono tracking-[0.1em] uppercase leading-none">chg</span>
          </div>
        </template>
        <template v-else>
          <!-- Empty state: subtle dot pattern, no lonely dash -->
          <svg width="18" height="4" viewBox="0 0 18 4" class="text-slate-600">
            <circle cx="2" cy="2" r="1.3" fill="currentColor" />
            <circle cx="9" cy="2" r="1.3" fill="currentColor" />
            <circle cx="16" cy="2" r="1.3" fill="currentColor" />
          </svg>
        </template>
      </div>
    </div>

    <!-- Label -->
    <span class="text-[10px] font-mono tracking-[0.18em] uppercase"
          :class="show ? 'text-slate-400' : 'text-slate-600'">
      {{ label }}
    </span>
  </div>
</template>
