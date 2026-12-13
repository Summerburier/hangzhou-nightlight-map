<script setup lang="ts" generic="T extends string | number">
import { computed, inject } from 'vue'
import { radioGroupKey } from '../context'
defineProps<{ value: T; name?: string; disabled?: boolean; required?: boolean }>()
const selected = defineModel<T>()
const group = inject(radioGroupKey, undefined)
const checked = computed({
  get: () => group ? group.value.value : selected.value,
  set(value) {
    if (value === undefined) return
    if (group) group.select(value)
    else selected.value = value as T
  },
})
</script>

<template>
  <label class="inline-flex w-fit items-center gap-2 text-sm">
    <input v-model="checked" :value="value" :name="group?.name ?? name" :disabled="disabled || group?.disabled.value" :required="required || group?.required.value" type="radio" class="size-4 accent-signal disabled:opacity-50" />
    <slot />
  </label>
</template>
