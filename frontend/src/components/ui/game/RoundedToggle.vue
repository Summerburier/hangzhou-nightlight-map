<script setup lang="ts">
import { computed } from 'vue'
import { roundedGroupBoundary } from './rounded-keyboard'
import { useSpringHighlight } from './spring-highlight'
import type { RoundedToggleOption } from './toggle-types'

const props = withDefaults(defineProps<{
  options: readonly RoundedToggleOption[]
  label?: string
  name?: string
  form?: string
  required?: boolean
  disabled?: boolean
}>(), { disabled: false, required: false })

const current = defineModel<string | undefined>({ default: undefined })
defineOptions({ inheritAttrs: false })

const index = computed(() => props.options.findIndex((option) => option.value === current.value))
const target = computed(() => (index.value >= 0 ? `translateX(${index.value * 100}%)` : null))
const highlight = useSpringHighlight(target)

function setHighlight(node: unknown) {
  highlight.value = node instanceof HTMLElement ? node : null
}
const width = computed(() => (props.options.length > 0 ? `${100 / props.options.length}%` : undefined))
const fallbackTab = computed(() => props.options.findIndex((option) => !option.disabled))

function select(option: RoundedToggleOption) {
  if (props.disabled || option.disabled) return
  current.value = option.value
}

function move(step: number) {
  const enabled = props.options.filter((option) => !option.disabled)
  if (!enabled.length) return
  const selected = enabled.findIndex((option) => option.value === current.value)
  const next = enabled[(selected + step + enabled.length) % enabled.length] ?? enabled[0]
  if (next) select(next)
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
    event.preventDefault()
    move(-1)
    return
  }
  if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
    event.preventDefault()
    move(1)
    return
  }
  roundedGroupBoundary(event)
}
</script>

<template>
  <div
    v-bind="$attrs"
    role="radiogroup"
    :aria-label="label"
    class="ef-rounded-toggle"
    :aria-disabled="disabled || undefined"
    @keydown="onKeydown"
  >
    <div
      :ref="setHighlight"
      aria-hidden="true"
      class="ef-rounded-toggle__highlight"
      :hidden="index < 0"
      :style="{ width, transform: target ?? undefined }"
    ></div>
    <button
      v-for="(option, optionIndex) in options"
      :key="option.value"
      type="button"
      role="radio"
      data-rounded-option=""
      class="ef-rounded-toggle__option"
      :data-checked="index === optionIndex ? '' : undefined"
      :aria-checked="index === optionIndex"
      :aria-label="option.ariaLabel"
      :disabled="disabled || option.disabled"
      :tabindex="index === optionIndex || (index < 0 && fallbackTab === optionIndex) ? 0 : -1"
      @click="select(option)"
    >
      <span v-if="option.icon || $slots.icon" aria-hidden="true" class="ef-rounded-toggle__icon">
        <slot name="icon" :option="option">{{ option.icon }}</slot>
      </span>
      <span class="ef-rounded-toggle__label"><slot name="label" :option="option">{{ option.label }}</slot></span>
    </button>
    <input v-if="name" type="hidden" :name="name" :form="form" :value="current ?? ''" :required="required" />
  </div>
</template>
