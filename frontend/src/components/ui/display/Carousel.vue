<script setup lang="ts" generic="T">
import { computed } from 'vue'
import IconButton from '../controls/IconButton.vue'
import DashIndicator from '../graphics/DashIndicator.vue'

const props = withDefaults(defineProps<{ items: readonly T[]; label: string; loop?: boolean; ratio?: string; indicator?: boolean }>(), { loop: true, ratio: '16/9', indicator: true })
const index = defineModel<number>({ default: 0 })
const active = computed(() => Math.max(0, Math.min(index.value, props.items.length - 1)))
function move(delta: number) {
  const count = props.items.length
  if (!count) return
  const next = active.value + delta
  index.value = props.loop ? (next + count) % count : Math.min(count - 1, Math.max(0, next))
}
</script>

<template>
  <section :aria-label="label" aria-roledescription="轮播" class="grid gap-2">
    <div class="relative overflow-hidden bg-surface" :style="{ aspectRatio: ratio }" aria-live="polite">
      <slot v-if="items.length" name="slide" :item="items[active]!" :index="active" :count="items.length" />
    </div>
    <div v-if="items.length > 1" class="flex items-center justify-between">
      <IconButton label="上一项" :disabled="!loop && active === 0" @click="move(-1)">‹</IconButton>
      <DashIndicator v-if="indicator" :count="items.length" :index="active" />
      <IconButton label="下一项" :disabled="!loop && active === items.length - 1" @click="move(1)">›</IconButton>
    </div>
  </section>
</template>
