<script setup lang="ts">
defineProps<{ label: string }>()
</script>

<template>
  <div role="group" :aria-label="label" class="ml-3 grid gap-1 border-l border-rule pl-2"><slot /></div>
</template>
