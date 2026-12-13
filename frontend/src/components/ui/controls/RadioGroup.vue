<script setup lang="ts" generic="T extends string | number">
import { provide, toRef, useId } from 'vue'
import { radioGroupKey } from '../context'

const props = defineProps<{ label: string; name?: string; disabled?: boolean; required?: boolean; orientation?: 'horizontal' | 'vertical' }>()
const model = defineModel<T>()
const name = props.name ?? useId()
provide(radioGroupKey, {
  name,
  value: model,
  disabled: toRef(props, 'disabled'),
  required: toRef(props, 'required'),
  select(value) { model.value = value as T },
})
</script>

<template>
  <div role="radiogroup" :aria-label="label" class="flex flex-wrap gap-2" :class="{ 'flex-col': orientation === 'vertical' }"><slot /></div>
</template>
