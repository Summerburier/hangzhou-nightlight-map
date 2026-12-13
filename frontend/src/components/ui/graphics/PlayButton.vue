<script setup lang="ts">
import Button from '../controls/Button.vue'
import PlayMark from './PlayMark.vue'
withDefaults(defineProps<{ label?: string; size?: 'sm' | 'md' | 'lg' }>(), { label: '播放', size: 'md' })
</script>

<template>
  <Button :aria-label="label" :size="size" variant="text"><PlayMark :size="size" /><slot /></Button>
</template>
