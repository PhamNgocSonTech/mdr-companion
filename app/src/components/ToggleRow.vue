<script setup lang="ts">
defineProps<{
  modelValue?: boolean;
  disabled?: boolean;
}>();
</script>

<template>
  <button
    :disabled="disabled"
    class="inline-flex items-center h-6 w-11 rounded-full p-0.5 transition-colors"
    :class="[
      modelValue && !disabled && 'bg-accent',
      modelValue && disabled && 'bg-accent/30',
      !modelValue && !disabled && 'bg-slate-700',
      !modelValue && disabled && 'bg-slate-800/60 border border-white/[.06]',
    ]"
  >
    <span
      class="w-5 h-5 rounded-full bg-white shadow transition-transform"
      :class="[modelValue && 'translate-x-5', disabled && 'bg-slate-500']"
      style="transition: transform 160ms cubic-bezier(0.25, 1, 0.5, 1)"
    ></span>
  </button>
</template>
