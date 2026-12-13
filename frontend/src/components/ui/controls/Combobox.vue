<script setup lang="ts">
import { computed, ref } from 'vue'
import { ComboboxAnchor, ComboboxContent, ComboboxGroup, ComboboxInput, ComboboxItem, ComboboxItemIndicator, ComboboxLabel, ComboboxPortal, ComboboxRoot, ComboboxTrigger, ComboboxViewport } from 'reka-ui'

interface Option { value: string; label: string; keywords?: readonly string[]; disabled?: boolean }
interface Group { label: string; items: readonly Option[] }
const props = withDefaults(defineProps<{
  label?: string; items: readonly Option[] | readonly Group[]; placeholder?: string
  disabled?: boolean; name?: string; required?: boolean; invalid?: boolean; multiple?: boolean
  filter?: boolean; loading?: boolean; loadingText?: string; emptyText?: string
  clearLabel?: string; toggleLabel?: string; removeLabel?: (label: string) => string
  size?: 'sm' | 'md' | 'lg'; variant?: 'sunken' | 'outline'; panelVariant?: 'plain' | 'strong'
}>(), { filter: true, size: 'md', variant: 'sunken', panelVariant: 'plain', loadingText: '正在查找…', emptyText: '没有匹配的选项', clearLabel: '清除选择', toggleLabel: '展开选项' })
const value = defineModel<string | string[] | null>()
const open = defineModel<boolean>('open')
const emit = defineEmits<{ inputValueChange: [string] }>()
const query = ref('')
const groups = computed<Group[]>(() => props.items.length && 'items' in props.items[0]! ? [...props.items as readonly Group[]] : [{ label: '', items: props.items as readonly Option[] }])
const labels = computed(() => new Map(groups.value.flatMap((group) => group.items.map((item) => [item.value, item.label] as const))))
const shown = computed(() => groups.value.map((group) => ({
  ...group, items: group.items.filter((item) => !props.filter || [item.label, ...(item.keywords ?? [])].some((text) => text.toLocaleLowerCase().includes(query.value.trim().toLocaleLowerCase()))),
})).filter((group) => group.items.length))
const selected = computed(() => Array.isArray(value.value) ? value.value : value.value == null ? [] : [value.value])

function update(next: unknown) {
  value.value = props.multiple ? (Array.isArray(next) ? next.filter((item): item is string => typeof item === 'string') : []) : typeof next === 'string' ? next : null
  if (props.multiple && query.value.trim()) {
    query.value = ''
    emit('inputValueChange', '')
    open.value = false
  }
}

function search(next: string) {
  query.value = next
  emit('inputValueChange', next)
}

function clear() {
  value.value = props.multiple ? [] : null
  search('')
}
</script>

<template>
  <ComboboxRoot
    v-model:open="open" :model-value="value ?? undefined" :multiple="multiple" :disabled="disabled"
    :name="name" :required="required" ignore-filter @update:model-value="update" @update:open="(expanded) => { if (!expanded) query = '' }"
  >
    <ComboboxAnchor class="flex flex-wrap items-center gap-1 bg-surface px-2 focus-within:border-focus"
      :class="[variant === 'outline' ? 'border border-rule' : 'border-b-2 border-rule bg-black', { 'border-red-500': invalid }, { sm: 'min-h-8', md: 'min-h-10', lg: 'min-h-14' }[size]]">
      <template v-if="multiple">
        <span v-for="item in selected" :key="item" class="inline-flex items-center gap-1 bg-surface-raised px-1.5 text-sm">
          {{ labels.get(item) ?? item }}
          <button type="button" class="border-0 bg-transparent" :disabled="disabled" :aria-label="removeLabel?.(labels.get(item) ?? item) ?? '移除 ' + (labels.get(item) ?? item)" @click="value = selected.filter((entry) => entry !== item)">×</button>
        </span>
      </template>
      <ComboboxInput class="min-w-24 flex-1 border-0 bg-transparent py-1 outline-none" :display-value="(item) => typeof item === 'string' ? labels.get(item) ?? item : ''"
        :aria-label="label" :aria-invalid="invalid || undefined" :placeholder="placeholder" @input="search(($event.target as HTMLInputElement).value)" />
      <button v-if="selected.length" type="button" class="border-0 bg-transparent" :aria-label="clearLabel" :disabled="disabled" @click="clear">×</button>
      <ComboboxTrigger class="border-0 bg-transparent" :aria-label="toggleLabel">⌄</ComboboxTrigger>
    </ComboboxAnchor>
    <ComboboxPortal>
      <ComboboxContent
        position="popper" align="start" :side-offset="5"
        class="z-[35] max-h-[var(--reka-select-content-available-height)] min-w-[max(10rem,var(--reka-select-trigger-width))] max-w-[calc(100vw-24px)] border border-rule bg-surface-raised py-1 text-ink shadow-[0_6px_20px_#0006] before:absolute before:-top-px before:-left-px before:z-[1] before:h-[7px] before:w-1/2 before:origin-left before:[transform:scaleX(0)] before:bg-signal before:content-[''] before:[clip-path:polygon(0_0,100%_0,100%_3px,36px_3px,32px_100%,28px_3px,0_3px)] data-[state=open]:animate-menu-in data-[state=open]:before:animate-wipe data-[state=closed]:animate-fade-out"
        :class="panelVariant === 'strong' ? 'bg-[#1f1f1f] text-[#f5f5f5]' : ''"
        :data-variant="panelVariant"
      >
        <ComboboxViewport>
          <p v-if="loading || shown.length === 0" role="status" class="px-3 py-2 text-sm text-ink-muted">{{ loading ? loadingText : emptyText }}</p>
          <ComboboxGroup v-for="(group, index) in shown" :key="index">
            <ComboboxLabel v-if="group.label" class="px-3 py-1 text-xs text-ink-muted">{{ group.label }}</ComboboxLabel>
            <ComboboxItem
              v-for="item in group.items" :key="item.value" :value="item.value" :disabled="item.disabled"
              class="flex min-h-9 cursor-default items-center justify-between gap-3 border-l-[3px] border-l-transparent px-3 py-1 text-sm data-[highlighted]:bg-[color-mix(in_srgb,currentColor_8%,transparent)] data-[highlighted]:outline-none data-[disabled]:opacity-40"
              :class="panelVariant === 'strong' ? 'data-[state=checked]:border-l-transparent data-[state=checked]:bg-signal data-[state=checked]:text-[#191919]' : 'data-[state=checked]:border-l-current data-[state=checked]:bg-[#282828] data-[state=checked]:font-semibold'"
            >
              {{ item.label }} <ComboboxItemIndicator aria-hidden="true">✓</ComboboxItemIndicator>
            </ComboboxItem>
          </ComboboxGroup>
        </ComboboxViewport>
      </ComboboxContent>
    </ComboboxPortal>
  </ComboboxRoot>
</template>
