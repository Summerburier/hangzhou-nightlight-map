<script setup lang="ts">
defineProps<{ label: string; ruled?: boolean }>()
</script>

<template>
  <div class="overflow-auto">
    <table :aria-label="label" class="min-w-full border-collapse text-sm text-ink" :class="{ 'border border-rule': ruled }"><slot /></table>
  </div>
</template>
