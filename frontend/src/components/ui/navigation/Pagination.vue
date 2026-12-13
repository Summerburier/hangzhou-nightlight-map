<script setup lang="ts">
import { computed } from 'vue'
import Button from '../controls/Button.vue'

const props = defineProps<{ pageCount: number; jump?: boolean }>()
const page = defineModel<number>({ default: 1 })
const count = computed(() => Math.max(1, Math.floor(props.pageCount)))
const current = computed(() => Math.min(count.value, Math.max(page.value, 1)))

function select(value: number) {
  if (Number.isFinite(value)) page.value = Math.min(count.value, Math.max(Math.floor(value), 1))
}

function jumpTo(event: Event) {
  const field = event.currentTarget as HTMLInputElement
  select(field.valueAsNumber)
  field.value = String(current.value)
}
</script>

<template>
  <nav aria-label="分页" class="flex flex-wrap items-center gap-3">
    <Button variant="light" size="sm" :disabled="current <= 1" @click="select(current - 1)">上一页</Button>
    <span class="font-mono text-sm" aria-live="polite">{{ current }} / {{ count }}</span>
    <Button variant="light" size="sm" :disabled="current >= count" @click="select(current + 1)">下一页</Button>
    <input v-if="jump" :value="current" class="min-h-8 w-20 border border-rule px-2 font-mono text-sm" type="number" :min="1" :max="count" aria-label="跳转页码" @change="jumpTo" />
  </nav>
</template>
