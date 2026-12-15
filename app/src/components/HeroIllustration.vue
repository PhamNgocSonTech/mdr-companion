<script setup lang="ts">
defineProps<{ connected?: boolean }>();
</script>

<template>
  <div class="relative w-full flex items-center justify-center py-3 min-h-[200px]">
    <!-- Ambient halo (stronger when connected) -->
    <div class="absolute inset-0 flex items-center justify-center pointer-events-none">
      <div
        class="rounded-full blur-3xl"
        :class="connected ? 'w-72 h-48 opacity-100' : 'w-52 h-28 opacity-40'"
        :style="{
          background: connected
            ? 'radial-gradient(ellipse, rgba(16,185,129,0.35), rgba(16,185,129,0.08) 50%, transparent 75%)'
            : 'radial-gradient(ellipse, rgba(100,116,139,0.10), transparent 70%)',
          transition: 'all 500ms cubic-bezier(0.25,1,0.5,1)',
        }"
      ></div>
    </div>

    <!-- Concentric decorative rings behind product (only when connected) -->
    <div v-if="connected" class="absolute inset-0 flex items-center justify-center pointer-events-none">
      <svg width="320" height="200" viewBox="-160 -100 320 200">
        <circle r="70" fill="none" stroke="rgba(16,185,129,0.08)" />
        <circle r="92" fill="none" stroke="rgba(16,185,129,0.05)" />
        <circle r="114" fill="none" stroke="rgba(16,185,129,0.03)" />
      </svg>
    </div>

    <!-- Product (case + 2 earbuds) -->
    <svg width="280" height="170" viewBox="0 0 280 170" class="relative z-10"
         :style="{
           filter: connected ? 'drop-shadow(0 20px 40px rgba(0,0,0,0.5))' : 'grayscale(0.4) brightness(0.8)',
           transition: 'filter 400ms cubic-bezier(0.25,1,0.5,1)',
         }">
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
          <stop offset="0%" stop-color="#000" stop-opacity="0.6" />
          <stop offset="100%" stop-color="#000" stop-opacity="0" />
        </radialGradient>
        <radialGradient id="budHighlight" cx="30%" cy="25%" r="60%">
          <stop offset="0%" stop-color="rgba(148,163,184,0.25)" />
          <stop offset="100%" stop-color="transparent" />
        </radialGradient>
      </defs>

      <ellipse cx="140" cy="158" rx="110" ry="7" fill="url(#caseShadow)" />

      <!-- Case -->
      <g transform="translate(140 100)">
        <path
          d="M -88 12 Q -88 -10 -66 -14 L 66 -14 Q 88 -10 88 12 L 88 36 Q 88 48 72 48 L -72 48 Q -88 48 -88 36 Z"
          fill="url(#caseBigGrad)"
          stroke="rgba(148,163,184,0.20)"
          stroke-width="1.2"
        />
        <!-- Lid open behind -->
        <path
          d="M -86 -14 Q -86 -40 -64 -44 L 64 -44 Q 86 -40 86 -14 L 86 -10 Q 86 -6 72 -6 L -72 -6 Q -86 -6 -86 -10 Z"
          fill="url(#caseLidGrad)"
          stroke="rgba(148,163,184,0.18)"
          stroke-width="1.2"
        />
        <line x1="-80" y1="-10" x2="80" y2="-10" stroke="rgba(148,163,184,0.10)" />
        <!-- LED on front face (tied to connection) -->
        <circle cx="0" cy="30" r="2.5" :fill="connected ? '#10b981' : '#334155'" />
        <circle v-if="connected" cx="0" cy="30" r="6" fill="#10b981" fill-opacity="0.25" />
        <circle v-if="connected" cx="0" cy="30" r="10" fill="#10b981" fill-opacity="0.1" />
      </g>

      <!-- Left earbud (tilted) -->
      <g transform="translate(70 66) rotate(-14)">
        <circle r="28" fill="url(#budBigGrad)" stroke="rgba(148,163,184,0.20)" stroke-width="1.2" />
        <circle r="28" fill="url(#budHighlight)" />
        <circle r="19" fill="none" stroke="rgba(148,163,184,0.08)" />
        <g fill="#475569">
          <circle cx="-5" cy="-5" r="1" />
          <circle cx="0" cy="-5" r="1" />
          <circle cx="5" cy="-5" r="1" />
          <circle cx="-5" cy="0" r="1" />
          <circle cx="0" cy="0" r="1" />
          <circle cx="5" cy="0" r="1" />
          <circle cx="-5" cy="5" r="1" />
          <circle cx="0" cy="5" r="1" />
          <circle cx="5" cy="5" r="1" />
        </g>
        <ellipse cx="17" cy="19" rx="12" ry="9" fill="url(#tipBigGrad)" stroke="rgba(148,163,184,0.18)" stroke-width="1" transform="rotate(35 17 19)" />
      </g>

      <!-- Right earbud (mirror) -->
      <g transform="translate(210 60) rotate(14) scale(-1 1)">
        <circle r="28" fill="url(#budBigGrad)" stroke="rgba(148,163,184,0.20)" stroke-width="1.2" />
        <circle r="28" fill="url(#budHighlight)" />
        <circle r="19" fill="none" stroke="rgba(148,163,184,0.08)" />
        <g fill="#475569">
          <circle cx="-5" cy="-5" r="1" />
          <circle cx="0" cy="-5" r="1" />
          <circle cx="5" cy="-5" r="1" />
          <circle cx="-5" cy="0" r="1" />
          <circle cx="0" cy="0" r="1" />
          <circle cx="5" cy="0" r="1" />
          <circle cx="-5" cy="5" r="1" />
          <circle cx="0" cy="5" r="1" />
          <circle cx="5" cy="5" r="1" />
        </g>
        <ellipse cx="17" cy="19" rx="12" ry="9" fill="url(#tipBigGrad)" stroke="rgba(148,163,184,0.18)" stroke-width="1" transform="rotate(35 17 19)" />
      </g>
    </svg>
  </div>
</template>
