<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle, DialogTrigger } from 'reka-ui'
import { useDialogPresence } from './use-dialog-presence'
import type { AlertAction } from './use-alert-actions'

type SlotClassName = string | ((open: boolean) => string)

const props = withDefaults(defineProps<{
  title: string
  description?: string
  hideProjectName?: boolean
  width?: string | number
  height?: string | number
  className?: string
  classNames?: {
    backdrop?: SlotClassName
    alert?: SlotClassName
    contentContainer?: SlotClassName
    header?: SlotClassName
    title?: SlotClassName
    footer?: SlotClassName
    close?: SlotClassName
  }
  dismissible?: boolean
  keyboardCloseable?: boolean
  onClose?: AlertAction
  onDismiss?: AlertAction
  closeLabel?: string
  defaultOpen?: boolean
  keepMounted?: boolean
  modal?: boolean
  container?: string | HTMLElement
  initialFocus?: () => boolean | HTMLElement | null | void
  finalFocus?: () => boolean | HTMLElement | null | void
}>(), { dismissible: true, keyboardCloseable: undefined, modal: true, closeLabel: '关闭', defaultOpen: false, keepMounted: false })

const openModel = defineModel<boolean>('open')
const emit = defineEmits<{ 'open-change': [open: boolean] }>()
const internalOpen = ref(props.defaultOpen)
const open = computed(() => openModel.value ?? internalOpen.value)

function setOpen(value: boolean) {
  internalOpen.value = value
  openModel.value = value
  emit('open-change', value)
}

const { mounted, exiting } = useDialogPresence(() => open.value, 350, props.defaultOpen)
const pending = ref(false)
let locked = false
let session = 0

watch(open, () => {
  session += 1
  locked = false
  pending.value = false
})

const contentRef = ref<HTMLElement | null>(null)
const closeButton = ref<HTMLButtonElement>()

function firstFocusable() {
  const node = contentRef.value
  if (!node) return null
  return node.querySelector<HTMLElement>("a[href],button:not([disabled]),input:not([disabled]):not([type='hidden']),select:not([disabled]),textarea:not([disabled]),[tabindex]:not([tabindex='-1'])")
}

async function requestClose(dismiss: boolean) {
  if (!open.value || locked) return
  locked = true
  pending.value = true
  const current = session
  try {
    if (dismiss) {
      const result = await props.onDismiss?.()
      if (result === false || !open.value || session !== current) return
    }
    const result = await props.onClose?.()
    if (result !== false && open.value && session === current) setOpen(false)
  } catch {
    // 拒绝或抛错与返回 false 一样：保留当前弹窗。
  } finally {
    if (open.value && session === current) {
      locked = false
      pending.value = false
    }
  }
}

const slotClass = (value: SlotClassName | undefined) => (typeof value === 'function' ? value(open.value) : value)

function onOpenAutoFocus(event: Event) {
  event.preventDefault()
  nextTick(() => {
    const custom = props.initialFocus?.()
    if (custom instanceof HTMLElement) {
      custom.focus({ preventScroll: true })
      return
    }
    if (custom === false) return
    const target = firstFocusable() ?? (props.dismissible ? closeButton.value : null)
    if (target) target.focus({ preventScroll: true })
    else contentRef.value?.focus({ preventScroll: true })
  })
}

function onEscape(event: Event) {
  event.preventDefault()
  if (props.keyboardCloseable ?? props.dismissible) void requestClose(true)
}

function onOutside(event: Event) {
  if (!props.dismissible) event.preventDefault()
}

function onUpdateOpen(next: boolean) {
  if (next) {
    setOpen(true)
    return
  }
  if (open.value) void requestClose(true)
}

function onCloseClick() {
  void requestClose(false)
}

function setContentRef(node: unknown) {
  if (node instanceof HTMLElement) {
    contentRef.value = node
    return
  }
  const element = (node as { $el?: unknown } | null)?.$el
  contentRef.value = element instanceof HTMLElement ? element : null
}
</script>

<template>
  <DialogRoot :open="open" :modal="modal ?? true" @update:open="onUpdateOpen">
    <DialogTrigger v-if="$slots.trigger" as-child><slot name="trigger" /></DialogTrigger>
    <DialogPortal :to="container ?? 'body'" force-mount>
      <DialogOverlay
        v-if="mounted"
        force-mount
        class="ef-animated-dialog-backdrop"
        :class="slotClass(classNames?.backdrop)"
        :data-ending-style="exiting ? '' : undefined"
      />
      <div v-if="mounted" class="ef-animated-dialog-viewport">
        <DialogContent
          force-mount
          :aria-busy="pending || undefined"
          :style="{ width, height }"
          :class="['ef-animated-dialog', className, slotClass(classNames?.alert)]"
          :data-open="open ? '' : undefined"
          :data-ending-style="exiting ? '' : undefined"
          @open-auto-focus="onOpenAutoFocus"
          @escape-key-down="onEscape"
          @pointer-down-outside="onOutside"
          @focus-outside="onOutside"
        >
          <header class="ef-animated-dialog__header" :class="slotClass(classNames?.header)">
            <div aria-hidden="true" class="ef-animated-dialog__top-strip">
              <span class="ef-animated-dialog__yellow-block"></span>
              <span class="ef-animated-dialog__top-deco">
                <svg viewBox="0 0 120 10">
                  <polygon points="0,2 7,2 3.5,8" fill="currentColor" />
                  <text v-if="!hideProjectName" x="11" y="7" font-size="7">杭州专题地图</text>
                </svg>
                <svg viewBox="0 0 10 10" class="ef-animated-dialog__plus">
                  <rect x="0.5" y="0.5" width="9" height="9" fill="none" stroke="currentColor" />
                  <path d="M5 2.5v5M2.5 5h5" stroke="currentColor" />
                </svg>
              </span>
            </div>
            <div class="ef-animated-dialog__title-band">
              <div aria-hidden="true" class="ef-animated-dialog__icon-slot">
                <span class="ef-animated-dialog__icon"><slot name="icon" /></span>
              </div>
              <DialogTitle :class="['ef-animated-dialog__title', slotClass(classNames?.title)]">
                <span>{{ title }}</span>
              </DialogTitle>
              <span aria-hidden="true" class="ef-animated-dialog__title-deco">NIGHT</span>
            </div>
            <div class="ef-animated-dialog__close-motion">
              <button ref="closeButton"
                type="button"
                :aria-label="closeLabel"
                :aria-disabled="pending || undefined"
                :class="['ef-animated-dialog__close', slotClass(classNames?.close)]"
                @click="onCloseClick"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round">
                  <path d="M5 5l14 14M19 5L5 19" />
                </svg>
              </button>
            </div>
            <div aria-hidden="true" class="ef-animated-dialog__separator"></div>
          </header>
          <div
            data-theme="light"
            class="ef-animated-dialog__content"
            :class="slotClass(classNames?.contentContainer)"
          >
            <div :ref="setContentRef" class="ef-animated-dialog__body" tabindex="-1">
              <DialogDescription v-if="description" class="ef-animated-dialog__description">{{ description }}</DialogDescription>
              <slot />
            </div>
            <span aria-hidden="true" class="ef-animated-dialog__registration"></span>
          </div>
          <footer aria-hidden="true" class="ef-animated-dialog__footer" :class="slotClass(classNames?.footer)">
            <span class="ef-animated-dialog__footer-square"></span>
            <span class="ef-animated-dialog__footer-outline"></span>
            <span class="ef-animated-dialog__footer-hatch"></span>
          </footer>
        </DialogContent>
      </div>
    </DialogPortal>
  </DialogRoot>
</template>
