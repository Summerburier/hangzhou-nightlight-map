<script setup lang="ts">
import { ToastAction, ToastClose, ToastDescription, ToastProvider, ToastRoot, ToastTitle, ToastViewport } from 'reka-ui'

export interface ToastEntry {
  id: string
  title: string
  description?: string
  tone?: 'info' | 'success' | 'warning' | 'danger'
  duration?: number
  actionLabel?: string
}

withDefaults(defineProps<{ duration?: number }>(), { duration: 5000 })
const items = defineModel<ToastEntry[]>({ default: () => [] })
const emit = defineEmits<{ action: [id: string] }>()
const tones = { info: 'border-sky-700', success: 'border-green-700', warning: 'border-amber-700', danger: 'border-red-700' }

function remove(id: string) {
  items.value = items.value.filter((entry) => entry.id !== id)
}
</script>

<template>
  <ToastProvider :duration="duration" swipe-direction="right">
    <slot />
    <ToastRoot
      v-for="item in items" :key="item.id" :duration="item.duration" :open="true"
      class="relative list-none border border-l-4 bg-surface-raised py-2 pr-10 pl-3 text-ink shadow-md" :class="tones[item.tone ?? 'info']"
      @update:open="(open) => { if (!open) remove(item.id) }"
    >
      <ToastTitle class="text-sm font-bold">{{ item.title }}</ToastTitle>
      <ToastDescription v-if="item.description" class="text-sm text-ink-muted">{{ item.description }}</ToastDescription>
      <ToastAction v-if="item.actionLabel" :alt-text="item.actionLabel" class="mt-1 border border-rule bg-surface px-2 text-xs" @click="emit('action', item.id)">{{ item.actionLabel }}</ToastAction>
      <ToastClose class="absolute top-1 right-1 size-7 border-0 bg-transparent" aria-label="关闭通知">×</ToastClose>
    </ToastRoot>
    <ToastViewport class="fixed right-3 bottom-3 z-50 grid w-[min(22rem,calc(100vw-1.5rem))] list-none gap-2 p-0 outline-none" />
  </ToastProvider>
</template>
