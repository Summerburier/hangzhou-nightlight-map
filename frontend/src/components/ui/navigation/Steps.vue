<script setup lang="ts">
withDefaults(defineProps<{ items: readonly { id: string; label: string }[]; current: string; orientation?: 'horizontal' | 'vertical' }>(), { orientation: 'horizontal' })
</script>

<template>
  <ol class="flex list-none flex-wrap gap-3 p-0" :class="{ 'flex-col': orientation === 'vertical' }">
    <li v-for="(item, index) in items" :key="item.id" class="flex items-center gap-2 text-sm" :aria-current="item.id === current ? 'step' : undefined">
      <span class="inline-grid size-6 place-items-center border border-rule font-mono font-bold" :class="{ 'border-ink bg-signal': item.id === current }">{{ index + 1 }}</span>
      {{ item.label }}
    </li>
  </ol>
</template>
