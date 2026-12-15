<script setup lang="ts">
defineProps<{ connected?: boolean }>();
</script>

<template>
  <div class="relative w-full flex items-center justify-center py-3 min-h-[210px]">
    <!-- Ambient emerald halo -->
    <div class="absolute inset-0 flex items-center justify-center pointer-events-none">
      <div
        class="rounded-full blur-3xl"
        :class="connected ? 'w-80 h-52 opacity-100' : 'w-56 h-32 opacity-40'"
        :style="{
          background: connected
            ? 'radial-gradient(ellipse, rgba(16,185,129,0.38), rgba(16,185,129,0.08) 55%, transparent 80%)'
            : 'radial-gradient(ellipse, rgba(100,116,139,0.08), transparent 70%)',
          transition: 'all 500ms cubic-bezier(0.25,1,0.5,1)',
        }"
      ></div>
    </div>

    <!-- Concentric decorative rings -->
    <div v-if="connected" class="absolute inset-0 flex items-center justify-center pointer-events-none">
      <svg width="340" height="210" viewBox="-170 -105 340 210">
        <circle r="80" fill="none" stroke="rgba(16,185,129,0.10)" />
        <circle r="104" fill="none" stroke="rgba(16,185,129,0.06)" />
        <circle r="128" fill="none" stroke="rgba(16,185,129,0.03)" />
      </svg>
    </div>

    <!-- Product -->
    <svg width="300" height="180" viewBox="0 0 300 180" class="relative z-10"
         :style="{
           filter: connected
             ? 'drop-shadow(0 24px 48px rgba(0,0,0,0.6)) drop-shadow(0 4px 12px rgba(16,185,129,0.15))'
             : 'grayscale(0.4) brightness(0.75)',
           transition: 'filter 400ms cubic-bezier(0.25,1,0.5,1)',
         }">
      <defs>
        <!-- Case body: multi-stop gradient for that molded-plastic look -->
        <linearGradient id="caseBody" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="#2b3647" />
          <stop offset="35%" stop-color="#1a2435" />
          <stop offset="70%" stop-color="#0d1524" />
          <stop offset="100%" stop-color="#050a16" />
        </linearGradient>
        <!-- Case lid: slightly different shade to suggest a seam -->
        <linearGradient id="caseLid" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="#1a2435" />
          <stop offset="100%" stop-color="#2b3647" />
        </linearGradient>
        <!-- Specular highlight on case top edge -->
        <linearGradient id="caseSheen" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="rgba(203,213,225,0.35)" />
          <stop offset="100%" stop-color="rgba(203,213,225,0)" />
        </linearGradient>
        <!-- Earbud body: rounded-sphere shading -->
        <radialGradient id="budBody" cx="35%" cy="25%" r="80%">
          <stop offset="0%" stop-color="#3a4558" />
          <stop offset="40%" stop-color="#1e293b" />
          <stop offset="100%" stop-color="#050a16" />
        </radialGradient>
        <!-- Earbud rim specular -->
        <radialGradient id="budRim" cx="50%" cy="50%" r="50%">
          <stop offset="90%" stop-color="transparent" />
          <stop offset="97%" stop-color="rgba(148,163,184,0.25)" />
          <stop offset="100%" stop-color="transparent" />
        </radialGradient>
        <!-- Silicone eartip -->
        <radialGradient id="tipBody" cx="40%" cy="30%" r="80%">
          <stop offset="0%" stop-color="#475569" />
          <stop offset="60%" stop-color="#1e293b" />
          <stop offset="100%" stop-color="#0b1220" />
        </radialGradient>
        <!-- Ground shadow -->
        <radialGradient id="caseShadow" cx="50%" cy="50%" r="50%">
          <stop offset="0%" stop-color="#000" stop-opacity="0.55" />
          <stop offset="60%" stop-color="#000" stop-opacity="0.15" />
          <stop offset="100%" stop-color="#000" stop-opacity="0" />
        </radialGradient>
      </defs>

      <!-- Ground shadow -->
      <ellipse cx="150" cy="170" rx="118" ry="8" fill="url(#caseShadow)" />

      <!-- Case base (bottom half) -->
      <g transform="translate(150 95)">
        <path
          d="M -92 10 Q -92 -10 -70 -14 L 70 -14 Q 92 -10 92 10 L 92 36 Q 92 50 74 50 L -74 50 Q -92 50 -92 36 Z"
          fill="url(#caseBody)"
          stroke="rgba(148,163,184,0.22)"
          stroke-width="1.2"
        />
        <!-- Bottom reflection highlight -->
        <path
          d="M -78 44 Q 0 52 78 44"
          fill="none"
          stroke="rgba(148,163,184,0.10)"
          stroke-width="1"
        />

        <!-- Lid open (behind) -->
        <path
          d="M -90 -14 Q -90 -42 -68 -46 L 68 -46 Q 90 -42 90 -14 L 90 -10 Q 90 -6 74 -6 L -74 -6 Q -90 -6 -90 -10 Z"
          fill="url(#caseLid)"
          stroke="rgba(148,163,184,0.20)"
          stroke-width="1.2"
        />
        <!-- Lid rim sheen -->
        <path
          d="M -86 -40 Q 0 -48 86 -40"
          fill="none"
          stroke="rgba(203,213,225,0.15)"
          stroke-width="1"
        />
        <!-- Seam line between lid and body -->
        <line x1="-84" y1="-10" x2="84" y2="-10" stroke="rgba(0,0,0,0.5)" />
        <line x1="-84" y1="-8" x2="84" y2="-8" stroke="rgba(148,163,184,0.08)" />

        <!-- Case front LED (tied to connection) -->
        <circle cx="0" cy="30" r="2.5" :fill="connected ? '#10b981' : '#334155'" />
        <circle v-if="connected" cx="0" cy="30" r="6" fill="#10b981" fill-opacity="0.30" />
        <circle v-if="connected" cx="0" cy="30" r="11" fill="#10b981" fill-opacity="0.12" />
      </g>

      <!-- Left earbud -->
      <g transform="translate(78 68) rotate(-15)">
        <circle r="30" fill="url(#budBody)" />
        <circle r="30" fill="url(#budRim)" />
        <!-- Specular hotspot (top-left) -->
        <ellipse cx="-9" cy="-10" rx="8" ry="5" fill="rgba(203,213,225,0.18)" transform="rotate(-25)" />
        <!-- Touch surface -->
        <circle r="20" fill="none" stroke="rgba(148,163,184,0.10)" stroke-width="0.8" />
        <!-- Sony mesh grille (densely packed dots) -->
        <g fill="#475569" opacity="0.7">
          <circle cx="-6" cy="-6" r="1" />
          <circle cx="-2" cy="-6" r="1" />
          <circle cx="2" cy="-6" r="1" />
          <circle cx="6" cy="-6" r="1" />
          <circle cx="-6" cy="-2" r="1" />
          <circle cx="-2" cy="-2" r="1" />
          <circle cx="2" cy="-2" r="1" />
          <circle cx="6" cy="-2" r="1" />
          <circle cx="-6" cy="2" r="1" />
          <circle cx="-2" cy="2" r="1" />
          <circle cx="2" cy="2" r="1" />
          <circle cx="6" cy="2" r="1" />
          <circle cx="-6" cy="6" r="1" />
          <circle cx="-2" cy="6" r="1" />
          <circle cx="2" cy="6" r="1" />
          <circle cx="6" cy="6" r="1" />
        </g>
        <!-- Eartip -->
        <ellipse cx="19" cy="21" rx="13" ry="10" fill="url(#tipBody)" stroke="rgba(148,163,184,0.18)" stroke-width="1" transform="rotate(35 19 21)" />
      </g>

      <!-- Right earbud (mirror) -->
      <g transform="translate(222 60) rotate(15) scale(-1 1)">
        <circle r="30" fill="url(#budBody)" />
        <circle r="30" fill="url(#budRim)" />
        <ellipse cx="-9" cy="-10" rx="8" ry="5" fill="rgba(203,213,225,0.18)" transform="rotate(-25)" />
        <circle r="20" fill="none" stroke="rgba(148,163,184,0.10)" stroke-width="0.8" />
        <g fill="#475569" opacity="0.7">
          <circle cx="-6" cy="-6" r="1" />
          <circle cx="-2" cy="-6" r="1" />
          <circle cx="2" cy="-6" r="1" />
          <circle cx="6" cy="-6" r="1" />
          <circle cx="-6" cy="-2" r="1" />
          <circle cx="-2" cy="-2" r="1" />
          <circle cx="2" cy="-2" r="1" />
          <circle cx="6" cy="-2" r="1" />
          <circle cx="-6" cy="2" r="1" />
          <circle cx="-2" cy="2" r="1" />
          <circle cx="2" cy="2" r="1" />
          <circle cx="6" cy="2" r="1" />
          <circle cx="-6" cy="6" r="1" />
          <circle cx="-2" cy="6" r="1" />
          <circle cx="2" cy="6" r="1" />
          <circle cx="6" cy="6" r="1" />
        </g>
        <ellipse cx="19" cy="21" rx="13" ry="10" fill="url(#tipBody)" stroke="rgba(148,163,184,0.18)" stroke-width="1" transform="rotate(35 19 21)" />
      </g>
    </svg>
  </div>
</template>
