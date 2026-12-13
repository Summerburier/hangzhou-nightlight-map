<script setup lang="ts">
defineProps<{ title?: string; description?: string }>()
</script>

<template>
  <figure class="relative m-0 size-full">
    <slot />
    <figcaption v-if="title || description" class="absolute inset-x-0 bottom-0 bg-black/70 p-3 text-white">
      <p v-if="title" class="font-bold">{{ title }}</p>
      <p v-if="description" class="text-sm">{{ description }}</p>
    </figcaption>
  </figure>
</template>
