<script setup lang="ts">
import { computed } from 'vue'
import ItemIcon from './ItemIcon.vue'
import { EMPTY_ITEM_ICON_LAYERS, type ItemIconLayers } from './item-icon'

const props = withDefaults(defineProps<{
  kind: 'weapon' | 'item' | 'enemy'
  name: string
  imageUrl: string
  rarity: number
  variant?: 'banner' | 'inventory'
  count?: number
  showName?: boolean
  icon?: ItemIconLayers
  fallback?: string
}>(), { variant: 'banner', count: 0, showName: true })

const inventory = computed(() => props.variant === 'inventory')
const layers = computed<ItemIconLayers>(() => ({
  ...EMPTY_ITEM_ICON_LAYERS,
  ...props.icon,
  iconUrl: props.imageUrl,
}))
const renderedName = computed(() => props.name || '—')

function nameFontSize(name: string) {
  let em = 0
  for (const character of name) {
    em += (character.codePointAt(0) ?? 0) < 0x2e80 ? 0.5 : 1
  }
  return em > 0 ? `clamp(9px, calc(100cqw / ${em}), 14px)` : undefined
}
</script>

<template>
  <div class="ef-item-card-tile">
    <span aria-hidden="true" class="ef-item-card-background"></span>
    <div class="ef-item-card-art">
      <ItemIcon
        :layers="layers"
        :alt="name"
        class="ef-item-card-icon"
        :fallback="fallback ?? 'NO IMAGE'"
      >
        <template v-if="$slots.image" #image="props"><slot name="image" v-bind="props" /></template>
        <template v-if="$slots.fallback" #fallback><slot name="fallback" /></template>
      </ItemIcon>
    </div>
    <div v-if="$slots.badges" class="ef-item-card-badges"><slot name="badges" /></div>
    <div class="ef-item-card-strip">
      <span aria-hidden="true" class="ef-item-card-edge"></span>
      <div class="ef-item-card-strip-content">
        <span v-if="inventory" class="ef-item-card-count">
          <slot name="count" :count="count">{{ count > 0 ? count : '\u00a0' }}</slot>
        </span>
        <span v-else class="ef-item-card-name" :style="{ fontSize: nameFontSize(name) }" :title="name">
          <slot name="name" :name="name">{{ showName ? renderedName : '\u00a0' }}</slot>
        </span>
      </div>
    </div>
  </div>
</template>
