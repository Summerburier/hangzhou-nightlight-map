<script setup lang="ts">
defineProps<{ title: string; src?: string; alt?: string; description?: string; href?: string }>()
</script>

<template>
  <component :is="href ? 'a' : 'article'" :href="href" class="block border border-rule bg-surface-raised text-ink no-underline">
    <div v-if="src || $slots.media" class="aspect-video overflow-hidden bg-surface">
      <slot name="media"><img :src="src" :alt="alt ?? ''" class="size-full object-cover" loading="lazy" /></slot>
    </div>
    <div class="grid gap-1 p-3">
      <h3 class="font-bold">{{ title }}</h3><p v-if="description" class="text-sm text-ink-muted">{{ description }}</p><slot />
    </div>
  </component>
</template>
