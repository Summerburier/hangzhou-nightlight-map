<script setup lang="ts">
import { ref, useId, type CSSProperties } from 'vue'
import ItemHoverCardLayer from './ItemHoverCardLayer.vue'
import type { ItemTooltipItem } from './tooltip-types'

withDefaults(defineProps<{
  item: ItemTooltipItem
  disabled?: boolean
  disableOnMobile?: boolean
  openDelay?: number
  closeDelay?: number
  gap?: number
  width?: number | string
  className?: string
  style?: CSSProperties
  cardProps?: Record<string, unknown>
}>(), { disabled: false, disableOnMobile: true, openDelay: 180, closeDelay: 160, gap: 8, width: 320 })

defineOptions({ inheritAttrs: false })
const host = ref<HTMLSpanElement | null>(null)
const itemId = useId()
</script>

<template>
  <span ref="host" v-bind="$attrs" class="ef-item-hover-trigger" :data-item-tooltip-id="itemId">
    <slot />
    <ItemHoverCardLayer
      :root-getter="() => host"
      :resolve-item="() => item"
      :disabled="disabled"
      :disable-on-mobile="disableOnMobile"
      :open-delay="openDelay"
      :close-delay="closeDelay"
      :gap="gap"
      :width="width"
      :class-name="className"
      :style="style"
      :card-props="cardProps"
    />
  </span>
</template>
