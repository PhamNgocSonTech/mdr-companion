<script setup lang="ts">
defineProps<{
  label: string;
  tone?: "accent" | "neutral" | "muted";
  icon?: "battery" | "codec" | "anc";
}>();
</script>

<template>
  <div
    class="inline-flex items-center gap-1.5 h-7 px-2.5 rounded-full border text-[11px] font-medium font-mono tracking-tight"
    :class="{
      'border-emerald-900/50 bg-emerald-950/30 text-emerald-300': tone === 'accent',
      'border-white/[.10] bg-slate-900/60 text-slate-300': tone === 'neutral' || !tone,
      'border-white/[.06] bg-slate-900/40 text-slate-500': tone === 'muted',
    }"
  >
    <svg v-if="icon === 'battery'" width="11" height="11" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4">
      <rect x="1.5" y="4.5" width="11" height="7" rx="1.5" />
      <rect x="13" y="6.5" width="1.5" height="3" rx="0.5" fill="currentColor" />
    </svg>
    <svg v-else-if="icon === 'codec'" width="11" height="11" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
      <line x1="3" y1="8" x2="3" y2="10" />
      <line x1="6" y1="6" x2="6" y2="12" />
      <line x1="9" y1="4" x2="9" y2="14" />
      <line x1="12" y1="6" x2="12" y2="12" />
    </svg>
    <svg v-else-if="icon === 'anc'" width="11" height="11" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4">
      <circle cx="8" cy="8" r="3" />
      <path d="M 2 8 Q 2 2 8 2 M 14 8 Q 14 14 8 14" stroke-linecap="round" />
    </svg>
    <span>{{ label }}</span>
  </div>
</template>
