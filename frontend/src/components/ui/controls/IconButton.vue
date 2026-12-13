<script setup lang="ts">
withDefaults(defineProps<{
  label: string
  variant?: 'plain' | 'floating' | 'accent' | 'inverse' | 'control'
  size?: 'sm' | 'md' | 'lg'
  pressed?: boolean
  disabled?: boolean
}>(), { variant: 'plain', size: 'md', pressed: undefined })

const styles = {
  plain: 'border border-transparent bg-surface-raised text-ink hover:bg-surface-muted active:bg-line',
  control: 'border border-line bg-button text-on-button shadow-xs hover:bg-button-hover hover:text-on-button active:bg-button-pressed active:text-on-button',
  floating: 'border border-line bg-surface-raised text-ink shadow-sm hover:bg-surface-muted',
  accent: 'border border-transparent bg-action text-on-action shadow-xs hover:bg-action-pressed',
  inverse: 'border border-line-strong bg-surface-inverse text-ink-inverse hover:bg-control hover:text-action',
}
const sizes = {
  sm: 'size-8 text-sm [&_svg]:size-4',
  md: 'size-10 text-base [&_svg]:size-5',
  lg: 'size-12 text-lg [&_svg]:size-6',
}
</script>

<template>
  <button
    type="button"
    :aria-label="label"
    :data-size="size"
    :title="label"
    :aria-pressed="pressed"
    :disabled="disabled"
    :class="[styles[variant], sizes[size]]"
    class="inline-grid shrink-0 place-items-center rounded-sm p-0 leading-none transition-colors duration-(--duration-fast) ease-standard disabled:cursor-not-allowed disabled:opacity-45"
  >
    <slot />
  </button>
</template>
