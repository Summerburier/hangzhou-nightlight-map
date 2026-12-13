<script setup lang="ts">
defineProps<{ label?: string; columns: { name: string; value: string; reference?: string } }>()
</script>

<template>
  <table class="w-full border-collapse bg-surface-raised text-left text-sm" :aria-label="label">
    <thead class="bg-surface-inverse text-ink-inverse">
      <tr><th class="p-2" scope="col">{{ columns.name }}</th><th class="p-2 text-right" scope="col">{{ columns.value }}</th><th v-if="columns.reference" class="p-2 text-right" scope="col">{{ columns.reference }}</th></tr>
    </thead>
    <tbody><slot /></tbody>
  </table>
</template>
