<script setup lang="ts">
import { computed, provide, useId } from 'vue'
import AccordionItem from './AccordionItem.vue'
import { accordionGroupKey } from '../context'
const props = defineProps<{ items?: readonly { id: string; title: string; description?: string; disabled?: boolean }[]; multiple?: boolean }>()
const group = useId()
provide(accordionGroupKey, computed(() => props.multiple ? undefined : group))
</script>

<template>
  <div class="divide-y divide-rule border-y border-rule">
    <slot>
      <AccordionItem v-for="item in items" :key="item.id" :title="item.title" :disabled="item.disabled">
        <slot name="item" :item="item">{{ item.description }}</slot>
      </AccordionItem>
    </slot>
  </div>
</template>
