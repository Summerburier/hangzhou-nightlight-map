<script setup lang="ts">
withDefaults(defineProps<{ rows?: number }>(), { rows: 1 })
</script>

<template>
  <div class="grid gap-2" aria-hidden="true">
    <div v-for="index in rows" :key="index" class="h-3 animate-pulse bg-rule motion-reduce:animate-none" :class="{ 'w-3/4': rows > 1 && index === rows }"></div>
  </div>
</template>
