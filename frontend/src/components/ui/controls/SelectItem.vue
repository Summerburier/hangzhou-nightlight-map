<script setup lang="ts" generic="T extends string | number">
defineProps<{ value: T; disabled?: boolean }>()
</script>

<template><option :value="value" :disabled="disabled"><slot /></option></template>
