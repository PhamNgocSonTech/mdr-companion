<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

type Side = { percent: number; charging: boolean };
type Battery = {
  deviceName: string;
  left: Side;
  right: Side;
  case: Side;
  ok: boolean;
};

const visible = ref(false);
const kind = ref<"connected" | "disconnected">("connected");
const data = ref<Battery | null>(null);
let hideTimer: number | undefined;
let unlistenConnect: UnlistenFn | null = null;
let unlistenDisconnect: UnlistenFn | null = null;

function show(k: "connected" | "disconnected", d: Battery | null) {
  kind.value = k;
  data.value = d;
  visible.value = true;
  if (hideTimer !== undefined) clearTimeout(hideTimer);
  const holdMs = k === "connected" ? 5000 : 3000;
  hideTimer = window.setTimeout(() => (visible.value = false), holdMs);
}

onMounted(async () => {
  unlistenConnect = await listen<Battery>("device:connected", (ev) => {
    show("connected", ev.payload);
  });
  unlistenDisconnect = await listen<Battery>("device:disconnected", (ev) => {
    show("disconnected", ev.payload);
  });
});

onUnmounted(() => {
  unlistenConnect?.();
  unlistenDisconnect?.();
  if (hideTimer !== undefined) clearTimeout(hideTimer);
});
</script>

<template>
  <Transition name="toast">
    <div
      v-if="visible"
      class="fixed left-4 right-4 top-4 z-40 rounded-xl border backdrop-blur px-4 py-3 shadow-xl"
      :class="kind === 'connected'
        ? 'border-emerald-900/60 bg-emerald-950/85 shadow-emerald-500/10'
        : 'border-slate-700/60 bg-slate-900/90'"
      @click="visible = false"
    >
      <div class="flex items-center gap-3">
        <div
          class="w-8 h-8 rounded-full flex items-center justify-center flex-shrink-0"
          :class="kind === 'connected' ? 'bg-emerald-500/15' : 'bg-slate-700/40'"
        >
          <svg v-if="kind === 'connected'" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="#34d399" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
            <path d="M 3 8 L 6.5 11.5 L 13 4" />
          </svg>
          <svg v-else width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="#94a3b8" stroke-width="1.6" stroke-linecap="round">
            <line x1="4" y1="4" x2="12" y2="12" />
            <line x1="12" y1="4" x2="4" y2="12" />
          </svg>
        </div>
        <div class="flex-1 min-w-0">
          <div class="text-[13px] font-semibold text-slate-100 leading-tight">
            {{ kind === "connected" ? data?.deviceName || "LinkBuds S" : (data?.deviceName || "LinkBuds S") }}
          </div>
          <div class="text-[11px] text-slate-400 mt-0.5 font-mono truncate">
            <template v-if="kind === 'connected' && data">
              Connected · L {{ data.left.percent }}% · R {{ data.right.percent }}% · Case {{ data.case.percent }}%
            </template>
            <template v-else>
              Disconnected
            </template>
          </div>
        </div>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.toast-enter-active {
  transition: transform 240ms cubic-bezier(0.19, 1, 0.22, 1), opacity 240ms cubic-bezier(0.19, 1, 0.22, 1);
}
.toast-leave-active {
  transition: transform 180ms cubic-bezier(0.55, 0, 0.68, 0), opacity 180ms cubic-bezier(0.55, 0, 0.68, 0);
}
.toast-enter-from, .toast-leave-to {
  transform: translateY(-16px);
  opacity: 0;
}
</style>
