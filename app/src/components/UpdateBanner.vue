<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

type UpdateInfo = {
  available: boolean;
  version: string | null;
  notes: string | null;
};

const info = ref<UpdateInfo | null>(null);
const installing = ref(false);
const dismissed = ref(false);
let unlisten: UnlistenFn | null = null;

const visible = computed(() => info.value?.available === true && !dismissed.value);

async function install() {
  installing.value = true;
  try {
    await invoke("install_update_and_restart");
    // App restarts; code after this never runs.
  } catch (e) {
    installing.value = false;
    alert(`Update failed: ${e}`);
  }
}

onMounted(async () => {
  // Opportunistic check on open (background task also checks every 4h).
  invoke<UpdateInfo>("check_for_update").then((r) => {
    if (r.available) info.value = r;
  });
  unlisten = await listen<UpdateInfo>("update:available", (ev) => {
    info.value = ev.payload;
    dismissed.value = false;
  });
});

onUnmounted(() => {
  unlisten?.();
});
</script>

<template>
  <Transition name="banner">
    <div
      v-if="visible"
      class="fixed left-4 right-4 bottom-4 z-50 rounded-xl border border-emerald-900/60 bg-emerald-950/80 backdrop-blur px-4 py-3 shadow-lg shadow-emerald-500/10"
    >
      <div class="flex items-center gap-3">
        <div class="w-7 h-7 rounded-full bg-emerald-500/15 flex items-center justify-center flex-shrink-0">
          <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="#34d399" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
            <path d="M 8 2 L 8 11 M 4 7 L 8 11 L 12 7" />
          </svg>
        </div>
        <div class="flex-1 min-w-0">
          <div class="text-[12.5px] font-medium text-slate-100">
            Update {{ info?.version ? `v${info.version}` : "" }} available
          </div>
          <div class="text-[11px] text-slate-400 truncate">
            Click install to download and restart.
          </div>
        </div>
        <div class="flex items-center gap-1 flex-shrink-0">
          <button
            @click="dismissed = true"
            class="h-8 px-2 text-[11px] text-slate-400 hover:text-slate-200 rounded"
            :disabled="installing"
          >
            Later
          </button>
          <button
            @click="install"
            :disabled="installing"
            class="h-8 px-3 text-[11.5px] font-medium rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white disabled:opacity-60"
          >
            {{ installing ? "Installing…" : "Install" }}
          </button>
        </div>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.banner-enter-active {
  transition: transform 240ms cubic-bezier(0.19, 1, 0.22, 1), opacity 240ms cubic-bezier(0.19, 1, 0.22, 1);
}
.banner-leave-active {
  transition: transform 180ms cubic-bezier(0.55, 0, 0.68, 0), opacity 180ms cubic-bezier(0.55, 0, 0.68, 0);
}
.banner-enter-from, .banner-leave-to {
  transform: translateY(20px);
  opacity: 0;
}
</style>
