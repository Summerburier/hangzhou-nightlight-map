<script setup lang="ts">
withDefaults(defineProps<{ title: string; date?: string; status?: 'past' | 'current' | 'upcoming' }>(), { status: 'upcoming' })
const marker = { past: 'bg-ink', current: 'bg-signal', upcoming: 'bg-surface-raised' }
</script>

<template>
  <li class="relative grid gap-1" :aria-current="status === 'current' ? 'step' : undefined">
    <span class="absolute top-2 -left-6 size-2 border border-ink" :class="marker[status]" aria-hidden="true"></span>
    <time v-if="date" class="font-mono text-xs text-ink-muted">{{ date }}</time>
    <p class="font-bold">{{ title }}</p>
    <slot />
  </li>
</template>
