<script setup lang="ts">
withDefaults(defineProps<{ tone?: 'accent' | 'info' | 'success' | 'warning' | 'danger' }>(), { tone: 'accent' })
const classes = { accent: 'text-[#665c00]', info: 'text-sky-800', success: 'text-green-800', warning: 'text-amber-800', danger: 'text-red-800' }
</script>

<template>
  <strong class="inline-flex items-center gap-1 font-bold" :class="classes[tone]"><slot name="icon" /><slot /></strong>
</template>
