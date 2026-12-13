<script setup lang="ts">
defineProps<{ number: number; current?: boolean }>()
</script>

<template>
  <li class="flex items-center gap-2 text-sm" :aria-current="current ? 'step' : undefined">
    <span class="inline-grid size-6 place-items-center border border-rule font-mono font-bold" :class="{ 'border-ink bg-signal': current }">{{ number }}</span>
    <slot />
  </li>
</template>
