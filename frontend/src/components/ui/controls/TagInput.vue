<script setup lang="ts">
import { ref } from 'vue'
import IconButton from './IconButton.vue'

const props = defineProps<{ label: string; placeholder?: string; disabled?: boolean; max?: number }>()
const tags = defineModel<string[]>({ default: () => [] })
const pending = ref('')
const composing = ref(false)

function add() {
  const tag = pending.value.trim()
  if (!tag || props.disabled || tags.value.length >= (props.max ?? Infinity)) return
  if (!tags.value.includes(tag)) tags.value = [...tags.value, tag]
  pending.value = ''
}

function onEnter(event: KeyboardEvent) {
  if (composing.value || event.isComposing || !pending.value.trim()) return
  event.preventDefault()
  add()
}
</script>

<template>
  <div class="flex flex-wrap items-center gap-1 border border-rule bg-surface-raised p-1.5">
    <span v-for="tag in tags" :key="tag" class="inline-flex items-center gap-1 bg-surface pl-2 text-sm">
      {{ tag }}
      <IconButton size="sm" :label="`移除 ${tag}`" :disabled="disabled" @click="tags = tags.filter((item) => item !== tag)">×</IconButton>
    </span>
    <input
      v-model="pending" :aria-label="label" :placeholder="placeholder" :disabled="disabled"
      class="min-h-8 min-w-24 flex-1 border-0 bg-transparent px-1 text-sm"
      @compositionstart="composing = true" @compositionend="composing = false" @keydown.enter="onEnter"
    />
  </div>
</template>
