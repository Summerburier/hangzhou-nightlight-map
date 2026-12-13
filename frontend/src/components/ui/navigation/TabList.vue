<script setup lang="ts">
import { inject, ref } from 'vue'
import { TabsList } from 'reka-ui'
import { tabsContextKey } from '../context'

defineProps<{ label: string }>()
const ctx = inject(tabsContextKey, { variant: ref<'block' | 'capsule' | 'wedge'>('block'), size: ref<'sm' | 'md'>('md') })
</script>

<template>
  <TabsList
    :aria-label="label"
    class="flex overflow-x-auto [scrollbar-width:thin]"
    :class="[
      ctx.variant.value === 'wedge' && 'border-b-2 border-ink',
      ctx.variant.value === 'capsule' && 'gap-1.5 p-1',
      ctx.variant.value === 'block' && 'border-b border-line',
    ]"
  >
    <slot />
  </TabsList>
</template>
