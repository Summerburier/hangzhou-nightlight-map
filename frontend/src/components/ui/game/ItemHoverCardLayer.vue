<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useId, watchEffect, watch, type CSSProperties } from 'vue'
import ItemTooltipCard from './ItemTooltipCard.vue'
import type { ItemTooltipItem } from './tooltip-types'
import { bindItemHoverEvents } from './item-hover-events'

interface ItemHoverAnchor {
  host: HTMLElement
  itemId: string
}

const props = withDefaults(defineProps<{
  resolveItem: (itemId: string, host: HTMLElement) => ItemTooltipItem | null | undefined
  root?: HTMLElement | Document
  rootGetter?: () => HTMLElement | null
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

const emit = defineEmits<{ 'open-change': [open: boolean, itemId: string | null] }>()

const id = useId()
const anchor = ref<ItemHoverAnchor | null>(null)
const panelRef = ref<HTMLElement | null>(null)
const resolveRef = ref(props.resolveItem)
let controls: ReturnType<typeof bindItemHoverEvents<ItemHoverAnchor>> | null = null
let binding: { root: Document; disableOnMobile: boolean; openDelay: number; closeDelay: number; dispose: () => void } | null = null

watchEffect(() => { resolveRef.value = props.resolveItem })

function scopeRoot(): HTMLElement | Document | null {
  return props.rootGetter?.() ?? props.root ?? document
}

const close = () => controls?.close()

function rebind() {
  const delegateRoot = props.disabled ? null : scopeRoot()
  const delegateDocument = delegateRoot ? (delegateRoot.ownerDocument ?? delegateRoot) : null
  const scope = scopeRoot()
  if (anchor.value && scope && !scope.contains(anchor.value.host)) controls?.close()
  const previous = binding
  if (previous && previous.root === delegateDocument && previous.disableOnMobile === props.disableOnMobile && previous.openDelay === props.openDelay && previous.closeDelay === props.closeDelay) return
  previous?.dispose()
  binding = null
  if (!delegateRoot || !delegateDocument) return
  const win = delegateDocument.defaultView!
  const media = win.matchMedia('(min-width: 768px) and (hover: hover) and (pointer: fine)')
  const bind = () => {
    controls?.close()
    controls?.dispose()
    controls = null
    if (props.disableOnMobile && !media.matches) return
    controls = bindItemHoverEvents<ItemHoverAnchor>(
      {
        root: delegateRoot,
        rootOf: scopeRoot,
        anchorOf: (host) => {
          const itemId = host.dataset.itemTooltipId
          return itemId && resolveRef.value(itemId, host) ? { host, itemId } : null
        },
        openDelay: props.openDelay,
        closeDelay: props.closeDelay,
      },
      (next) => { anchor.value = next },
      () => panelRef.value,
    )
  }
  bind()
  media.addEventListener('change', bind)
  binding = {
    root: delegateDocument,
    disableOnMobile: props.disableOnMobile,
    openDelay: props.openDelay,
    closeDelay: props.closeDelay,
    dispose: () => {
      media.removeEventListener('change', bind)
      controls?.close()
      controls?.dispose()
      controls = null
    },
  }
}

watch(() => [props.disabled, props.disableOnMobile, props.openDelay, props.closeDelay, props.root, props.rootGetter] as const, rebind)
onMounted(rebind)
onBeforeUnmount(() => {
  binding?.dispose()
  binding = null
  restoreAria()
})

const currentId = computed(() => anchor.value?.host.dataset.itemTooltipId)
const item = computed(() => {
  if (props.disabled || !anchor.value || !currentId.value) return null
  return resolveRef.value(currentId.value, anchor.value.host) ?? null
})
const activeId = computed(() => (item.value ? currentId.value ?? null : null))
watch(activeId, (value) => emit('open-change', Boolean(value), value))

const position = ref<CSSProperties>({})
const teleportTo = ref<HTMLElement | string>('body')
let previousAria: [string | null, string | null, string | null] = [null, null, null]
let ariaHost: HTMLElement | null = null

function measure() {
  const host = anchor.value?.host
  if (!host) return
  const rect = host.getBoundingClientRect()
  const widthValue = typeof props.width === 'number' ? props.width : Number.parseFloat(String(props.width)) || 320
  const spaceRight = window.innerWidth - rect.right - props.gap
  const spaceLeft = rect.left - props.gap
  const sideRight = spaceRight >= widthValue || spaceRight >= spaceLeft
  const left = sideRight ? rect.right + props.gap : Math.max(8, rect.left - props.gap - widthValue)
  const top = Math.min(Math.max(8, rect.top), Math.max(8, window.innerHeight - 8 - 160))
  position.value = {
    position: 'fixed',
    left: `${Math.min(left, window.innerWidth - widthValue - 8)}px`,
    top: `${top}px`,
    width: typeof props.width === 'number' ? `${props.width}px` : props.width,
    ...props.style,
  }
  teleportTo.value = host.closest<HTMLElement>("dialog,[role='dialog'],[role='alertdialog']") ?? 'body'
}

function restoreAria() {
  if (!ariaHost) return
  const names = ['aria-controls', 'aria-expanded', 'aria-haspopup'] as const
  names.forEach((name, index) => {
    const value = previousAria[index]
    if (value == null) ariaHost?.removeAttribute(name)
    else ariaHost?.setAttribute(name, value)
  })
  ariaHost = null
}

function syncAria() {
  const host = anchor.value?.host
  if (!host || host === ariaHost) return
  restoreAria()
  ariaHost = host
  const names = ['aria-controls', 'aria-expanded', 'aria-haspopup'] as const
  previousAria = names.map((name) => host.getAttribute(name)) as [string | null, string | null, string | null]
  host.setAttribute('aria-controls', id)
  host.setAttribute('aria-expanded', 'true')
  host.setAttribute('aria-haspopup', 'dialog')
}

function focusable() {
  return panelRef.value?.querySelector<HTMLElement>("a[href],button:not(:disabled),[tabindex='0']") ?? null
}

function onHostKeydown(event: KeyboardEvent) {
  if (event.defaultPrevented) return
  const first = focusable()
  if (event.key === 'Tab' && !first) {
    event.preventDefault()
    close()
    return
  }
  if (event.key === 'ArrowDown' && first) {
    event.preventDefault()
    first.focus({ preventScroll: true })
  }
}

let observer: IntersectionObserver | null = null
watch(anchor, async (next, previous) => {
  if (previous?.host) {
    previous.host.removeEventListener('keydown', onHostKeydown)
    previous.host.removeEventListener('focusin', syncAria)
    observer?.disconnect()
    observer = null
  }
  if (!next) {
    restoreAria()
    return
  }
  measure()
  syncAria()
  next.host.addEventListener('keydown', onHostKeydown)
  next.host.addEventListener('focusin', syncAria)
  if (typeof IntersectionObserver !== 'undefined') {
    observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => !entry.isIntersecting)) close()
    })
    observer.observe(next.host)
  }
  await nextTick()
  measure()
})

onBeforeUnmount(() => {
  if (anchor.value?.host) {
    anchor.value.host.removeEventListener('keydown', onHostKeydown)
    anchor.value.host.removeEventListener('focusin', syncAria)
  }
  observer?.disconnect()
})
</script>

<template>
  <Teleport :to="teleportTo">
    <div
      v-if="anchor && item"
      class="ef-item-hover-positioner"
      :class="className"
      :style="position"
    >
      <div ref="panelRef" :id="id" :aria-label="item.name" data-item-tooltip-panel class="ef-item-hover-panel">
        <ItemTooltipCard v-bind="cardProps" :item="item" />
      </div>
    </div>
  </Teleport>
</template>
