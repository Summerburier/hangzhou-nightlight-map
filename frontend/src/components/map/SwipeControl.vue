<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { swipeLimits } from '../../config/map'
import { TagPair, IconButton } from '../ui'


const props = withDefaults(defineProps<{
  position: number
  fromYear: number
  toYear: number
  dockOpen?: boolean
  inspectorOpen?: boolean
  kpiOpen?: boolean
  mobileSheetSnap?: 'peek' | 'half' | 'full'
  mobileSearchOpen?: boolean
}>(), {
  dockOpen: true,
  inspectorOpen: false,
  kpiOpen: false,
  mobileSheetSnap: 'peek',
  mobileSearchOpen: false,
})

const emit = defineEmits<{ change: [position: number] }>()

const container = ref<HTMLElement>()
const dragging = ref(false)
const isDesktop = ref(typeof window !== 'undefined' ? window.matchMedia('(min-width: 64rem)').matches : true)
let mql: MediaQueryList | undefined
const onMediaChange = (e: MediaQueryListEvent) => { isDesktop.value = e.matches }

onMounted(() => {
  mql = window.matchMedia('(min-width: 64rem)')
  isDesktop.value = mql.matches
  mql.addEventListener('change', onMediaChange)
})

onBeforeUnmount(() => {
  mql?.removeEventListener('change', onMediaChange)
})

const labelStyle = computed(() => {
  if (!isDesktop.value) {
    return { top: '4.75rem', left: '50%', transform: 'translateX(-50%)' }
  }
  const rightOpen = props.inspectorOpen || props.kpiOpen
  if (props.dockOpen && rightOpen) {
    return { top: '0.75rem', left: 'calc(50% - 1.25rem)', transform: 'translateX(-50%)' }
  }
  if (props.dockOpen) {
    return { top: '0.75rem', left: 'calc(50% + 9rem)', transform: 'translateX(-50%)' }
  }
  if (rightOpen) {
    return { top: '0.75rem', left: 'calc(50% - 10.5rem)', transform: 'translateX(-50%)' }
  }
  return { top: '0.75rem', left: '50%', transform: 'translateX(-50%)' }
})

const knobStyle = computed(() => {
  if (isDesktop.value) return { top: '50%' }
  return { top: props.mobileSheetSnap === 'half' ? '28%' : 'calc(50% - 12px)' }
})

function clamp(value: number) {
  return Math.max(swipeLimits.min, Math.min(swipeLimits.max, Math.round(value)))
}

function updateFromClientX(clientX: number) {
  const rect = container.value?.getBoundingClientRect()
  if (!rect || rect.width <= 0) return
  const pct = ((clientX - rect.left) / rect.width) * 100
  emit('change', clamp(pct))
}

function onPointerDown(event: PointerEvent) {
  const target = event.currentTarget as HTMLElement
  target.setPointerCapture(event.pointerId)
  dragging.value = true
  updateFromClientX(event.clientX)
}

function onPointerMove(event: PointerEvent) {
  if (!dragging.value) return
  updateFromClientX(event.clientX)
}

function onPointerUp(event: PointerEvent) {
  if (!dragging.value) return
  const target = event.currentTarget as HTMLElement
  if (target.hasPointerCapture(event.pointerId)) target.releasePointerCapture(event.pointerId)
  dragging.value = false
}

function onKeydown(event: KeyboardEvent) {
  const step = event.shiftKey ? 10 : 2
  if (event.key === 'ArrowLeft') {
    event.preventDefault()
    emit('change', clamp(props.position - step))
  } else if (event.key === 'ArrowRight') {
    event.preventDefault()
    emit('change', clamp(props.position + step))
  } else if (event.key === 'Home') {
    event.preventDefault()
    emit('change', swipeLimits.min)
  } else if (event.key === 'End') {
    event.preventDefault()
    emit('change', swipeLimits.max)
  }
}
</script>

<template>
  <div
    ref="container"
    class="pointer-events-none absolute inset-0 z-10 select-none"
    :style="{ '--swipe-position': `${position}%` }"
  >
    <!-- 双期左右年份标牌：手机端严密避开顶栏与展开搜索，桌面端自动适配左坞/右检视/KPI条，零遮挡 -->
    <div
      v-show="!mobileSearchOpen && mobileSheetSnap !== 'full'"
      :style="labelStyle"
      class="atlas-compare-labels absolute z-(--z-float) flex items-center gap-1.5"
    >
      <TagPair label="左" :value="fromYear" numeric class="shadow-md" />
      <TagPair label="右" :value="toYear" numeric class="shadow-md" />
    </div>

    <!-- 仅在分界线与 48px 手柄条上截获拖拽事件，保证地图其他区域自由平移与双指捏合 -->
    <div
      v-show="mobileSheetSnap !== 'full'"
      role="slider"
      tabindex="0"
      aria-label="双期夜光卷帘分界位置"
      :aria-valuemin="swipeLimits.min"
      :aria-valuemax="swipeLimits.max"
      :aria-valuenow="position"
      :aria-valuetext="`分界线位于地图宽度的 ${position}%（左侧 ${fromYear} 年，右侧 ${toYear} 年）`"
      class="group pointer-events-auto absolute inset-y-0 left-(--swipe-position) w-12 -translate-x-1/2 cursor-ew-resize touch-none focus-visible:outline-none"
      @pointerdown="onPointerDown"
      @pointermove="onPointerMove"
      @pointerup="onPointerUp"
      @pointercancel="onPointerUp"
      @keydown="onKeydown"
    >
      <span
        aria-hidden="true"
        class="absolute inset-y-0 left-1/2 w-px -translate-x-1/2 bg-signal shadow-[0_0_3px_1px_#10141899]"
      />
      <IconButton
        label="左右拖动对比" variant="floating" size="lg" tabindex="-1" aria-hidden="true" :style="knobStyle"
        class="pointer-events-none flex! items-center justify-center absolute! left-1/2 -translate-x-1/2 -translate-y-1/2 shadow-lg transition-transform group-focus-visible:outline-2 group-focus-visible:outline-signal"
        :class="{ 'ring-2 ring-signal': dragging }"
      >
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="m8 6-6 6 6 6m8-12 6 6-6 6" /></svg>
      </IconButton>
    </div>
  </div>
</template>
