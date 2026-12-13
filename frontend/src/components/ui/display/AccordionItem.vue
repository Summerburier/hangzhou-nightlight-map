<script setup lang="ts">
import { inject } from 'vue'
import { accordionGroupKey } from '../context'
defineProps<{ title: string; disabled?: boolean }>()
const name = inject(accordionGroupKey, undefined)
</script>

<template>
  <details :name="name" class="group bg-surface-raised">
    <summary
      :aria-disabled="disabled || undefined"
      class="cursor-pointer px-3 py-2 text-[17px] font-bold aria-disabled:cursor-default aria-disabled:opacity-50 group-open:bg-surface"
      @click="(event) => { if (disabled) event.preventDefault() }"
    >{{ title }}</summary>
    <div class="p-3 text-sm text-ink-muted"><slot /></div>
  </details>
</template>
