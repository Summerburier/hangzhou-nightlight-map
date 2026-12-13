<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useAttrs } from 'vue'

type SlotClass = string | ((isPrimary: boolean) => string)

const props = withDefaults(defineProps<{
  variant?: 'primary' | 'default'
  text?: string
  showIcon?: boolean
  iconPosition?: 'left' | 'right'
  loading?: boolean
  disabled?: boolean
  type?: 'button' | 'submit' | 'reset'
  classNames?: { button?: SlotClass; text?: SlotClass; icon?: SlotClass }
}>(), { variant: 'primary', text: '', showIcon: true, iconPosition: 'right', loading: false, disabled: false, type: 'button' })

const emit = defineEmits<{ click: [event: MouseEvent]; pointerenter: [event: PointerEvent]; pointerleave: [event: PointerEvent] }>()
defineOptions({ inheritAttrs: false })
const attrs = useAttrs()

const hoverColors = {
  primary: {
    enter: ['#2a272877', '#2a2728b5', '#2a272877', '#2a2728b5'],
    leave: ['#2a2728b5', '#2a2728', '#2a2728b5', '#2a2728'],
    enterBorder: ['#81807f', '#81807f', '#81807f', '#81807f'],
    leaveBorder: ['#81807f', '#81807f', '#81807f', '#81807f'],
  },
  default: {
    enter: ['#ececec77', '#e8e8e8b5', '#ececec77', '#e8e8e8b5'],
    leave: ['#e8e8e8b5', '#f2f1ef', '#e8e8e8b5', '#f2f1ef'],
    enterBorder: ['#a5a5a5', '#a5a5a5', '#a5a5a5', '#a5a5a5'],
    leaveBorder: ['#a5a5a5', '#a0a2a3', '#a5a5a5', '#a0a2a3'],
  },
} as const

const isPrimary = () => props.variant === 'primary'
const slotClass = (value: SlotClass | undefined) => (typeof value === 'function' ? value(isPrimary()) : value)
const busy = () => props.loading || Boolean(attrs['aria-busy'])

const reducedMotion = ref(false)
let media: MediaQueryList | undefined
let animation: Animation | null = null

function syncReduced() {
  reducedMotion.value = Boolean(media?.matches)
  if (props.disabled || props.loading || reducedMotion.value) {
    animation?.cancel()
    animation = null
  }
}

onMounted(() => {
  media = window.matchMedia?.('(prefers-reduced-motion: reduce)')
  syncReduced()
  media?.addEventListener('change', syncReduced)
})

onBeforeUnmount(() => {
  media?.removeEventListener('change', syncReduced)
  animation?.cancel()
})

function animateHover(event: PointerEvent, entering: boolean) {
  const button = event.currentTarget as HTMLButtonElement | null
  if (!button || props.disabled || props.loading || reducedMotion.value || event.defaultPrevented) return
  if (event.pointerType !== 'mouse' || typeof window.matchMedia !== 'function') return
  if (!window.matchMedia('(hover: hover) and (pointer: fine)').matches || typeof button.animate !== 'function') return
  animation?.cancel()
  const colors = hoverColors[props.variant]
  const backgrounds = entering ? colors.enter : colors.leave
  const borders = entering ? colors.enterBorder : colors.leaveBorder
  animation = button.animate(
    backgrounds.map((backgroundColor, index) => ({
      backgroundColor,
      boxShadow: `0 0 0 0.1em ${backgroundColor}, 0 0 0 0.1em ${borders[index]} inset`,
    })),
    { duration: 200, easing: 'ease-out' },
  )
}

function handleClick(event: MouseEvent) {
  if (props.disabled || props.loading) {
    event.preventDefault()
    return
  }
  emit('click', event)
}
</script>

<template>
  <button
    v-bind="$attrs"
    :type="type"
    :disabled="disabled"
    :aria-busy="busy() || undefined"
    :aria-disabled="busy() || undefined"
    :data-variant="variant"
    :data-icon-position="iconPosition"
    :data-loading="loading ? '' : undefined"
    class="ef-rounded-button"
    :class="slotClass(classNames?.button)"
    @click="handleClick"
    @pointerenter="(event) => { emit('pointerenter', event); animateHover(event, true) }"
    @pointerleave="(event) => { emit('pointerleave', event); animateHover(event, false) }"
  >
    <span v-if="showIcon && iconPosition === 'left'" aria-hidden="true" class="ef-rounded-button-icon mx-0.5" :class="slotClass(classNames?.icon)">
      <span v-if="loading" class="ef-rounded-button-spinner"></span>
      <slot v-else name="icon"></slot>
    </span>
    <span class="ef-rounded-button-text" :class="slotClass(classNames?.text)"><slot>{{ text }}</slot></span>
    <span v-if="showIcon && iconPosition === 'right'" aria-hidden="true" class="ef-rounded-button-icon mx-0.5" :class="slotClass(classNames?.icon)">
      <span v-if="loading" class="ef-rounded-button-spinner"></span>
      <slot v-else name="icon"></slot>
    </span>
  </button>
</template>
