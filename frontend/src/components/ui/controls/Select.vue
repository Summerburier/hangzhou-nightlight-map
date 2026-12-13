<script setup lang="ts" generic="T extends string | number">
import { computed } from 'vue'
import {
  SelectContent,
  SelectItem,
  SelectItemIndicator,
  SelectItemText,
  SelectPortal,
  SelectRoot,
  SelectTrigger,
  SelectValue,
  SelectViewport,
} from 'reka-ui'

const props = withDefaults(defineProps<{
  items?: readonly { value: T; label: string; disabled?: boolean }[]
  placeholder?: string
  multiple?: boolean
  invalid?: boolean
  disabled?: boolean
  label?: string
  name?: string
  required?: boolean
  size?: 'sm' | 'md' | 'lg'
  variant?: 'sunken' | 'outline'
  panelVariant?: 'plain' | 'strong'
}>(), { size: 'md', variant: 'sunken', panelVariant: 'plain' })

const value = defineModel<T | T[] | null>()
const key = (item: T) => typeof item + ':' + String(item)

const open = defineModel<boolean>('open')
const encoded = computed(() => {
  if (props.multiple) return Array.isArray(value.value) ? value.value.map(key) : []
  return value.value != null && !Array.isArray(value.value) ? key(value.value) : undefined
})
const selected = computed(() => props.items?.filter((item) => Array.isArray(value.value) && value.value.includes(item.value)) ?? [])

function select(next: unknown) {
  if (props.multiple) {
    const keys = Array.isArray(next) ? next : []
    value.value = keys.flatMap((entry) => props.items?.find((item) => key(item.value) === entry)?.value ?? [])
    return
  }
  value.value = props.items?.find((item) => key(item.value) === next)?.value ?? null
}
</script>

<template>
  <SelectRoot
    v-if="items"
    v-model:open="open"
    :model-value="encoded"
    :multiple="multiple"
    :name="name"
    :required="required"
    :disabled="disabled"
    @update:model-value="select"
  >
    <SelectTrigger
      class="group relative flex w-full min-w-0 items-center justify-between gap-2 px-3 text-left text-ink transition-colors duration-(--duration-fast) ease-standard focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus disabled:cursor-not-allowed disabled:border-line disabled:text-ink-disabled"
      :class="[
        variant === 'outline'
          ? 'border border-line-strong bg-surface hover:not-focus-visible:border-ink-secondary before:pointer-events-none before:absolute before:-inset-px before:border before:border-ink before:[clip-path:inset(0_100%_0_0)] before:transition-[clip-path] before:duration-(--duration-fast) before:ease-standard before:content-[\'\'] focus-visible:before:[clip-path:inset(0)] focus-visible:before:duration-(--duration-base) focus-visible:before:ease-exit data-[state=open]:before:[clip-path:inset(0)] data-[state=open]:before:duration-(--duration-base) data-[state=open]:before:ease-exit'
          : 'border-b-2 border-line-strong bg-surface-sunken hover:not-focus-visible:border-ink-secondary before:pointer-events-none before:absolute before:inset-x-0 before:-bottom-[2px] before:h-[2px] before:origin-left before:scale-x-0 before:bg-ink before:transition-transform before:duration-(--duration-fast) before:ease-standard before:content-[\'\'] focus-visible:before:scale-x-100 focus-visible:before:duration-(--duration-base) focus-visible:before:ease-exit data-[state=open]:before:scale-x-100 data-[state=open]:before:duration-(--duration-base) data-[state=open]:before:ease-exit',
        { sm: 'h-8 text-sm', md: 'h-10 text-base', lg: 'h-14 text-lg' }[size],
        invalid && 'border-danger!',
      ]"
      :aria-label="label"
      :aria-invalid="invalid || undefined"
    >
      <span v-if="multiple && selected.length" class="flex min-w-0 flex-1 items-center gap-2">
        <span class="min-w-0 truncate">
          {{ selected.map((item) => item.label).join('、') }}
        </span>
        <span v-if="selected.length > 1" class="shrink-0 font-tech text-xs text-ink-secondary tabular-nums">
          {{ selected.length }} 项
        </span>
      </span>
      <SelectValue v-else :placeholder="placeholder ?? '请选择'" class="min-w-0 flex-1 truncate data-[placeholder]:text-ink-tertiary" />
      <span
        class="flex shrink-0 rotate-90 text-ink-secondary transition-transform duration-(--duration-fast) ease-standard group-disabled:text-ink-disabled group-data-[state=open]:-rotate-90"
        aria-hidden="true"
      >
        <svg class="size-3" viewBox="0 0 12 12" fill="currentColor">
          <path d="M4 2.5 9 6 4 9.5Z" />
        </svg>
      </span>
    </SelectTrigger>

    <SelectPortal>
      <SelectContent
        position="popper"
        align="start"
        :side-offset="4"
        :data-theme="panelVariant === 'strong' ? 'dark' : undefined"
        :data-variant="panelVariant"
        class="relative z-(--z-overlay) max-h-[min(var(--reka-select-content-available-height),20rem)] min-w-[max(10rem,var(--reka-select-trigger-width))] max-w-[calc(100vw-24px)] border border-line bg-surface-raised py-1 text-ink shadow-sm before:pointer-events-none before:absolute before:-top-px before:-left-px before:z-1 before:h-[7px] before:w-1/2 before:origin-left before:bg-action before:[clip-path:polygon(0_0,100%_0,100%_3px,36px_3px,32px_100%,28px_3px,0_3px)] before:content-[''] data-[state=closed]:animate-fade-out data-[state=open]:animate-menu-in data-[state=open]:before:animate-wipe"
      >
        <SelectViewport class="atlas-scroll max-h-[min(var(--reka-select-content-available-height),19.5rem)] overflow-y-auto">
          <SelectItem
            v-for="item in items"
            :key="key(item.value)"
            :value="key(item.value)"
            :disabled="item.disabled"
            class="relative flex min-h-9 cursor-default items-center justify-between gap-3 px-3 py-1.5 text-sm select-none focus-visible:-outline-offset-2 focus-visible:outline-2 focus-visible:outline-focus data-[disabled]:text-ink-disabled data-[highlighted]:not-data-[state=checked]:bg-ink/5 data-[highlighted]:outline-none"
            :class="panelVariant === 'strong'
              ? 'data-[state=checked]:bg-action data-[state=checked]:font-medium data-[state=checked]:text-on-action'
              : 'data-[state=checked]:bg-surface-muted data-[state=checked]:font-medium data-[state=checked]:before:absolute data-[state=checked]:before:inset-y-0 data-[state=checked]:before:left-0 data-[state=checked]:before:w-[3px] data-[state=checked]:before:bg-ink data-[state=checked]:before:content-[\'\']'"
          >
            <SelectItemText class="min-w-0 flex-1 truncate">{{ item.label }}</SelectItemText>
            <SelectItemIndicator aria-hidden="true" class="font-tech text-xs text-accent-ink">✓</SelectItemIndicator>
          </SelectItem>
        </SelectViewport>
      </SelectContent>
    </SelectPortal>
  </SelectRoot>

  <select
    v-else
    v-model="value"
    class="w-full appearance-none border border-line-strong bg-surface px-3 pr-8 text-ink"
    :class="{ sm: 'h-8 text-sm', md: 'h-10 text-base', lg: 'h-14 text-lg' }[size]"
    :multiple="multiple"
    :disabled="disabled"
    :name="name"
    :required="required"
    :aria-label="label"
    :aria-invalid="invalid || undefined"
  >
    <slot />
  </select>
</template>
