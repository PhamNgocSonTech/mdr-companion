<script setup lang="ts">
defineProps<{
  options: readonly { label: string; value: string }[];
  modelValue?: string;
  disabled?: boolean;
}>();
</script>

<template>
  <div
    class="inline-flex items-center p-0.5 rounded-xl border w-full"
    :class="disabled ? 'border-white/[.06] bg-slate-950/30' : 'border-white/[.10] bg-slate-900/60'"
  >
    <button
      v-for="opt in options"
      :key="opt.value"
      :disabled="disabled"
      class="flex-1 h-8 px-3 text-[12px] font-medium rounded-lg transition-colors"
      :class="[
        modelValue === opt.value && !disabled && 'bg-slate-800/80 text-emerald-300 shadow-sm',
        modelValue === opt.value && disabled && 'bg-slate-800/40 text-slate-400',
        modelValue !== opt.value && !disabled && 'text-slate-400 hover:text-slate-200',
        modelValue !== opt.value && disabled && 'text-slate-600',
      ]"
    >
      {{ opt.label }}
    </button>
  </div>
</template>
