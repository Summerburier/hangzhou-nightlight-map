<script setup lang="ts">
defineProps<{ count: number; index: number }>()
</script>

<template>
  <span class="inline-flex items-center gap-1" aria-hidden="true">
    <i v-for="i in count" :key="i" class="h-1 w-3" :class="i - 1 === index ? 'bg-signal' : 'bg-rule'"></i>
  </span>
</template>
