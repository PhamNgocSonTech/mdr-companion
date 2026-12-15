<script setup lang="ts">
defineProps<{ connected?: boolean }>();
</script>

<template>
  <div class="relative w-full flex items-center justify-center py-2">
    <!-- Ambient glow behind the product -->
    <div
      class="absolute inset-0 flex items-center justify-center pointer-events-none"
      :class="connected ? 'opacity-100' : 'opacity-40'"
      style="transition: opacity 400ms cubic-bezier(0.25, 1, 0.5, 1)"
    >
      <div
        class="w-56 h-32 rounded-full blur-2xl"
        :style="{ background: connected ? 'radial-gradient(ellipse, rgba(16,185,129,0.22), transparent 70%)' : 'radial-gradient(ellipse, rgba(100,116,139,0.10), transparent 70%)' }"
      ></div>
    </div>

    <!-- Composed product shot: case + 2 earbuds -->
    <svg width="240" height="140" viewBox="0 0 240 140" class="relative z-10">
      <defs>
        <linearGradient id="caseBigGrad" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="#1e293b" />
          <stop offset="100%" stop-color="#0b1220" />
        </linearGradient>
        <linearGradient id="caseLidGrad" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="#0f172a" />
          <stop offset="100%" stop-color="#1e293b" />
        </linearGradient>
        <linearGradient id="budBigGrad" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="#1e293b" />
          <stop offset="100%" stop-color="#0f172a" />
        </linearGradient>
        <linearGradient id="tipBigGrad" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="#334155" />
          <stop offset="100%" stop-color="#1e293b" />
        </linearGradient>
        <radialGradient id="caseShadow" cx="50%" cy="50%" r="50%">
          <stop offset="0%" stop-color="#000" stop-opacity="0.5" />
          <stop offset="100%" stop-color="#000" stop-opacity="0" />
        </radialGradient>
      </defs>

      <!-- Ground shadow -->
      <ellipse cx="120" cy="130" rx="95" ry="6" fill="url(#caseShadow)" />

      <!-- Case body (back half) -->
      <g transform="translate(120 80)">
        <!-- Case base (darker, further back) -->
        <path
          d="M -74 10 Q -74 -8 -56 -12 L 56 -12 Q 74 -8 74 10 L 74 30 Q 74 40 60 40 L -60 40 Q -74 40 -74 30 Z"
          fill="url(#caseBigGrad)"
          stroke="rgba(148,163,184,0.18)"
          stroke-width="1"
        />
        <!-- Lid (open, behind) -->
        <path
          d="M -72 -12 Q -72 -34 -54 -36 L 54 -36 Q 72 -34 72 -12 L 72 -8 Q 72 -4 60 -4 L -60 -4 Q -72 -4 -72 -8 Z"
          fill="url(#caseLidGrad)"
          stroke="rgba(148,163,184,0.15)"
          stroke-width="1"
          opacity="0.9"
        />
        <!-- Lid inner rim -->
        <line x1="-66" y1="-8" x2="66" y2="-8" stroke="rgba(148,163,184,0.08)" />
        <!-- Status LED on case front -->
        <circle cx="0" cy="26" r="2" :fill="connected ? '#10b981' : '#334155'" />
        <circle v-if="connected" cx="0" cy="26" r="5" fill="#10b981" fill-opacity="0.2" />
      </g>

      <!-- Left earbud (floating, slightly rotated) -->
      <g transform="translate(60 56) rotate(-12)">
        <circle r="24" fill="url(#budBigGrad)" stroke="rgba(148,163,184,0.18)" stroke-width="1" />
        <circle r="16" fill="none" stroke="rgba(148,163,184,0.07)" />
        <g fill="#475569">
          <circle cx="-4" cy="-4" r="0.9" />
          <circle cx="0" cy="-4" r="0.9" />
          <circle cx="4" cy="-4" r="0.9" />
          <circle cx="-4" cy="0" r="0.9" />
          <circle cx="0" cy="0" r="0.9" />
          <circle cx="4" cy="0" r="0.9" />
          <circle cx="-4" cy="4" r="0.9" />
          <circle cx="0" cy="4" r="0.9" />
          <circle cx="4" cy="4" r="0.9" />
        </g>
        <ellipse cx="14" cy="16" rx="10" ry="8" fill="url(#tipBigGrad)" stroke="rgba(148,163,184,0.15)" stroke-width="1" transform="rotate(35 14 16)" />
      </g>

      <!-- Right earbud (mirror, floating higher) -->
      <g transform="translate(180 50) rotate(12) scale(-1 1)">
        <circle r="24" fill="url(#budBigGrad)" stroke="rgba(148,163,184,0.18)" stroke-width="1" />
        <circle r="16" fill="none" stroke="rgba(148,163,184,0.07)" />
        <g fill="#475569">
          <circle cx="-4" cy="-4" r="0.9" />
          <circle cx="0" cy="-4" r="0.9" />
          <circle cx="4" cy="-4" r="0.9" />
          <circle cx="-4" cy="0" r="0.9" />
          <circle cx="0" cy="0" r="0.9" />
          <circle cx="4" cy="0" r="0.9" />
          <circle cx="-4" cy="4" r="0.9" />
          <circle cx="0" cy="4" r="0.9" />
          <circle cx="4" cy="4" r="0.9" />
        </g>
        <ellipse cx="14" cy="16" rx="10" ry="8" fill="url(#tipBigGrad)" stroke="rgba(148,163,184,0.15)" stroke-width="1" transform="rotate(35 14 16)" />
      </g>
    </svg>
  </div>
</template>
