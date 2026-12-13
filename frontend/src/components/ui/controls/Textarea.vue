<script setup lang="ts">
withDefaults(defineProps<{ invalid?: boolean; rows?: number }>(), { rows: 3 })
const value = defineModel<string>()
</script>

<template>
  <textarea
    v-model="value" :rows="rows" :aria-invalid="invalid || undefined"
    class="w-full min-w-0 resize-y border border-rule bg-surface-raised px-3 py-2 text-sm text-ink placeholder:text-ink-muted disabled:opacity-50 aria-invalid:border-red-700"
  ></textarea>
</template>
