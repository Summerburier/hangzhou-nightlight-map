<script setup lang="ts">
import { useId } from 'vue'
import Avatar from './Avatar.vue'

defineProps<{ items: readonly { id: string; label: string; src?: string; disabled?: boolean }[]; label: string; orientation?: 'horizontal' | 'vertical' }>()
const model = defineModel<string>()
const name = useId()
</script>

<template>
  <div class="flex gap-2" :class="{ 'flex-col': orientation === 'vertical' }" role="radiogroup" :aria-label="label">
    <label v-for="item in items" :key="item.id" class="cursor-pointer border-2 border-transparent p-0.5 has-checked:border-signal has-focus-visible:outline-2 has-focus-visible:outline-focus has-disabled:opacity-50">
      <input v-model="model" type="radio" class="sr-only" :name="name" :value="item.id" :aria-label="item.label" :disabled="item.disabled" />
      <Avatar :src="item.src" :label="item.label" aria-hidden="true" />
    </label>
  </div>
</template>
