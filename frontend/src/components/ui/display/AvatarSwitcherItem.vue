<script setup lang="ts">
import Avatar from './Avatar.vue'
defineProps<{ label: string; src?: string; selected?: boolean; disabled?: boolean }>()
</script>

<template>
  <button type="button" class="cursor-pointer border-2 border-transparent bg-transparent p-0.5 aria-pressed:border-signal disabled:opacity-50" :aria-label="label" :aria-pressed="Boolean(selected)" :disabled="disabled">
    <Avatar :src="src" :label="label" aria-hidden="true" />
  </button>
</template>
