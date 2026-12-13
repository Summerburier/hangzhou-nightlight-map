<script setup lang="ts">
defineProps<{ disabled?: boolean; label?: string; name?: string }>()
const checked = defineModel<boolean>({ default: false })
</script>

<template>
  <label class="relative inline-flex w-fit items-center gap-2 text-sm">
    <input v-model="checked" type="checkbox" role="switch" class="peer sr-only" :name="name" :aria-label="label" :disabled="disabled" />
    <span class="inline-flex h-5 w-9 cursor-pointer items-center border border-ink bg-surface p-0.5 peer-checked:justify-end peer-checked:bg-signal peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-focus peer-disabled:cursor-default peer-disabled:opacity-50" aria-hidden="true">
      <span class="size-3.5 bg-ink"></span>
    </span>
    <slot>{{ label }}</slot>
  </label>
</template>
