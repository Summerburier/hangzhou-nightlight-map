<script setup lang="ts">
import { computed } from 'vue'
import { roundedGroupBoundary } from './rounded-keyboard'
import { useSpringHighlight } from './spring-highlight'

const props = withDefaults(defineProps<{
  onText?: string
  offText?: string
  name?: string
  form?: string
  disabled?: boolean
  required?: boolean
}>(), { onText: 'ON', offText: 'OFF', disabled: false, required: false })

const current = defineModel<boolean>({ default: false })
defineOptions({ inheritAttrs: false })

const target = computed(() => (current.value ? 'translateX(0%)' : 'translateX(calc(100% - 1em))'))
const highlight = useSpringHighlight(target)

function setHighlight(node: unknown) {
  highlight.value = node instanceof HTMLElement ? node : null
}

function select(value: boolean) {
  if (props.disabled || current.value === value) return
  current.value = value
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
    event.preventDefault()
    select(true)
    return
  }
  if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
    event.preventDefault()
    select(false)
    return
  }
  roundedGroupBoundary(event)
}
</script>

<template>
  <div
    v-bind="$attrs"
    role="radiogroup"
    class="ef-rounded-switch"
    :aria-disabled="disabled || undefined"
    @keydown="onKeydown"
  >
    <div :ref="setHighlight" aria-hidden="true" class="ef-rounded-switch__highlight" :style="{ transform: target }"></div>
    <button
      type="button"
      role="radio"
      data-rounded-option=""
      class="ef-rounded-switch__option"
      :data-checked="current ? '' : undefined"
      :aria-checked="current"
      :tabindex="current ? 0 : -1"
      :disabled="disabled"
      @click="select(true)"
    >
      <span><slot name="on">{{ onText }}</slot></span>
    </button>
    <button
      type="button"
      role="radio"
      data-rounded-option=""
      class="ef-rounded-switch__option"
      :data-checked="!current ? '' : undefined"
      :aria-checked="!current"
      :tabindex="!current ? 0 : -1"
      :disabled="disabled"
      @click="select(false)"
    >
      <span><slot name="off">{{ offText }}</slot></span>
    </button>
    <template v-if="name">
      <input type="radio" :name="name" :form="form" value="true" :checked="current" :required="required" hidden />
      <input type="radio" :name="name" :form="form" value="false" :checked="!current" :required="required" hidden />
    </template>
  </div>
</template>
