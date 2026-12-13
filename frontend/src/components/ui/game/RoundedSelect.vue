<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, useAttrs, useId, watch } from 'vue'
import type { RoundedSelectOption } from './select-types'

const props = withDefaults(defineProps<{
  options: readonly RoundedSelectOption[]
  placeholder?: string
  name?: string
  form?: string
  required?: boolean
  disabled?: boolean
  invalid?: boolean
  defaultOpen?: boolean
  defaultValue?: string | null
  classNames?: {
    container?: string
    trigger?: string
    option?: string
    optionContainer?: string
    optionScrollArea?: string
  }
}>(), { disabled: false, invalid: false, required: false, defaultOpen: false })

const value = defineModel<string | null>()
const openModel = defineModel<boolean | undefined>('open')
const emit = defineEmits<{ change: [value: string]; 'open-change': [open: boolean] }>()
defineOptions({ inheritAttrs: false })
const attrs = useAttrs()
const listId = useId()

const internalValue = ref<string | null>(props.defaultValue ?? null)
const selectedValue = computed(() => (value.value !== undefined ? value.value : internalValue.value))
const internalOpen = ref(props.defaultOpen)
const expanded = computed(() => openModel.value ?? internalOpen.value)
const visibleOptions = computed(() => props.options.filter((option) => !option.hidden))
const selectedLabel = computed(() => {
  const option = props.options.find((item) => item.value === selectedValue.value)
  return option?.label ?? props.placeholder ?? ''
})

const container = ref<HTMLElement | null>(null)
const trigger = ref<HTMLButtonElement | null>(null)
const panel = ref<HTMLElement | null>(null)
const viewport = ref<HTMLElement | null>(null)
const scrollbar = ref<HTMLElement | null>(null)
const optionElements = ref<HTMLElement[]>([])

const mounted = ref(false)
const starting = ref(false)
const ending = ref(false)
const side = ref<'top' | 'bottom'>('bottom')
const anchorRect = ref<DOMRect>()
const highlighted = ref(-1)
const hovered = ref(false)
const pressed = ref(false)
const scrolling = ref(false)
const scrollTop = ref(0)
const scrollHeight = ref(0)
const clientHeight = ref(0)
const trackHeight = ref(0)

const positionStyle = computed(() => {
  const rect = anchorRect.value
  if (!rect) return {}
  const gap = 16
  const spaceBelow = window.innerHeight - rect.bottom + gap - 8
  const spaceAbove = rect.top - gap - 8
  const availableHeight = Math.max(120, side.value === 'bottom' ? spaceBelow : spaceAbove)
  const availableWidth = Math.max(rect.width, window.innerWidth - 16)
  const left = Math.max(8, Math.min(rect.left, window.innerWidth - rect.width - 8))
  return {
    position: 'fixed',
    left: `${left}px`,
    ...(side.value === 'bottom' ? { top: `${rect.bottom - gap}px` } : { bottom: `${window.innerHeight - rect.top - gap}px` }),
    '--anchor-width': `${rect.width}px`,
    '--anchor-height': `${rect.height}px`,
    '--available-width': `${availableWidth}px`,
    '--available-height': `${availableHeight}px`,
  }
})

const thumbStyle = computed(() => {
  const total = scrollHeight.value
  const visible = clientHeight.value
  if (!total || !visible || total <= visible) return { height: '100%' }
  const height = Math.max(20, (visible / total) * trackHeight.value)
  const maxTop = Math.max(0, trackHeight.value - height)
  const top = (scrollTop.value / (total - visible)) * maxTop
  return { height: `${height}px`, transform: `translateY(${top}px)` }
})

function setExpanded(next: boolean) {
  internalOpen.value = next
  openModel.value = next
  emit('open-change', next)
  if (!next) highlighted.value = -1
}

function measure() {
  const rect = trigger.value?.getBoundingClientRect()
  if (!rect) return
  anchorRect.value = rect
  const gap = 16
  const spaceBelow = window.innerHeight - rect.bottom + gap - 8
  const spaceAbove = rect.top - gap - 8
  side.value = spaceBelow >= 220 || spaceBelow >= spaceAbove ? 'bottom' : 'top'
}

function firstEnabled(fromEnd = false) {
  const list = visibleOptions.value
  const indexes = list.map((option, index) => (option.disabled ? -1 : index)).filter((index) => index >= 0)
  return fromEnd ? (indexes[indexes.length - 1] ?? -1) : (indexes[0] ?? -1)
}

function open() {
  if (props.disabled) return
  measure()
  setExpanded(true)
}

function close(restore = true) {
  if (!expanded.value) return
  setExpanded(false)
  if (restore) nextTick(() => trigger.value?.focus({ preventScroll: true }))
}

function toggle() {
  if (expanded.value) close()
  else open()
}

function choose(option: RoundedSelectOption) {
  if (props.disabled || option.disabled) return
  internalValue.value = option.value
  value.value = option.value
  emit('change', option.value)
  close()
}

function isDisabled(option: RoundedSelectOption) {
  return props.disabled || Boolean(option.disabled)
}

function moveHighlight(step: number) {
  const list = visibleOptions.value
  if (!list.length) return
  let index = highlighted.value
  for (let count = 0; count < list.length; count += 1) {
    index = (index + step + list.length) % list.length
    const option = list[index]
    if (option && !isDisabled(option)) {
      highlighted.value = index
      nextTick(() => optionElements.value[index]?.focus({ preventScroll: true }))
      return
    }
  }
}

function setHighlight(index: number) {
  const option = visibleOptions.value[index]
  if (!option || isDisabled(option)) return
  highlighted.value = index
}

function onTriggerKeydown(event: KeyboardEvent) {
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp' || event.key === 'Enter' || event.key === ' ') {
    event.preventDefault()
    open()
  }
}

function onListKeydown(event: KeyboardEvent) {
  if (event.key === 'ArrowDown') {
    event.preventDefault()
    moveHighlight(1)
    return
  }
  if (event.key === 'ArrowUp') {
    event.preventDefault()
    moveHighlight(-1)
    return
  }
  if (event.key === 'Home' || event.key === 'End') {
    event.preventDefault()
    highlighted.value = firstEnabled(event.key === 'End')
    nextTick(() => optionElements.value[highlighted.value]?.focus({ preventScroll: true }))
    return
  }
  if (event.key === 'Enter' || event.key === ' ') {
    event.preventDefault()
    const option = visibleOptions.value[highlighted.value]
    if (option) choose(option)
    return
  }
  if (event.key === 'Escape') {
    event.preventDefault()
    close()
    return
  }
  if (event.key === 'Tab') close(false)
}

function onDocumentPointerDown(event: PointerEvent) {
  const target = event.target as Node | null
  if (!target) return
  if (container.value?.contains(target) || panel.value?.contains(target)) return
  close(false)
}

function onScroll() {
  const node = viewport.value
  if (!node) return
  scrollTop.value = node.scrollTop
  scrollHeight.value = node.scrollHeight
  clientHeight.value = node.clientHeight
  scrolling.value = true
  window.clearTimeout(scrollTimer)
  scrollTimer = window.setTimeout(() => { scrolling.value = false }, 200)
}

let closeTimer: number | undefined
let scrollTimer: number | undefined

watch(expanded, async (next, previous) => {
  if (next) {
    window.clearTimeout(closeTimer)
    ending.value = false
    mounted.value = true
    starting.value = true
    measure()
    const list = visibleOptions.value
    const selected = list.findIndex((option) => option.value === selectedValue.value && !option.disabled)
    highlighted.value = selected >= 0 ? selected : firstEnabled()
    document.addEventListener('pointerdown', onDocumentPointerDown, true)
    window.addEventListener('resize', measure)
    window.addEventListener('scroll', measure, { passive: true })
    await nextTick()
    measure()
    requestAnimationFrame(() => { starting.value = false })
    nextTick(() => {
      const node = viewport.value
      if (node) {
        scrollTop.value = node.scrollTop
        scrollHeight.value = node.scrollHeight
        clientHeight.value = node.clientHeight
      }
      trackHeight.value = scrollbar.value?.clientHeight ?? 0
      optionElements.value[highlighted.value]?.focus({ preventScroll: true })
    })
    return
  }
  if (!previous || !mounted.value) return
  document.removeEventListener('pointerdown', onDocumentPointerDown, true)
  window.removeEventListener('resize', measure)
  window.removeEventListener('scroll', measure)
  ending.value = true
  closeTimer = window.setTimeout(() => {
    mounted.value = false
    ending.value = false
  }, 160)
}, { immediate: true })

watch(() => props.disabled, (next) => { if (next) close(false) })

onBeforeUnmount(() => {
  window.clearTimeout(closeTimer)
  window.clearTimeout(scrollTimer)
  document.removeEventListener('pointerdown', onDocumentPointerDown, true)
  window.removeEventListener('resize', measure)
  window.removeEventListener('scroll', measure)
})
</script>

<template>
  <div
    ref="container"
    :class="['ef-rounded-select', classNames?.container, attrs.class]"
    :data-invalid="invalid ? '' : undefined"
  >
    <button
      ref="trigger"
      type="button"
      :id="attrs.id as string | undefined"
      class="ef-rounded-select-trigger"
      :class="classNames?.trigger"
      :name="name"
      :form="form"
      :disabled="disabled"
      :aria-label="attrs['aria-label'] as string | undefined"
      :aria-describedby="attrs['aria-describedby'] as string | undefined"
      :aria-invalid="invalid || undefined"
      :aria-haspopup="'listbox'"
      :aria-expanded="expanded"
      :aria-controls="expanded ? listId : undefined"
      :data-invalid="invalid ? '' : undefined"
      @click="toggle"
      @keydown="onTriggerKeydown"
      @pointerenter="(event) => { hovered = event.pointerType !== 'touch' }"
      @pointerleave="hovered = false; pressed = false"
      @pointerdown="(event) => { pressed = event.button === 0 }"
      @pointerup="pressed = false"
      @pointercancel="pressed = false"
    >
      <span class="ef-rounded-select-value">{{ selectedLabel }}</span>
      <span class="ef-rounded-select-chevron" :data-popup-open="expanded ? '' : undefined">
        <svg aria-hidden="true" viewBox="0 0 1024 1024" width="0.6em" height="0.6em" fill="currentColor">
          <path d="M957.056 338.624C951.84 327.296 940.512 320 928 320H96c-12.512 0-23.84 7.296-29.088 18.624-5.216 11.36-3.328 24.704 4.768 34.208l416 485.344c6.08 7.104 14.944 11.2 24.288 11.2s18.208-4.096 24.288-11.2l416-485.344c8.096-9.472 9.952-22.88 4.768-34.208Z" />
        </svg>
      </span>
    </button>

    <input v-if="name" type="hidden" :name="name" :form="form" :value="selectedValue ?? ''" :required="required" />

    <Teleport to="body">
      <div
        v-if="mounted"
        ref="panel"
        class="ef-rounded-select-positioner"
        :data-side="side"
        :style="positionStyle"
        @keydown="onListKeydown"
      >
        <div
          aria-hidden="true"
          class="ef-rounded-select-trigger ef-rounded-select-mirror"
          :class="classNames?.trigger"
          :data-invalid="invalid ? '' : undefined"
          :data-hovered="hovered ? '' : undefined"
          :data-pressed="pressed ? '' : undefined"
        >
          <span class="ef-rounded-select-value">{{ selectedLabel }}</span>
          <span class="ef-rounded-select-chevron" :data-popup-open="expanded ? '' : undefined">
            <svg aria-hidden="true" viewBox="0 0 1024 1024" width="0.6em" height="0.6em" fill="currentColor">
              <path d="M957.056 338.624C951.84 327.296 940.512 320 928 320H96c-12.512 0-23.84 7.296-29.088 18.624-5.216 11.36-3.328 24.704 4.768 34.208l416 485.344c6.08 7.104 14.944 11.2 24.288 11.2s18.208-4.096 24.288-11.2l416-485.344c8.096-9.472 9.952-22.88 4.768-34.208Z" />
            </svg>
          </span>
        </div>
        <div
          :id="listId"
          role="listbox"
          :aria-label="attrs['aria-label'] as string | undefined"
          class="ef-rounded-select-popup"
          :class="classNames?.optionContainer"
          :data-side="side"
          :data-starting-style="starting ? '' : undefined"
          :data-ending-style="ending ? '' : undefined"
        >
          <div class="ef-rounded-select-scroll-area" :class="classNames?.optionScrollArea">
            <div ref="viewport" class="ef-rounded-select-viewport" @scroll="onScroll">
              <div
                v-for="(option, index) in visibleOptions"
                :key="option.value"
                ref="optionElements"
                role="option"
                class="ef-rounded-select-option"
                :class="classNames?.option"
                :aria-selected="option.value === selectedValue"
                :aria-disabled="isDisabled(option) || undefined"
                :tabindex="index === highlighted ? 0 : -1"
                :data-selected="option.value === selectedValue ? '' : undefined"
                :data-highlighted="index === highlighted ? '' : undefined"
                :data-disabled="isDisabled(option) ? '' : undefined"
                @click="choose(option)"
                @pointerenter="setHighlight(index)"
              >
                <span v-if="option.left != null || $slots['option-left']" class="ef-rounded-select-left">
                  <slot name="option-left" :option="option" :selected="option.value === selectedValue">{{ option.left }}</slot>
                </span>
                <span class="ef-rounded-select-option-label">
                  <slot name="option" :option="option" :selected="option.value === selectedValue">{{ option.label }}</slot>
                </span>
                <span v-if="option.right != null || $slots['option-right']" class="ef-rounded-select-right">
                  <slot name="option-right" :option="option" :selected="option.value === selectedValue">{{ option.right }}</slot>
                </span>
                <span class="ef-rounded-select-check">
                  <svg v-if="option.value === selectedValue" aria-hidden="true" width="0.85em" height="0.85em" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3">
                    <polyline points="20 6 9 17 4 12" />
                  </svg>
                </span>
              </div>
            </div>
            <div
              ref="scrollbar"
              class="ef-rounded-select-scrollbar"
              :data-hovering="hovered ? '' : undefined"
              :data-scrolling="scrolling ? '' : undefined"
            >
              <div class="ef-rounded-select-thumb" :style="thumbStyle"></div>
            </div>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>
