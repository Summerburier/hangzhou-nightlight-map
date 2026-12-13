<script setup lang="ts">
withDefaults(defineProps<{
  variant?: 'standard' | 'plain' | 'band'
  level?: 1 | 2 | 3 | 4 | 5 | 6
  eyebrow?: string
  latin?: string
  animate?: boolean
}>(), { variant: 'plain', level: 2, animate: true })
</script>

<template>
  <header v-if="variant === 'band'" class="bg-action px-4 py-3 text-on-action">
    <p v-if="eyebrow || latin" class="font-latin text-xs font-light tracking-label uppercase">{{ latin || eyebrow }}</p>
    <component :is="'h' + level" class="font-bold leading-tight tracking-tight" :class="level === 1 ? 'text-[25px]' : 'text-lg'"><slot /></component>
  </header>
  <header v-else-if="variant === 'standard'" class="grid gap-1">
    <p v-if="eyebrow" class="font-tech text-xs text-ink-secondary">{{ eyebrow }}</p>
    <div class="flex flex-wrap items-center gap-x-2">
      <span aria-hidden="true" class="relative block h-6 w-16 shrink-0 overflow-hidden">
        <span
          class="absolute inset-0 flex items-center justify-end bg-neutral-300 pr-1 text-neutral-900"
          :class="animate && 'animate-slide-in'"
        >
          <svg class="size-4" :class="animate && 'animate-turn-in [animation-delay:100ms]'" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M5 5h6v6M11 5 4.5 11.5" />
          </svg>
        </span>
      </span>
      <p v-if="latin" aria-hidden="true" class="font-latin text-base font-medium text-ink uppercase" :class="animate && 'animate-fade-in [animation-delay:150ms]'">
        {{ latin }}
      </p>
    </div>
    <component :is="'h' + level" class="text-lg leading-tight font-bold text-ink" :class="animate && 'animate-fade-in [animation-delay:150ms]'">
      <slot />
    </component>
  </header>
  <header v-else class="flex items-center gap-2.5">
    <span aria-hidden="true" class="h-5 w-1 shrink-0 bg-signal"></span>
    <div class="min-w-0">
      <p v-if="eyebrow || latin" class="font-tech text-[11px] tracking-label text-ink-secondary uppercase">{{ eyebrow || latin }}</p>
      <component :is="'h' + level" class="text-xl leading-tight font-bold text-ink"><slot /></component>
    </div>
  </header>
</template>
