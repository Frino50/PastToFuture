<script setup lang="ts">
// Cadenas des maquettes (unité ou compétence verrouillée), dessiné en SVG.
defineProps<{ size: number }>();
</script>

<template>
  <svg :width="size" :height="size" viewBox="0 0 24 24" fill="#5b5148" stroke="#0b0908"
    stroke-width="1.5" stroke-linejoin="round" aria-hidden="true">
    <path d="M8 11V8a4 4 0 0 1 8 0v3" fill="none" stroke="#7a6f63" stroke-width="2.5" />
    <rect x="5" y="11" width="14" height="10" rx="1" />
  </svg>
</template>
