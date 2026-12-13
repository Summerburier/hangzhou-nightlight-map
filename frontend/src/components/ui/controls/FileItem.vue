<script setup lang="ts">
import IconButton from './IconButton.vue'

defineProps<{ file: File; removable?: boolean; disabled?: boolean }>()
const emit = defineEmits<{ remove: [] }>()
</script>

<template>
  <li class="flex min-w-0 items-center justify-between gap-2 border-b border-rule py-1.5 text-sm">
    <span class="min-w-0 truncate" :title="file.name">{{ file.name }}</span>
    <span class="ml-auto shrink-0 font-mono text-xs text-ink-muted">{{ Math.ceil(file.size / 1024) }} KB</span>
    <IconButton v-if="removable" size="sm" :label="`移除 ${file.name}`" :disabled="disabled" @click="emit('remove')">×</IconButton>
  </li>
</template>
