<script setup lang="ts">
import SplashScreen from './SplashScreen.vue'

withDefaults(defineProps<{
  value?: number
  fullscreen?: boolean
  label?: string
  status?: string
  onReveal?: () => void
  onExited?: () => void
}>(), { fullscreen: true, status: 'Updating...' })

const open = defineModel<boolean>('open', { default: true })
</script>

<template>
  <SplashScreen
    :open="open"
    :value="value"
    :fullscreen="fullscreen"
    :label="label"
    :status="status"
    :on-reveal="onReveal"
    :on-exited="onExited"
    class="ef-splash"
  >
    <template #logo>
      <slot name="logo"><span role="img" aria-label="杭州夜光地图" class="ef-splash-logo"></span></slot>
    </template>
    <template #tagline>
      <slot name="tagline">HANGZHOU / NIGHT-LIGHT ATLAS</slot>
    </template>
    <template #status>
      <slot name="status">{{ status }}</slot>
    </template>
    <template #backdrop>
      <slot name="backdrop"><span class="ef-splash-backdrop"></span></slot>
    </template>
    <template #decor>
      <slot name="decor">
        <span class="ef-splash-deco">
          <span class="ef-splash-deco__text"></span>
          <span class="ef-splash-deco__mark"></span>
        </span>
      </slot>
    </template>
    <template v-if="$slots.caption" #caption>
      <slot name="caption" />
    </template>
  </SplashScreen>
</template>
