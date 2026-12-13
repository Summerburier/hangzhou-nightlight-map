<script setup lang="ts">
defineProps<{ src: string; alt: string; title?: string }>()
const emit = defineEmits<{ open: [] }>()
</script>

<template>
  <li>
    <button type="button" class="grid w-full border border-rule bg-surface-raised p-0 text-left" :aria-label="`查看 ${title ?? alt}`" @click="emit('open')">
      <img :src="src" :alt="alt" class="block aspect-video w-full object-cover" loading="lazy" />
      <span v-if="title" class="p-2 text-sm font-semibold">{{ title }}</span>
    </button>
  </li>
</template>
