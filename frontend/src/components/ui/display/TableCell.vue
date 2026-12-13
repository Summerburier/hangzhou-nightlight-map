<script setup lang="ts">
withDefaults(defineProps<{ align?: 'start' | 'center' | 'end' }>(), { align: 'start' })
</script>

<template>
  <td class="px-3 py-2" :class="{ start: 'text-start', center: 'text-center', end: 'text-end' }[align]"><slot /></td>
</template>
