<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle, DialogTrigger } from 'reka-ui'
import { useAlertActions, type AlertAction } from './use-alert-actions'
import { useDialogPresence } from './use-dialog-presence'

type SlotClassName = string | ((open: boolean) => string)

const props = withDefaults(defineProps<{
  title: string
  description?: string
  dismissible?: boolean
  keyboardCloseable?: boolean
  hideCancel?: boolean
  loading?: boolean
  width?: string | number
  height?: string | number
  className?: string
  classNames?: { backdrop?: SlotClassName; alert?: SlotClassName; content?: SlotClassName }
  onConfirm?: AlertAction
  onCancel?: AlertAction
  onDismiss?: AlertAction
  onClose?: AlertAction
  defaultOpen?: boolean
  modal?: boolean
  container?: string | HTMLElement
  popupClass: string
  backdropClass: string
  viewportClass?: string
  useStartingStyle?: boolean
}>(), { dismissible: true, hideCancel: false, loading: false, defaultOpen: false, useStartingStyle: false })

const openModel = defineModel<boolean>('open')
const emit = defineEmits<{ 'open-change': [open: boolean] }>()
const internalOpen = ref(props.defaultOpen)
const open = computed(() => openModel.value ?? internalOpen.value)

function setOpen(value: boolean) {
  internalOpen.value = value
  openModel.value = value
  emit('open-change', value)
}

const { busy, run } = useAlertActions({
  open: () => open.value,
  setOpen,
  loading: () => props.loading,
  onConfirm: () => props.onConfirm?.(),
  onCancel: () => props.onCancel?.(),
  onDismiss: () => props.onDismiss?.(),
  onClose: () => props.onClose?.(),
})

const { mounted, exiting } = useDialogPresence(() => open.value, 250, props.defaultOpen)
const starting = ref(false)
watch(open, (next) => {
  if (!next) return
  starting.value = true
  nextTick(() => requestAnimationFrame(() => { starting.value = false }))
})

const popupRef = ref<HTMLElement | null>(null)
const cancelRef = ref<HTMLButtonElement | null>(null)
const confirmRef = ref<HTMLButtonElement | null>(null)
let lastFocus: HTMLElement | null = null

function elementOf(node: unknown) {
  if (node instanceof HTMLElement) return node
  const element = (node as { $el?: unknown } | null)?.$el
  return element instanceof HTMLElement ? element : null
}

function setPopupRef(node: unknown) {
  popupRef.value = elementOf(node)
}

function buttonOf(node: unknown) {
  const element = elementOf(node)
  return element instanceof HTMLButtonElement ? element : null
}

function setCancelRef(node: unknown) { cancelRef.value = buttonOf(node) }
function setConfirmRef(node: unknown) { confirmRef.value = buttonOf(node) }

const slotClass = (value: SlotClassName | undefined) => (typeof value === 'function' ? value(open.value) : value)

function hasTabbableContent(popup: HTMLElement) {
  const candidates = popup.querySelectorAll<HTMLElement>('a[href],button,input:not([type="hidden"]),select,textarea,[tabindex],[contenteditable="true"]')
  return Array.from(candidates).some((node) => {
    if (node.matches(':disabled') || (node.hasAttribute('tabindex') && node.tabIndex < 0) || node.closest('[hidden],[inert],[aria-hidden="true"]')) return false
    const style = getComputedStyle(node)
    return style.display !== 'none' && style.visibility !== 'hidden'
  })
}

function onOpenAutoFocus(event: Event) {
  event.preventDefault()
  nextTick(() => {
    const button = props.hideCancel ? confirmRef.value : cancelRef.value
    if (button && !button.disabled) button.focus({ preventScroll: true })
    else popupRef.value?.focus({ preventScroll: true })
  })
}

function onEscape(event: Event) {
  if (!(props.keyboardCloseable ?? props.dismissible)) event.preventDefault()
}

function onOutside(event: Event) {
  if (!props.dismissible) event.preventDefault()
}

function onFocusOutside(event: Event) {
  if (!props.dismissible) event.preventDefault()
}

function onUpdateOpen(next: boolean) {
  if (next) {
    setOpen(true)
    return
  }
  if (open.value) void run('dismiss')
}

function onFocusCapture(event: FocusEvent) {
  const target = event.target
  if (target instanceof HTMLElement && target !== event.currentTarget && (event.currentTarget as HTMLElement).contains(target)) lastFocus = target
}

function onKeydownCapture(event: KeyboardEvent) {
  const current = event.currentTarget as HTMLElement
  if (open.value && busy.value && event.key === 'Tab' && event.target instanceof Node && current.contains(event.target) && !hasTabbableContent(current)) {
    event.preventDefault()
    current.focus({ preventScroll: true })
  }
}

watch(busy, (next, previous) => {
  const popup = popupRef.value
  if (!open.value || !popup) return
  const focused = popup.ownerDocument.activeElement
  if (next) {
    if (focused === popup.ownerDocument.body || (focused instanceof HTMLElement && popup.contains(focused) && focused.matches(':disabled'))) {
      popup.focus({ preventScroll: true })
    }
  } else if (previous && focused === popup) {
    if (lastFocus && popup.contains(lastFocus) && !lastFocus.matches(':disabled')) lastFocus.focus({ preventScroll: true })
  }
})

onBeforeUnmount(() => { lastFocus = null })
</script>

<template>
  <DialogRoot :open="open" :modal="modal ?? true" @update:open="onUpdateOpen">
    <DialogTrigger v-if="$slots.trigger" as-child><slot name="trigger" /></DialogTrigger>
    <DialogPortal :to="container ?? 'body'" force-mount>
      <DialogOverlay
        v-if="mounted"
        force-mount
        :class="[backdropClass, slotClass(classNames?.backdrop)]"
        :data-ending-style="exiting ? '' : undefined"
        :data-starting-style="useStartingStyle && starting ? '' : undefined"
      />
      <div v-if="mounted" :class="['ef-alert-modal-viewport', viewportClass]">
        <DialogContent
          :ref="setPopupRef"
          force-mount
          role="alertdialog"
          data-theme="light"
          tabindex="-1"
          :aria-busy="busy || undefined"
          :style="{ width, height }"
          :class="[popupClass, className, slotClass(classNames?.alert)]"
          :data-open="open ? '' : undefined"
          :data-ending-style="exiting ? '' : undefined"
          :data-starting-style="useStartingStyle && starting ? '' : undefined"
          @open-auto-focus="onOpenAutoFocus"
          @escape-key-down="onEscape"
          @pointer-down-outside="onOutside"
          @focus-outside="onFocusOutside"
          @focusin="onFocusCapture"
          @keydown="onKeydownCapture"
        >
          <DialogTitle class="ef-alert-modal-sr-only">{{ title }}</DialogTitle>
          <DialogDescription v-if="description" class="ef-alert-modal-sr-only">{{ description }}</DialogDescription>
          <slot
            :open="open"
            :busy="busy"
            :set-cancel-ref="setCancelRef"
            :set-confirm-ref="setConfirmRef"
            :confirm="() => void run('confirm')"
            :cancel="() => void run('cancel')"
          />
        </DialogContent>
      </div>
    </DialogPortal>
  </DialogRoot>
</template>
