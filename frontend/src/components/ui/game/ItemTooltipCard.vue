<script setup lang="ts">
import { computed, type CSSProperties } from 'vue'
import ItemIcon from './ItemIcon.vue'
import { pickItemIconLayers } from './item-icon'
import { ObtainFallbackIcon, ObtainLinkIcon } from './tooltip-icons'
import type { ItemTooltipItem } from './tooltip-types'

const props = withDefaults(defineProps<{
  item: ItemTooltipItem
  className?: string
  style?: CSSProperties
  fontFamily?: string
  obtainLabel?: string
}>(), { obtainLabel: '获取途径' })

const rarity = computed(() => (Number.isFinite(props.item.rarity) ? Math.min(6, Math.max(1, Math.trunc(props.item.rarity))) : 1))
const obtainWays = computed(() => props.item.obtainWays ?? [])
const heroLayers = computed(() => ({ ...pickItemIconLayers(props.item), iconBgUrl: '', iconMarkUrl: '' }))
</script>

<template>
  <article class="ef-item-tooltip-card" :class="className" :style="{ fontFamily, ...style }" :data-rarity="rarity">
    <header class="ef-item-tooltip-card__header">
      <span aria-hidden="true" class="ef-item-tooltip-card__header-texture"></span>
      <h2>{{ item.name }}</h2>
      <template v-if="item.href">
        <slot name="detail-link" :href="item.href" :aria-label="item.name">
          <a :href="item.href" class="ef-item-tooltip-card__detail-link" :aria-label="item.name">
            <span aria-hidden="true" class="ef-item-tooltip-card__detail-link-icon"></span>
          </a>
        </slot>
      </template>
    </header>

    <div class="ef-item-tooltip-card__body">
      <span aria-hidden="true" class="ef-item-tooltip-card__detail-texture"></span>
      <div class="ef-item-tooltip-card__hero">
        <p class="ef-item-tooltip-card__category">{{ item.category }}</p>
        <span aria-hidden="true" class="ef-item-tooltip-card__marker"></span>
        <span aria-hidden="true" class="ef-item-tooltip-card__barcode"></span>
        <ItemIcon :layers="heroLayers" :alt="item.name" loading="eager" class="ef-item-tooltip-card__icon">
          <template v-if="$slots.image" #image="slotProps"><slot name="image" v-bind="slotProps" /></template>
        </ItemIcon>
      </div>
      <span aria-hidden="true" class="ef-item-tooltip-card__color-strip"></span>
      <div v-if="item.usage || item.description" class="ef-item-tooltip-card__text">
        <p v-if="item.usage"><slot name="text" :text="item.usage">{{ item.usage }}</slot></p>
        <p v-if="item.description" class="ef-item-tooltip-card__description">
          <slot name="text" :text="item.description">{{ item.description }}</slot>
        </p>
      </div>
    </div>

    <section v-if="obtainWays.length > 0 || item.noObtainWayHint" :aria-label="obtainLabel">
      <h3 class="ef-item-tooltip-card__obtain-title">{{ obtainLabel }}</h3>
      <ul class="ef-item-tooltip-card__obtain-list">
        <li v-for="(way, index) in obtainWays" :key="`${way.id ?? index}-${index}`">
          <template v-if="way.href">
            <slot name="obtain-link" :way="way" class-name="ef-item-tooltip-card__obtain-row">
              <a :href="way.href" class="ef-item-tooltip-card__obtain-row">
                <ItemIcon :layers="{ iconUrl: way.iconUrl ?? '' }" alt="" loading="eager" class="ef-item-tooltip-card__obtain-icon">
                  <template v-if="$slots.image" #image="slotProps"><slot name="image" v-bind="slotProps" /></template>
                  <template #fallback><ObtainFallbackIcon /></template>
                </ItemIcon>
                <span class="ef-item-tooltip-card__obtain-name"><slot name="text" :text="way.name">{{ way.name }}</slot></span>
                <ObtainLinkIcon />
              </a>
            </slot>
          </template>
          <div v-else class="ef-item-tooltip-card__obtain-row">
            <ItemIcon :layers="{ iconUrl: way.iconUrl ?? '' }" alt="" loading="eager" class="ef-item-tooltip-card__obtain-icon">
              <template v-if="$slots.image" #image="slotProps"><slot name="image" v-bind="slotProps" /></template>
              <template #fallback><ObtainFallbackIcon /></template>
            </ItemIcon>
            <span class="ef-item-tooltip-card__obtain-name"><slot name="text" :text="way.name">{{ way.name }}</slot></span>
          </div>
        </li>
      </ul>
      <p v-if="item.noObtainWayHint" class="ef-item-tooltip-card__obtain-hint">
        <slot name="text" :text="item.noObtainWayHint">{{ item.noObtainWayHint }}</slot>
      </p>
    </section>
  </article>
</template>
