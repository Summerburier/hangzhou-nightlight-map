<script setup lang="ts">
import { inject, ref } from 'vue'
import { TabsTrigger } from 'reka-ui'
import { tabsContextKey } from '../context'

defineProps<{ value: string | number; disabled?: boolean }>()
const ctx = inject(tabsContextKey, { variant: ref<'block' | 'capsule' | 'wedge'>('block'), size: ref<'sm' | 'md'>('md') })
</script>

<template>
  <TabsTrigger
    :value="value"
    :disabled="disabled"
    class="group relative inline-flex shrink-0 items-center justify-center leading-none font-medium whitespace-nowrap transition-colors duration-(--duration-fast) ease-standard disabled:cursor-not-allowed disabled:text-ink-disabled"
    :class="[
      ctx.variant.value === 'wedge' && [
        'isolate before:absolute before:inset-0 before:-z-10 before:wedge-r before:transition-colors before:duration-(--duration-fast) before:content-[\'\']',
        ctx.size.value === 'sm' ? 'h-9 pr-7 pl-4 text-sm' : 'h-10 pr-8 pl-5 text-base',
        'text-ink hover:before:bg-ink/5 data-[state=active]:text-on-action data-[state=active]:before:bg-action',
      ],
      ctx.variant.value === 'capsule' && [
        'rounded-full border border-line',
        ctx.size.value === 'sm' ? 'h-8 px-3.5 text-xs' : 'h-9 px-4 text-sm',
        'text-ink hover:bg-surface-muted data-[state=active]:border-surface-inverse data-[state=active]:bg-surface-inverse data-[state=active]:text-ink-inverse',
      ],
      ctx.variant.value === 'block' && [
        ctx.size.value === 'sm' ? 'h-9 px-5 text-sm' : 'h-10 px-6 text-base',
        'text-ink-secondary hover:bg-ink/5 hover:text-ink data-[state=active]:bg-surface-muted data-[state=active]:text-ink',
        'before:absolute before:top-1/6 before:left-0 before:h-2/3 before:w-0.5 before:bg-line before:content-[\'\'] first:before:hidden data-[state=active]:before:hidden',
      ],
    ]"
  >
    <slot />
  </TabsTrigger>
</template>
