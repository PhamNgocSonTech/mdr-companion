<script setup lang="ts">
defineProps<{ side: "left" | "right" }>();
</script>

<template>
  <svg width="52" height="52" viewBox="-26 -26 52 52">
    <defs>
      <linearGradient id="budGrad" x1="0%" y1="0%" x2="0%" y2="100%">
        <stop offset="0%" stop-color="#1e293b" />
        <stop offset="100%" stop-color="#0f172a" />
      </linearGradient>
      <linearGradient id="tipGrad" x1="0%" y1="0%" x2="0%" y2="100%">
        <stop offset="0%" stop-color="#334155" />
        <stop offset="100%" stop-color="#1e293b" />
      </linearGradient>
    </defs>
    <g :transform="side === 'right' ? 'scale(-1 1)' : undefined">
      <circle cx="0" cy="-2" r="22" fill="url(#budGrad)" stroke="rgba(148,163,184,0.15)" stroke-width="1" />
      <circle cx="0" cy="-2" r="14" fill="none" stroke="rgba(148,163,184,0.06)" />
      <g fill="#475569">
        <circle cx="-4" cy="-6" r="0.8" />
        <circle cx="0" cy="-6" r="0.8" />
        <circle cx="4" cy="-6" r="0.8" />
        <circle cx="-4" cy="-2" r="0.8" />
        <circle cx="0" cy="-2" r="0.8" />
        <circle cx="4" cy="-2" r="0.8" />
        <circle cx="-4" cy="2" r="0.8" />
        <circle cx="0" cy="2" r="0.8" />
        <circle cx="4" cy="2" r="0.8" />
      </g>
      <ellipse cx="14" cy="14" rx="9" ry="7" fill="url(#tipGrad)" stroke="rgba(148,163,184,0.15)" stroke-width="1" transform="rotate(35 14 14)" />
    </g>
  </svg>
</template>
