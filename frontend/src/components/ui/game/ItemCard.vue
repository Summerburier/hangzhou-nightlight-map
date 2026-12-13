<script setup lang="ts">
import { computed, type CSSProperties } from 'vue'
import ItemCardTile from './ItemCardTile.vue'
import type { ItemIconLayers } from './item-icon'
import type { ItemCardKind, ItemCardSelectionAction, ItemCardVariant } from './item-card-types'

const props = withDefaults(defineProps<{
  kind: ItemCardKind
  name: string
  imageUrl: string
  rarity: number
  itemId?: string
  href?: string
  variant?: ItemCardVariant
  count?: number
  showName?: boolean
  className?: string
  style?: CSSProperties
  icon?: ItemIconLayers
  action?: ItemCardSelectionAction
  ariaLabel?: string
  fallback?: string
}>(), { variant: 'banner', count: 0, showName: true })

const KIND_LABEL = { weapon: '武器', item: '物品', enemy: '敌人' } as const

const item = computed(() => props.kind === 'weapon' || props.kind === 'item' || props.kind === 'enemy')
const itemKind = computed(() => props.kind as 'weapon' | 'item' | 'enemy')
const label = computed(() => props.ariaLabel || props.name || (props.kind === '' ? '' : KIND_LABEL[props.kind]))
const hasRarity = computed(() => Number.isFinite(props.rarity) && props.rarity > 0 && (props.icon?.iconShowRarity ?? true))
const inventory = computed(() => props.variant === 'inventory')
const rarityValue = computed(() => Math.min(Math.max(Math.trunc(props.rarity), 1), 6))
const actionLabel = computed(() => [props.action?.ariaLabel || label.value, props.action?.disabledReason].filter(Boolean).join(' · '))
const tooltipId = computed(() => (!props.action && !props.href && props.kind === 'item' ? props.itemId : undefined))
const linkTooltipId = computed(() => (props.kind === 'item' ? props.itemId : undefined))
</script>

<template>
  <template v-if="item">
    <button
      v-if="action"
      type="button"
      class="ef-item-card-action"
      :data-selected="action.selected ? '' : undefined"
      :disabled="action.disabled"
      :aria-pressed="action.selected"
      :aria-label="actionLabel"
      @click="action.onSelect()"
    >
      <div
        class="ef-item-card"
        :class="className"
        :style="style"
        :data-kind="kind"
        :data-variant="variant"
        :data-rarity="hasRarity ? rarityValue : undefined"
      >
        <ItemCardTile :kind="itemKind" :name="name" :image-url="imageUrl" :rarity="rarity" :variant="variant" :count="count" :show-name="showName" :icon="icon" :fallback="fallback">
          <template v-if="$slots.badges" #badges><slot name="badges" /></template>
          <template v-if="$slots.fallback" #fallback><slot name="fallback" /></template>
          <template v-if="$slots.image" #image="slotProps"><slot name="image" v-bind="slotProps" /></template>
          <template v-if="$slots.name" #name="slotProps"><slot name="name" v-bind="slotProps" /></template>
          <template v-if="$slots.count" #count="slotProps"><slot name="count" v-bind="slotProps" /></template>
        </ItemCardTile>
      </div>
      <span v-if="action.disabledReason" class="ef-item-card-disabled-reason">{{ action.disabledReason }}</span>
    </button>

    <a
      v-else-if="href"
      :href="href"
      class="ef-item-card-link"
      :aria-label="label"
      :data-item-tooltip-id="linkTooltipId"
    >
      <slot name="link" :href="href" :aria-label="label" :data-item-tooltip-id="linkTooltipId">
        <div
          class="ef-item-card"
          :class="className"
          :style="style"
          :data-kind="kind"
          :data-variant="variant"
          :data-rarity="hasRarity ? rarityValue : undefined"
        >
          <ItemCardTile :kind="itemKind" :name="name" :image-url="imageUrl" :rarity="rarity" :variant="variant" :count="count" :show-name="showName" :icon="icon" :fallback="fallback">
            <template v-if="$slots.badges" #badges><slot name="badges" /></template>
            <template v-if="$slots.fallback" #fallback><slot name="fallback" /></template>
            <template v-if="$slots.image" #image="slotProps"><slot name="image" v-bind="slotProps" /></template>
            <template v-if="$slots.name" #name="slotProps"><slot name="name" v-bind="slotProps" /></template>
            <template v-if="$slots.count" #count="slotProps"><slot name="count" v-bind="slotProps" /></template>
          </ItemCardTile>
        </div>
      </slot>
    </a>

    <div
      v-else
      class="ef-item-card"
      :class="className"
      :style="style"
      :data-kind="kind"
      :data-variant="variant"
      :data-rarity="hasRarity ? rarityValue : undefined"
      :data-item-tooltip-id="tooltipId"
    >
      <ItemCardTile :kind="itemKind" :name="name" :image-url="imageUrl" :rarity="rarity" :variant="variant" :count="count" :show-name="showName" :icon="icon" :fallback="fallback">
        <template v-if="$slots.badges" #badges><slot name="badges" /></template>
        <template v-if="$slots.fallback" #fallback><slot name="fallback" /></template>
        <template v-if="$slots.image" #image="slotProps"><slot name="image" v-bind="slotProps" /></template>
        <template v-if="$slots.name" #name="slotProps"><slot name="name" v-bind="slotProps" /></template>
        <template v-if="$slots.count" #count="slotProps"><slot name="count" v-bind="slotProps" /></template>
      </ItemCardTile>
      <span v-if="inventory && showName" class="ef-item-card-caption" :title="name">
        <slot name="name" :name="name">{{ name || '—' }}</slot>
      </span>
    </div>
  </template>
</template>
