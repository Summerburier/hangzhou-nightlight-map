<script setup lang="ts">
import IconButton from '../controls/IconButton.vue'

withDefaults(defineProps<{ title?: string; tone?: 'info' | 'success' | 'warning' | 'danger'; dismissible?: boolean }>(), { tone: 'info' })
const emit = defineEmits<{ dismiss: [] }>()

const toneBar = {
  info: 'border-l-info',
  success: 'border-l-success',
  warning: 'border-l-warning',
  danger: 'border-l-danger',
}
const toneText = {
  info: 'text-info',
  success: 'text-success',
  warning: 'text-warning',
  danger: 'text-danger',
}
</script>

<template>
  <div
    class="flex items-start justify-between gap-3 border-l-4 bg-surface-raised py-2.5 pr-3 pl-3 text-sm text-ink shadow-xs"
    :class="toneBar[tone]"
    :data-tone="tone"
    :role="tone === 'danger' || tone === 'warning' ? 'alert' : 'status'"
  >
    <div class="flex min-w-0 flex-1 items-start gap-2.5">
      <span aria-hidden="true" class="mt-0.5 shrink-0" :class="toneText[tone]">
        <svg v-if="tone === 'info'" class="size-4.5" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8">
          <rect x="3" y="3" width="14" height="14" />
          <path d="M10 9v5M10 6.5h.01" stroke-linecap="square" />
        </svg>
        <svg v-else-if="tone === 'success'" class="size-4.5" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8">
          <circle cx="10" cy="10" r="7.5" />
          <path d="m6.8 10.2 2.2 2.2 4.3-4.6" />
        </svg>
        <svg v-else-if="tone === 'warning'" class="size-4.5" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8">
          <path d="M10 3 18 17H2L10 3Z" />
          <path d="M10 8.5v4M10 14.5h.01" stroke-linecap="square" />
        </svg>
        <svg v-else class="size-4.5" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8">
          <path d="M10 2.5 17.5 10 10 17.5 2.5 10 10 2.5Z" />
          <path d="M10 6.8v4.2M10 13.2h.01" stroke-linecap="square" />
        </svg>
      </span>
      <div class="min-w-0 flex-1">
        <p v-if="title" class="font-medium leading-snug">{{ title }}</p>
        <div :class="title && 'mt-0.5 text-ink-secondary'">
          <slot />
        </div>
      </div>
    </div>
    <IconButton v-if="dismissible" size="sm" label="关闭提示" @click="emit('dismiss')">×</IconButton>
  </div>
</template>
