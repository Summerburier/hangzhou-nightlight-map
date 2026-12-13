<script setup lang="ts">
import { useSlots } from 'vue'

const props = withDefaults(defineProps<{
  variant?: 'control' | 'action' | 'light' | 'back' | 'text' | 'danger'
  size?: 'sm' | 'md' | 'lg'
  type?: 'button' | 'submit' | 'reset'
  href?: string
  disabled?: boolean
  loading?: boolean
  loadingText?: string
  block?: boolean
  /** Equal-width grid cells supply the available width. */
  gridCell?: boolean
  /** Multi-line entries keep the template minimum height and grow with the content. */
  multiline?: boolean
}>(), { variant: 'control', size: 'md', type: 'button' })

const slots = useSlots()

const sizeClass = {
  sm: 'min-h-8 gap-1.5 text-sm',
  md: 'min-h-10 gap-2 text-base',
  lg: 'min-h-14 gap-2.5 text-lg',
}
const plainPadding = {
  sm: 'min-w-16 px-3.5',
  md: 'min-w-24 px-5',
  lg: 'min-w-40 px-7',
}
const dividerSize = { sm: 'h-3', md: 'h-3.5', lg: 'h-4' }

const variants = {
  control: 'bg-button text-on-button shadow-xs hover:bg-button-hover hover:text-on-button active:bg-button-pressed active:text-on-button',
  danger: 'bg-alert-fill text-white shadow-xs hover:bg-alert-fill-hover active:bg-alert-fill-pressed',
  light: 'dot-grid bg-neutral-100 text-neutral-900 shadow-xs [--dot-color:color-mix(in_srgb,var(--color-neutral-900)_8%,transparent)] [--dot-gap:4px] [--dot-size:0.5px] hover:bg-neutral-50 active:bg-neutral-200',
  action: 'bg-action text-on-action shadow-md active:bg-action-pressed',
  back: 'hatch hatch-mid bg-control text-white shadow-xs hover:bg-neutral-600 active:bg-control-pressed',
  text: 'border-b border-current bg-transparent text-ink active:text-ink-secondary',
}
</script>

<template>
  <component
    :is="href ? 'a' : 'button'"
    :type="href ? undefined : type"
    :href="href && !disabled && !loading ? href : undefined"
    :disabled="href ? undefined : disabled || loading"
    :aria-disabled="href && (disabled || loading) ? true : undefined"
    :aria-busy="loading || undefined"
    :tabindex="href && (disabled || loading) ? -1 : undefined"
    :data-variant="variant"
    :data-size="size"
    :class="[
      variant === 'text' ? '' : 'rounded-sm',
      variant === 'text' ? '' : gridCell ? 'w-full min-w-0 px-1' : plainPadding[size],
      sizeClass[size],
      multiline ? 'whitespace-normal leading-normal py-3' : 'whitespace-nowrap leading-none',
      disabled ? (variant === 'text' ? 'cursor-not-allowed text-ink-disabled' : 'cursor-not-allowed bg-disabled text-on-disabled') : variants[variant],
      { 'flex w-full': block, 'pointer-events-none': loading },
    ]"
    class="group relative inline-flex shrink-0 items-center justify-center font-medium select-none no-underline transition-colors duration-(--duration-fast) ease-standard"
  >
    <span v-if="loading" aria-hidden="true" class="size-3 animate-spin border-2 border-current border-r-transparent rounded-full motion-reduce:animate-none"></span>
    <slot v-else-if="slots['icon-start']" name="icon-start" />
    <svg v-else-if="variant === 'back'" class="size-3.5 shrink-0" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
      <path d="M10 3 5 8l5 5" />
    </svg>
    <span
      v-if="(slots['icon-start'] || variant === 'back') && variant !== 'text'"
      aria-hidden="true"
      class="w-px shrink-0 bg-current opacity-30"
      :class="dividerSize[size]"
    ></span>
    <span v-if="loading && loadingText">{{ loadingText }}</span>
    <slot v-else />
    <slot v-if="!loading && slots['icon-end']" name="icon-end" />
    <svg
      v-else-if="!loading && variant === 'text'"
      class="size-3.5 shrink-0 transition-[translate] duration-(--duration-base) ease-standard group-hover:translate-x-0.5 group-hover:translate-y-0.5"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      stroke-width="1.8"
      aria-hidden="true"
    >
      <path d="M5 5h6v6M11 5 4.5 11.5" />
    </svg>
  </component>
</template>
