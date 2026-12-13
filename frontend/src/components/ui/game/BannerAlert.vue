<script setup lang="ts">
import AlertModal from './AlertModal.vue'
import BannerAlertContent from './BannerAlertContent.vue'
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
  width?: string | number
  height?: string | number
  classNames?: { backdrop?: SlotClassName; alert?: SlotClassName; content?: SlotClassName }
  onConfirm?: AlertAction
  onCancel?: AlertAction
  onDismiss?: AlertAction
  onClose?: AlertAction
  defaultOpen?: boolean
  modal?: boolean
  container?: string | HTMLElement
}>(), { dismissible: true, hideCancel: false, cancelText: '取消', confirmText: '确认', loading: false, showIcon: true, width: '30em', defaultOpen: false })

const open = defineModel<boolean>('open')
const emit = defineEmits<{ 'open-change': [open: boolean] }>()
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
    :width="width"
    :height="height"
    :class-names="classNames"
    :on-confirm="onConfirm"
    :on-cancel="onCancel"
    :on-dismiss="onDismiss"
    :on-close="onClose"
    :default-open="defaultOpen"
    :modal="modal"
    :container="container"
    popup-class="ef-banner-alert"
    backdrop-class="ef-banner-alert-backdrop"
    @open-change="emit('open-change', $event)"
  >
    <template #default="{ open: panelOpen, busy, setCancelRef, setConfirmRef, cancel, confirm }">
      <BannerAlertContent
        :open="panelOpen"
        :busy="busy"
        :hide-cancel="hideCancel"
        :cancel-text="cancelText"
        :confirm-text="confirmText"
        :show-icon="showIcon"
        :class-names="classNames"
        :set-cancel-ref="setCancelRef"
        :set-confirm-ref="setConfirmRef"
        @cancel="cancel"
        @confirm="confirm"
      >
        <slot />
      </BannerAlertContent>
    </template>
  </AlertModal>
</template>
