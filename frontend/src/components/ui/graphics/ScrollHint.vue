<script setup lang="ts">
withDefaults(defineProps<{ label?: string; variant?: 'line' | 'chevron'; target?: HTMLElement | null }>(), { label: '向下滚动', variant: 'line' })
function scroll(target: HTMLElement | null | undefined) {
  const behavior = window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth'
  if (target) target.scrollIntoView({ behavior })
  else window.scrollBy({ top: Math.max(160, window.innerHeight * 0.8), behavior })
}
</script>

<template>
  <button type="button" class="inline-flex items-center gap-2 border-0 bg-transparent text-sm text-ink" @click="scroll(target)">
    {{ label }}<span class="font-mono" aria-hidden="true">{{ variant === 'line' ? '│' : '⌄' }}</span>
  </button>
</template>
