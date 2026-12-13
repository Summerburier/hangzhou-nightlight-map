<script setup lang="ts">
import { computed } from 'vue'
import Dialog from './Dialog.vue'
import ImageViewerItem from './ImageViewerItem.vue'
import IconButton from '../controls/IconButton.vue'

const props = defineProps<{ items: readonly { src: string; alt: string; title?: string; description?: string }[]; loop?: boolean }>()
const open = defineModel<boolean>('open', { default: false })
const index = defineModel<number>('index', { default: 0 })
const item = computed(() => props.items[index.value])

function select(position: number) {
  index.value = position
  open.value = true
}

function move(delta: number) {
  const count = props.items.length
  if (!count) return
  const next = index.value + delta
  index.value = props.loop ? (next + count) % count : Math.min(count - 1, Math.max(0, next))
}
</script>

<template>
  <ul aria-label="图片列表" class="grid list-none grid-cols-[repeat(auto-fit,minmax(8rem,1fr))] gap-2 p-0">
    <ImageViewerItem v-for="(entry, position) in items" :key="position" :src="entry.src" :alt="entry.alt" :title="entry.title" @open="select(position)" />
  </ul>
  <Dialog v-model:open="open" :title="item?.title || '查看图片'" :description="item?.description">
    <div v-if="item" @keydown.left="move(-1)" @keydown.right="move(1)">
      <img :src="item.src" :alt="item.alt" class="block max-h-[62dvh] w-full object-contain" />
      <div v-if="items.length > 1" class="mt-2 flex items-center justify-between">
        <IconButton label="上一张" :disabled="!loop && index === 0" @click="move(-1)">‹</IconButton>
        <span class="font-mono text-sm" aria-live="polite">{{ index + 1 }} / {{ items.length }}</span>
        <IconButton label="下一张" :disabled="!loop && index === items.length - 1" @click="move(1)">›</IconButton>
      </div>
    </div>
  </Dialog>
</template>
