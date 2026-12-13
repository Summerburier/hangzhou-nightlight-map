<script setup lang="ts">
import { computed, ref, type CSSProperties } from 'vue'
import { coerceItemIconTrans, itemIconTransformStyle, type ItemIconLayers } from './item-icon'

interface RenderLayer {
  role: string
  key: string
  src: string
  alt: string
  className: string
  style?: CSSProperties
  fallback: boolean
}

const props = withDefaults(defineProps<{
  layers: ItemIconLayers
  alt: string
  className?: string
  style?: CSSProperties
  fallback?: string
  loading?: 'lazy' | 'eager'
}>(), { loading: 'lazy' })

const failed = ref(new Set<string>())

const layers = computed<RenderLayer[]>(() => {
  const trans = coerceItemIconTrans(props.layers.iconTrans)
  const hasOverlay = Boolean(props.layers.iconOverlayUrl)
  const iconStyle = trans === 'formula'
    ? itemIconTransformStyle('formula')
    : trans === 'bigGem' && !hasOverlay
      ? itemIconTransformStyle('bigGem')
      : undefined
  const overlayStyle = trans === 'bigGem' ? itemIconTransformStyle('bigGem') : undefined
  const list: RenderLayer[] = []
  const add = (role: string, src: string, alt: string, className: string, style?: CSSProperties, fallback = false) => {
    if (!src) return
    list.push({ role, key: `${role}:${src}`, src, alt, className, style, fallback })
  }
  add('background', props.layers.iconBgUrl ?? '', '', 'ef-composite-item-icon__layer')
  if (props.layers.iconUrl.trim()) {
    add('art', props.layers.iconUrl, props.alt, 'ef-composite-item-icon__layer ef-composite-item-icon__art', iconStyle, true)
  } else {
    list.push({ role: 'art', key: 'art:', src: '', alt: props.alt, className: 'ef-composite-item-icon__layer ef-composite-item-icon__art', style: iconStyle, fallback: true })
  }
  add('overlay', props.layers.iconOverlayUrl ?? '', '', 'ef-composite-item-icon__layer ef-composite-item-icon__overlay', overlayStyle)
  add('content', props.layers.iconContentUrl ?? '', '', 'ef-composite-item-icon__layer', { transform: 'scale(80/180)', transformOrigin: '50% 50%' })
  add('mark', props.layers.iconMarkUrl ?? '', '', 'ef-composite-item-icon__layer')
  return list
})

function fail(key: string) {
  failed.value.add(key)
}
</script>

<template>
  <span class="ef-composite-item-icon" :class="className" :style="style">
    <template v-for="layer in layers" :key="layer.key">
      <slot
        v-if="layer.src && !failed.has(layer.key)"
        name="image"
        :src="layer.src"
        :alt="layer.alt"
        :className="layer.className"
        :style="layer.style"
        :loading="loading"
      >
        <img
          :src="layer.src"
          :alt="layer.alt"
          :class="layer.className"
          :style="layer.style"
          :loading="loading"
          decoding="async"
          draggable="false"
          @error="fail(layer.key)"
        />
      </slot>
      <slot v-else-if="layer.fallback" name="fallback" :src="layer.src">{{ fallback }}</slot>
    </template>
  </span>
</template>
