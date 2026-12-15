<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import BatteryRing from "./components/BatteryRing.vue";
import HeroIllustration from "./components/HeroIllustration.vue";
import StatusPill from "./components/StatusPill.vue";
import SegmentedControl from "./components/SegmentedControl.vue";
import ToggleRow from "./components/ToggleRow.vue";
import SoonBadge from "./components/SoonBadge.vue";
import UpdateBanner from "./components/UpdateBanner.vue";
import ConnectToast from "./components/ConnectToast.vue";
import NowPlayingCard from "./components/NowPlayingCard.vue";

type Side = { percent: number; charging: boolean };
type NowPlaying = {
  title: string | null;
  album: string | null;
  artist: string | null;
};

type Battery = {
  deviceName: string;
  left: Side;
  right: Side;
  case: Side;
  ok: boolean;
  error: string | null;
  nowPlaying: NowPlaying | null;
};

const battery = ref<Battery | null>(null);
const refreshing = ref(false);
const lastUpdate = ref<Date | null>(null);
let unlisten: UnlistenFn | null = null;

const connected = computed(() => battery.value?.ok === true);

const lowest = computed(() => {
  if (!battery.value?.ok) return null;
  return Math.min(
    battery.value.left.percent,
    battery.value.right.percent,
    battery.value.case.percent,
  );
});

async function refresh() {
  refreshing.value = true;
  try {
    battery.value = await invoke<Battery>("refresh_battery");
    if (battery.value.ok) lastUpdate.value = new Date();
  } finally {
    refreshing.value = false;
  }
}

async function hide() {
  await invoke("hide_to_tray");
}

const nowTick = ref(0);
let tickHandle: number | undefined;

const updatedAgo = computed(() => {
  void nowTick.value;
  if (!lastUpdate.value) return "—";
  const s = Math.floor((Date.now() - lastUpdate.value.getTime()) / 1000);
  if (s < 5) return "just now";
  if (s < 60) return `${s}s ago`;
  return `${Math.floor(s / 60)}m ago`;
});

onMounted(async () => {
  const cached = await invoke<Battery>("get_battery");
  if (cached.ok) {
    battery.value = cached;
    lastUpdate.value = new Date();
  } else {
    // First open — trigger immediate refresh instead of showing stale "not read yet".
    refresh();
  }
  unlisten = await listen<Battery>("battery:updated", (ev) => {
    battery.value = ev.payload;
    if (ev.payload.ok) lastUpdate.value = new Date();
  });
  tickHandle = window.setInterval(() => nowTick.value++, 1000);
});

onUnmounted(() => {
  unlisten?.();
  if (tickHandle !== undefined) clearInterval(tickHandle);
});
</script>

<template>
  <div class="w-full h-full flex flex-col select-none overflow-hidden relative">
    <UpdateBanner />
    <ConnectToast />
    <!-- Window chrome (draggable, mostly empty — device name is the real heading below) -->
    <header
      class="flex items-center justify-end h-9 pr-1 flex-shrink-0"
      data-tauri-drag-region
    >
      <div class="flex items-center">
        <button
          class="w-8 h-8 flex items-center justify-center text-slate-400 hover:text-slate-200 hover:bg-white/5 rounded-md transition-colors"
          :disabled="refreshing"
          @click="refresh"
          title="Refresh battery"
        >
          <svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" :class="refreshing && 'animate-spin'">
            <path d="M14 8a6 6 0 1 1-1.76-4.24M14 2v4h-4" />
          </svg>
        </button>
        <button
          class="w-8 h-8 flex items-center justify-center text-slate-400 hover:text-slate-200 hover:bg-white/5 rounded-md transition-colors"
          @click="hide"
          title="Hide to tray"
        >
          <svg width="12" height="12" viewBox="0 0 16 16" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
            <line x1="3" y1="8" x2="13" y2="8" />
          </svg>
        </button>
      </div>
    </header>

    <!-- Scrollable body -->
    <div class="flex-1 overflow-y-auto px-5 pb-5">
      <!-- HERO -->
      <HeroIllustration :connected="connected" />

      <!-- Device identity (branches on connection state) -->
      <div class="flex flex-col items-center mt-1">
        <template v-if="connected">
          <h1 class="text-[22px] font-semibold tracking-display text-slate-50 leading-none">
            {{ battery?.deviceName || "LinkBuds S" }}
          </h1>
          <div class="mt-2 text-[11px] font-mono text-slate-500 leading-none">
            WF-LS900N
            <span class="text-slate-700 mx-1.5">·</span>
            MDR v2
            <span class="text-slate-700 mx-1.5">·</span>
            updated {{ updatedAgo }}
          </div>
        </template>
        <template v-else>
          <h1 class="text-[17px] font-medium tracking-tight text-slate-400 leading-none">
            {{ refreshing ? "Reading device…" : "No device connected" }}
          </h1>
          <div class="mt-2 text-[11px] font-mono text-slate-600 text-center leading-snug max-w-[300px]">
            {{ refreshing
                ? "Scanning paired Bluetooth…"
                : "Put LinkBuds S in your ears, then click refresh." }}
          </div>
        </template>
      </div>

      <!-- Status pills (only when connected — otherwise feels fake) -->
      <div v-if="connected" class="flex items-center justify-center gap-2 mt-4">
        <StatusPill
          :label="lowest !== null ? `${lowest}%` : '—'"
          icon="battery"
          :tone="lowest !== null && lowest < 20 ? 'muted' : 'accent'"
        />
        <StatusPill label="AAC" icon="codec" tone="neutral" />
        <StatusPill label="ANC Off" icon="anc" tone="muted" />
      </div>
      <div v-else class="flex items-center justify-center mt-4">
        <button
          @click="refresh"
          :disabled="refreshing"
          class="h-9 px-5 rounded-full border border-emerald-900/50 bg-emerald-950/30 text-emerald-300 text-[12.5px] font-medium hover:bg-emerald-950/50 hover:border-emerald-800/60 disabled:opacity-50 transition-colors"
        >
          {{ refreshing ? "Connecting…" : "Connect now" }}
        </button>
      </div>

      <!-- Now Playing (unique to mdr-companion — from PLAY_NTFY_TRACK_INFO) -->
      <NowPlayingCard v-if="connected" :value="battery?.nowPlaying" />

      <!-- Battery card -->
      <section class="mt-3 rounded-2xl surface border hairline-dim p-5">
        <h2 class="text-[13px] font-semibold text-slate-200 tracking-tight mb-4">Battery</h2>
        <div class="flex items-start justify-around">
          <div class="flex flex-col items-center gap-2.5">
            <BatteryRing :value="battery?.left" />
            <span class="text-[10px] font-mono tracking-[0.14em] text-slate-500">LEFT</span>
          </div>
          <div class="flex flex-col items-center gap-2.5">
            <BatteryRing :value="battery?.right" />
            <span class="text-[10px] font-mono tracking-[0.14em] text-slate-500">RIGHT</span>
          </div>
          <div class="flex flex-col items-center gap-2.5">
            <BatteryRing :value="battery?.case" />
            <span class="text-[10px] font-mono tracking-[0.14em] text-slate-500">CASE</span>
          </div>
        </div>
      </section>

      <!-- Noise Cancelling (SOON) -->
      <section class="mt-3 rounded-2xl surface border hairline-dim p-4">
        <div class="flex items-center justify-between mb-3">
          <h2 class="text-[13px] font-semibold text-slate-200 tracking-tight">Noise Cancelling</h2>
          <SoonBadge />
        </div>
        <SegmentedControl
          :options="[
            { label: 'Noise Cancel', value: 'nc' },
            { label: 'Ambient', value: 'amb' },
            { label: 'Off', value: 'off' },
          ]"
          model-value="off"
          disabled
        />
      </section>

      <!-- Adaptive Sound (SOON) -->
      <section class="mt-3 rounded-2xl surface border hairline-dim p-4 flex items-center justify-between">
        <div class="flex flex-col gap-0.5">
          <div class="flex items-center gap-2">
            <h2 class="text-[13px] font-semibold text-slate-200 tracking-tight">Adaptive Sound</h2>
            <SoonBadge />
          </div>
          <p class="text-[11px] text-slate-500">Switches ANC by activity</p>
        </div>
        <ToggleRow :model-value="false" disabled />
      </section>

      <!-- LDAC (SOON) -->
      <section class="mt-3 rounded-2xl surface border hairline-dim p-4 flex items-center justify-between">
        <div class="flex flex-col gap-0.5">
          <div class="flex items-center gap-2">
            <h2 class="text-[13px] font-semibold text-slate-200 tracking-tight">LDAC</h2>
            <SoonBadge />
          </div>
          <p class="text-[11px] text-slate-500">High-resolution Bluetooth codec</p>
        </div>
        <ToggleRow :model-value="false" disabled />
      </section>

      <!-- Footer meta -->
      <div class="mt-4 text-center">
        <span class="text-[10px] font-mono text-slate-700 tracking-wider">
          v0.0.5-beta
        </span>
      </div>
    </div>
  </div>
</template>
