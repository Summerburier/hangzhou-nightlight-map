<script setup lang="ts">
import Texture from '../graphics/Texture.vue'

defineProps<{ title: string; description?: string; bordered?: boolean }>()
</script>

<template>
  <section
    class="relative grid justify-items-center gap-2 overflow-hidden bg-surface-raised p-5 text-center text-ink"
    :class="bordered !== false ? 'border border-dashed border-line-strong' : ''"
  >
    <Texture variant="dots" />
    <div class="relative z-1 grid justify-items-center gap-1.5">
      <slot name="icon">
        <span aria-hidden="true" class="grid size-8 place-items-center border border-line-strong bg-surface font-tech text-sm text-ink-tertiary">+</span>
      </slot>
      <h3 class="text-sm font-bold text-ink">{{ title }}</h3>
      <p v-if="description" class="max-w-xs text-xs leading-relaxed text-ink-secondary">{{ description }}</p>
      <slot />
    </div>
  </section>
</template>
