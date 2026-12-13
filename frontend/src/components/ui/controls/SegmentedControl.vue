<script setup lang="ts" generic="T extends string">
import { nextTick, onMounted, onUnmounted, provide, ref, toRef, useId, watch } from 'vue'
import Segment from './Segment.vue'
import { segmentGroupKey } from '../context'

const props = withDefaults(defineProps<{
  items?: readonly { id: T; name: string; disabled?: boolean }[]
  label: string
  name?: string
  disabled?: boolean
  required?: boolean
  invalid?: boolean
  size?: 'sm' | 'md' | 'lg'
  variant?: 'sunken' | 'outline'
}>(), { size: 'md', variant: 'sunken' })

const value = defineModel<T>()
const fieldName = props.name ?? useId()
const root = ref<HTMLElement>()
const indicator = ref<HTMLElement>()
let observer: ResizeObserver | undefined

function measure() {
  const current = root.value?.querySelector<HTMLElement>('[data-segment][data-selected]')
  if (!indicator.value) return
  const style = indicator.value.style
  style.opacity = current ? '1' : '0'
  if (!current) return
  style.width = `${current.offsetWidth}px`
  style.transform = `translateX(${current.offsetLeft}px)`
}

watch([value, () => props.items, () => props.size], async () => {
  await nextTick()
  measure()
}, { immediate: true })

onMounted(() => {
  measure()
  if (!root.value || typeof ResizeObserver === 'undefined') return
  observer = new ResizeObserver(measure)
  observer.observe(root.value)
  root.value.querySelectorAll('[data-segment]').forEach((segment) => observer?.observe(segment))
})

onUnmounted(() => observer?.disconnect())

provide(segmentGroupKey, {
  name: fieldName,
  value,
  disabled: toRef(props, 'disabled'),
  required: toRef(props, 'required'),
  select(next) { value.value = next as T },
})
</script>

<template>
  <div
    ref="root"
    class="group relative isolate inline-grid w-full max-w-full auto-cols-fr grid-flow-col p-0.5 text-ink transition-colors duration-(--duration-fast) ease-standard"
    :class="[
      variant === 'outline'
        ? 'border border-line-strong bg-surface'
        : 'border-b-2 border-line-strong bg-surface-sunken',
      { sm: 'h-8 text-xs', md: 'h-10 text-sm', lg: 'h-14 text-base' }[size],
      invalid && 'border-danger!',
    ]"
    :data-size="size"
    role="radiogroup"
    :aria-label="label"
    :aria-invalid="invalid || undefined"
  >
    <span
      ref="indicator"
      class="pointer-events-none absolute inset-y-0.5 left-0 -z-1 bg-surface-inverse opacity-0 [transition:transform_260ms_cubic-bezier(.2,.8,.2,1),width_260ms_cubic-bezier(.2,.8,.2,1),opacity_150ms_ease] motion-reduce:transition-none"
      aria-hidden="true"
    />
    <slot>
      <Segment v-for="item in items" :key="item.id" :value="item.id" :disabled="item.disabled">
        <slot name="item" :item="item">{{ item.name }}</slot>
      </Segment>
    </slot>
  </div>
</template>
