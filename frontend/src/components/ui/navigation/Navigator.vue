<script setup lang="ts" generic="T">
import { computed } from 'vue'
import IconButton from '../controls/IconButton.vue'
const props = defineProps<{ items: readonly T[]; label: string; loop?: boolean }>()
const index = defineModel<number>({ default: 0 })
const active = computed(() => Math.max(0, Math.min(index.value, props.items.length - 1)))

function move(delta: number) {
  if (!props.items.length) return
  const next = active.value + delta
  index.value = props.loop ? (next + props.items.length) % props.items.length : Math.min(props.items.length - 1, Math.max(0, next))
}
</script>

<template>
  <div class="flex items-center justify-between gap-2 border border-rule bg-surface-raised p-1" role="group" :aria-label="label">
    <IconButton size="sm" label="上一项" :disabled="items.length < 2 || (!loop && active === 0)" @click="move(-1)">‹</IconButton>
    <div class="min-w-0 text-center text-sm" aria-live="polite">
      <slot v-if="items.length" :item="items[active]!" :index="active">{{ items[active] }}</slot>
      <slot v-else name="empty">没有项目</slot>
    </div>
    <IconButton size="sm" label="下一项" :disabled="items.length < 2 || (!loop && active === items.length - 1)" @click="move(1)">›</IconButton>
  </div>
</template>
