<script setup lang="ts">
withDefaults(defineProps<{ variant?: 'band' | 'line'; level?: 2 | 3 | 4 | 5 | 6; headingId?: string }>(), { variant: 'band', level: 3 })
</script>

<template>
  <header
    :data-theme="variant === 'band' ? 'inverse' : undefined"
    class="relative flex items-center justify-between gap-3 px-4 text-sm font-medium text-ink"
    :class="variant === 'band' ? 'min-h-9 bg-surface py-2' : 'min-h-10 border-b border-line py-2'"
  >
    <span
      v-if="variant === 'band'"
      aria-hidden="true"
      class="absolute top-1/2 left-0 h-4 w-1 -translate-y-1/2 bg-accent-ink"
    ></span>
    <div class="min-w-0">
      <slot name="eyebrow" />
      <component :is="'h' + level" :id="headingId" class="text-[18px] font-bold leading-snug"><slot /></component>
    </div>
    <div v-if="$slots.extra" class="flex shrink-0 items-center gap-2">
      <slot name="extra" />
    </div>
  </header>
</template>
