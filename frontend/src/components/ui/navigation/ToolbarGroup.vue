<script setup lang="ts">
defineProps<{ label?: string }>()
</script>

<template><div role="group" :aria-label="label" class="flex flex-wrap items-center gap-1"><slot /></div></template>
