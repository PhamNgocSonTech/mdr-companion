<script setup lang="ts"></script>

<template>
  <svg width="60" height="52" viewBox="-30 -26 60 52">
    <defs>
      <linearGradient id="caseGrad" x1="0%" y1="0%" x2="0%" y2="100%">
        <stop offset="0%" stop-color="#1e293b" />
        <stop offset="100%" stop-color="#0b1220" />
      </linearGradient>
    </defs>
    <rect x="-26" y="-18" width="52" height="36" rx="11" fill="url(#caseGrad)" stroke="rgba(148,163,184,0.15)" stroke-width="1" />
    <line x1="-22" y1="-2" x2="22" y2="-2" stroke="rgba(148,163,184,0.12)" />
    <circle cx="-8" cy="6" r="1.2" fill="#334155" />
    <circle cx="8" cy="6" r="1.2" fill="#334155" />
    <circle cx="0" cy="-10" r="1.8" fill="#10b981" />
    <circle cx="0" cy="-10" r="4" fill="#10b981" opacity="0.2" />
  </svg>
</template>
