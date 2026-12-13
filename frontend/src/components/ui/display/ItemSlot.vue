<script setup lang="ts">
withDefaults(defineProps<{ name: string; count?: number | string; rarity?: 1 | 2 | 3 | 4; ratio?: '1/1' | '4/5'; selected?: boolean; locked?: boolean; disabled?: boolean }>(), { ratio: '1/1', rarity: 1, selected: undefined })
const rarityStyles = { 1: 'border-b-neutral-400', 2: 'border-b-green-700', 3: 'border-b-sky-700', 4: 'border-b-amber-600' }
</script>

<template>
  <button
    type="button" :aria-label="name" :aria-pressed="selected" :disabled="locked || disabled"
    class="relative grid w-full place-items-center border border-b-4 border-rule bg-surface-raised p-2 aria-pressed:bg-signal disabled:opacity-50"
    :class="rarityStyles[rarity]" :style="{ aspectRatio: ratio }"
  >
    <slot>{{ name }}</slot>
    <span v-if="count !== undefined" class="absolute right-1 bottom-0 font-mono text-xs">{{ count }}</span>
  </button>
</template>
