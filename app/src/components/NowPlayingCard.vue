<script setup lang="ts">
import { computed, ref, watch } from "vue";

type NowPlaying = {
  title: string | null;
  album: string | null;
  artist: string | null;
} | null | undefined;

const props = defineProps<{ value: NowPlaying }>();

const hasAny = computed(() => {
  const n = props.value;
  return !!n && !!(n.title || n.artist);
});

// Flash accent ring briefly when the title changes.
const flashKey = ref(0);
watch(() => props.value?.title, (now, prev) => {
  if (now && now !== prev) flashKey.value++;
});
</script>

<template>
  <section class="mt-3 rounded-2xl surface border hairline-dim p-4 relative overflow-hidden">
    <!-- Sweep highlight flash on track change -->
    <div
      v-if="flashKey"
      :key="flashKey"
      class="absolute inset-0 pointer-events-none np-flash"
    ></div>

    <div class="flex items-center justify-between mb-3">
      <h2 class="text-[13px] font-semibold text-slate-200 tracking-tight">Now Playing</h2>
      <span v-if="hasAny" class="flex items-center gap-1.5 text-[10px] font-mono tracking-[0.12em] text-emerald-400">
        <span class="w-1.5 h-1.5 rounded-full bg-emerald-400"></span>
        LIVE
      </span>
      <span v-else class="text-[10px] font-mono tracking-[0.12em] text-slate-600">—</span>
    </div>

    <div v-if="hasAny" class="flex items-center gap-3">
      <!-- Album art placeholder (no album art from MDR; show stylized disc) -->
      <div class="w-14 h-14 rounded-xl bg-gradient-to-br from-slate-800 to-slate-950 border hairline flex items-center justify-center flex-shrink-0 relative overflow-hidden">
        <!-- Vinyl grooves -->
        <svg width="56" height="56" viewBox="-28 -28 56 56" class="absolute inset-0 opacity-50">
          <circle r="22" fill="none" stroke="rgba(148,163,184,0.10)"/>
          <circle r="18" fill="none" stroke="rgba(148,163,184,0.10)"/>
          <circle r="14" fill="none" stroke="rgba(148,163,184,0.10)"/>
          <circle r="10" fill="none" stroke="rgba(148,163,184,0.10)"/>
          <circle r="4" fill="#10b981" fill-opacity="0.6"/>
        </svg>
        <svg width="18" height="18" viewBox="0 0 16 16" fill="none" stroke="#34d399" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" class="relative">
          <path d="M 4 12 L 4 4 L 12 2 L 12 10"/>
          <circle cx="3" cy="12" r="1.5" fill="#34d399"/>
          <circle cx="11" cy="10" r="1.5" fill="#34d399"/>
        </svg>
      </div>

      <div class="flex-1 min-w-0">
        <div class="text-[13.5px] font-semibold text-slate-100 truncate leading-tight">
          {{ value?.title || "Unknown track" }}
        </div>
        <div class="text-[11.5px] text-slate-400 truncate mt-0.5">
          {{ value?.artist || "—" }}
        </div>
        <div v-if="value?.album" class="text-[10.5px] font-mono text-slate-600 truncate mt-0.5">
          {{ value.album }}
        </div>
      </div>
    </div>

    <div v-else class="flex items-center gap-3">
      <div class="w-14 h-14 rounded-xl bg-slate-900/40 border hairline-dim flex items-center justify-center flex-shrink-0">
        <svg width="20" height="20" viewBox="0 0 16 16" fill="none" stroke="#475569" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
          <path d="M 4 12 L 4 4 L 12 2 L 12 10"/>
          <circle cx="3" cy="12" r="1.5"/>
          <circle cx="11" cy="10" r="1.5"/>
        </svg>
      </div>
      <div class="flex-1 min-w-0">
        <div class="text-[12.5px] text-slate-500">Nothing playing</div>
        <div class="text-[10.5px] font-mono text-slate-700 mt-0.5">
          Start audio on any app to show metadata
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
@keyframes npFlash {
  0% { background: radial-gradient(ellipse at 10% 50%, rgba(16,185,129,0), transparent 60%); }
  30% { background: radial-gradient(ellipse at 50% 50%, rgba(16,185,129,0.14), transparent 60%); }
  100% { background: radial-gradient(ellipse at 90% 50%, rgba(16,185,129,0), transparent 60%); }
}
.np-flash {
  animation: npFlash 1200ms cubic-bezier(0.25, 1, 0.5, 1) forwards;
}
</style>
