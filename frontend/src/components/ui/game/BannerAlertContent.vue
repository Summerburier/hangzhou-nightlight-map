<script setup lang="ts">
import RoundedButton from './RoundedButton.vue'
import { AlertCloseIcon, AlertTickIcon } from './alert-icons'
import { useAlertGlitch } from './use-alert-glitch'

type SlotClassName = string | ((open: boolean) => string)

const props = withDefaults(defineProps<{
  open: boolean
  busy: boolean
  hideCancel?: boolean
  cancelText?: string
  confirmText?: string
  showIcon?: boolean
  classNames?: { content?: SlotClassName }
  setCancelRef?: (node: unknown) => void
  setConfirmRef?: (node: unknown) => void
}>(), { hideCancel: false, cancelText: '取消', confirmText: '确认', showIcon: true })

const emit = defineEmits<{ cancel: []; confirm: [] }>()
const { contentRef, actionsRef } = useAlertGlitch(() => props.open)
const slotClass = (value: SlotClassName | undefined) => (typeof value === 'function' ? value(props.open) : value)

function setContentRef(node: unknown) {
  contentRef.value = node instanceof HTMLElement ? node : null
}

function setActionsRef(node: unknown) {
  actionsRef.value = node instanceof HTMLElement ? node : null
}
</script>

<template>
  <div aria-hidden="true" class="ef-banner-alert__banner"><span></span><span></span></div>
  <div :ref="setContentRef" class="ef-banner-alert__content" :class="slotClass(classNames?.content)">
    <div class="ef-banner-alert__body"><slot /></div>
  </div>
  <div :ref="setActionsRef" class="ef-banner-alert__actions" :data-hide-cancel="hideCancel ? '' : undefined">
    <RoundedButton
      v-if="!hideCancel"
      :ref="setCancelRef"
      variant="default"
      :text="cancelText"
      :show-icon="showIcon"
      :disabled="busy"
      class="ef-banner-alert__button"
      @click="emit('cancel')"
    >
      <template #icon><AlertCloseIcon /></template>
    </RoundedButton>
    <RoundedButton
      :ref="setConfirmRef"
      variant="primary"
      :text="confirmText"
      :show-icon="showIcon"
      :disabled="busy"
      :loading="busy"
      class="ef-banner-alert__button"
      @click="emit('confirm')"
    >
      <template #icon><AlertTickIcon /></template>
    </RoundedButton>
  </div>
</template>
