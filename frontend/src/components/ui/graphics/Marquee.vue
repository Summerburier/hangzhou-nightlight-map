<script setup lang="ts">
import { ref } from 'vue'

withDefaults(defineProps<{
  duration?: number
  gap?: string
  paused?: boolean
  pauseOnHover?: boolean
  showToggle?: boolean
}>(), { duration: 36, gap: '2rem', pauseOnHover: true, showToggle: true })

const stopped = ref(false)
</script>

<template>
  <div
    class="group/marquee relative flex items-center justify-between gap-3 overflow-hidden"
    :style="{ '--marquee-duration': `${Math.max(4, duration)}s`, '--marquee-gap': gap }"
  >
    <div class="min-w-0 flex-1 overflow-hidden">
      <div
        class="animate-marquee flex w-max shrink-0 gap-(--marquee-gap) motion-reduce:w-auto motion-reduce:animate-none"
        :class="pauseOnHover && 'group-hover/marquee:[animation-play-state:paused] group-focus-within/marquee:[animation-play-state:paused]'"
        :style="{ animationPlayState: paused || stopped ? 'paused' : undefined }"
      >
        <span class="flex shrink-0 items-center gap-(--marquee-gap) motion-reduce:flex-wrap"><slot /></span>
        <span class="flex shrink-0 items-center gap-(--marquee-gap) motion-reduce:hidden" inert aria-hidden="true"><slot /></span>
      </div>
    </div>
    <button
      v-if="showToggle"
      type="button"
      class="shrink-0 border border-line-strong bg-surface-raised px-2 py-0.5 font-tech text-[11px] text-ink-secondary transition-colors hover:bg-surface-muted hover:text-ink motion-reduce:hidden"
      :disabled="paused"
      :aria-pressed="stopped"
      @click="stopped = !stopped"
    >
      {{ stopped ? '继续滚动' : '暂停滚动' }}
    </button>
  </div>
</template>
