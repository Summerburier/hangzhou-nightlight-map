<script setup lang="ts">
import RegistrationStrip from '../graphics/RegistrationStrip.vue'
import Texture from '../graphics/Texture.vue'
withDefaults(defineProps<{ value?: number; open?: boolean; fullscreen?: boolean; label?: string; tagline?: string }>(), { open: true, fullscreen: true, label: '正在准备' })
</script>

<template>
  <Transition name="ef-splash">
    <div v-if="open" class="overflow-hidden bg-surface text-ink" :class="fullscreen ? 'fixed inset-0 z-50' : 'absolute inset-0'">
      <Texture variant="grid" />
      <div class="absolute inset-x-8 top-1/3 grid gap-4 desktop:inset-x-auto desktop:right-[8%]">
        <RegistrationStrip class="text-signal" />
        <slot name="logo" />
        <p v-if="tagline" class="text-sm text-ink-muted">{{ tagline }}</p>
        <p class="text-sm text-signal">{{ label }}</p>
        <slot />
      </div>
      <div class="absolute inset-y-0 left-0 w-3 overflow-hidden" role="progressbar" :aria-label="label" :aria-valuenow="value">
        <span
          class="ef-splash-fill block w-full bg-signal"
          :class="value === undefined ? 'h-2/5 animate-loading motion-reduce:animate-none' : 'h-[var(--progress)]'"
          :style="{ '--progress': (value ?? 100) + '%' }"
        ></span>
      </div>
    </div>
  </Transition>
</template>
