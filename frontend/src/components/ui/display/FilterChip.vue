<script setup lang="ts">
const pressed = defineModel<boolean>({ default: false })
</script>

<template>
  <button
    type="button" :aria-pressed="pressed"
    class="inline-flex min-h-7 items-center gap-1 border border-rule bg-surface-raised px-2 text-xs hover:border-ink disabled:opacity-50 aria-pressed:border-ink aria-pressed:bg-signal"
    @click="pressed = !pressed"
  ><slot /></button>
</template>
