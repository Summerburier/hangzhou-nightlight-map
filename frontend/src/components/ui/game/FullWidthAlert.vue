<script setup lang="ts">
import { computed, ref } from 'vue'
import AlertModal from './AlertModal.vue'
import RoundedButton from './RoundedButton.vue'
import { AlertCloseIcon, AlertTickIcon } from './alert-icons'
import type { AlertAction } from './use-alert-actions'

type SlotClassName = string | ((open: boolean) => string)

withDefaults(defineProps<{
  title: string
  description?: string
  dismissible?: boolean
  keyboardCloseable?: boolean
  hideCancel?: boolean
  cancelText?: string
  confirmText?: string
  loading?: boolean
  showIcon?: boolean
  height?: string | number
  classNames?: { backdrop?: SlotClassName; alert?: SlotClassName; content?: SlotClassName }
  onConfirm?: AlertAction
  onCancel?: AlertAction
  onDismiss?: AlertAction
  onClose?: AlertAction
  defaultOpen?: boolean
  modal?: boolean
  container?: string | HTMLElement
}>(), { dismissible: true, hideCancel: false, cancelText: '取消', confirmText: '确认', loading: false, showIcon: true, height: 'auto', defaultOpen: false })

const open = defineModel<boolean>('open')
const emit = defineEmits<{ 'open-change': [open: boolean] }>()

const viewport = ref<HTMLElement | null>(null)
const track = ref<HTMLElement | null>(null)
const scrollTop = ref(0)
const scrollHeight = ref(0)
const clientHeight = ref(0)
const scrolling = ref(false)
let timer: number | undefined

const thumbStyle = computed(() => {
  const total = scrollHeight.value
  const visible = clientHeight.value
  if (!total || !visible || total <= visible) return { height: '100%' }
  const size = Math.max(20, (visible / total) * (track.value?.clientHeight ?? 0))
  const maxTop = Math.max(0, (track.value?.clientHeight ?? 0) - size)
  const top = (scrollTop.value / (total - visible)) * maxTop
  return { height: `${size}px`, transform: `translateY(${top}px)` }
})

function onScroll() {
  const node = viewport.value
  if (!node) return
  scrollTop.value = node.scrollTop
  scrollHeight.value = node.scrollHeight
  clientHeight.value = node.clientHeight
  scrolling.value = true
  window.clearTimeout(timer)
  timer = window.setTimeout(() => { scrolling.value = false }, 200)
}

const slotClass = (value: SlotClassName | undefined, openValue: boolean) => (typeof value === 'function' ? value(openValue) : value)
</script>

<template>
  <AlertModal
    v-model:open="open"
    :title="title"
    :description="description"
    :dismissible="dismissible"
    :keyboard-closeable="keyboardCloseable"
    :hide-cancel="hideCancel"
    :loading="loading"
    :height="height"
    :class-names="classNames"
    :on-confirm="onConfirm"
    :on-cancel="onCancel"
    :on-dismiss="onDismiss"
    :on-close="onClose"
    :default-open="defaultOpen"
    :modal="modal"
    :container="container"
    popup-class="ef-full-width-alert"
    backdrop-class="ef-full-width-alert-backdrop"
    viewport-class="ef-full-width-alert-viewport"
    use-starting-style
    @open-change="emit('open-change', $event)"
  >
    <template #default="{ open: panelOpen, busy, setCancelRef, setConfirmRef, cancel, confirm }">
      <div aria-hidden="true" class="ef-full-width-alert-decoration">
        <span class="ef-full-width-alert-logo"></span>
        <span class="ef-full-width-alert-color-bar"></span>
        <div class="ef-full-width-alert-banner">
          <span class="ef-full-width-alert-banner-left"></span>
          <span class="ef-full-width-alert-banner-right"></span>
        </div>
      </div>

      <div class="ef-full-width-alert-content" :class="slotClass(classNames?.content, panelOpen)">
        <div class="ef-full-width-alert-scroll-area">
          <div ref="viewport" class="ef-full-width-alert-viewport-content" role="region" aria-label="内容" tabindex="0" @scroll="onScroll">
            <div class="ef-full-width-alert-body"><slot /></div>
          </div>
          <div ref="track" class="ef-full-width-alert-scrollbar" :data-scrolling="scrolling ? '' : undefined">
            <div class="ef-full-width-alert-thumb" :style="thumbStyle"></div>
          </div>
        </div>
      </div>

      <div class="ef-full-width-alert-actions">
        <div v-if="!hideCancel" class="ef-full-width-alert-action">
          <span aria-hidden="true" class="ef-full-width-alert-action-backing"></span>
          <RoundedButton
            :ref="setCancelRef"
            variant="default"
            :text="cancelText"
            :show-icon="showIcon"
            :disabled="busy"
            class="ef-full-width-alert-button"
            @click="cancel"
          >
            <template #icon><AlertCloseIcon /></template>
          </RoundedButton>
        </div>
        <div class="ef-full-width-alert-action">
          <span aria-hidden="true" class="ef-full-width-alert-action-backing"></span>
          <RoundedButton
            :ref="setConfirmRef"
            variant="primary"
            :text="confirmText"
            :show-icon="showIcon"
            :loading="busy"
            :disabled="busy"
            class="ef-full-width-alert-button"
            @click="confirm"
          >
            <template #icon><AlertTickIcon /></template>
          </RoundedButton>
        </div>
      </div>
    </template>
  </AlertModal>
</template>
