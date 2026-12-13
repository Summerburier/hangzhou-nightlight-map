<script setup lang="ts">
import { ref, watch } from 'vue'

const props = withDefaults(defineProps<{ src?: string; label: string; size?: 'sm' | 'md' | 'lg'; fallback?: string }>(), { size: 'md' })
const failed = ref(false)
watch(() => props.src, () => { failed.value = false })
</script>

<template>
  <span class="inline-grid shrink-0 place-items-center overflow-hidden border border-rule bg-surface font-bold text-ink" :class="{ sm: 'size-7 text-xs', md: 'size-10 text-sm', lg: 'size-14 text-lg' }[size]">
    <img v-if="src && !failed" :src="src" :alt="label" class="size-full object-cover" @error="failed = true" />
    <span v-else role="img" :aria-label="label">{{ fallback ?? Array.from(label.trim())[0] ?? '?' }}</span>
  </span>
</template>
