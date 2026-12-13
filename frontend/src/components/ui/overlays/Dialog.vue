<script setup lang="ts">
import { provide, ref, useId, watchPostEffect } from 'vue'
import IconButton from '../controls/IconButton.vue'
import { dialogCloseKey } from '../context'

withDefaults(defineProps<{
  title: string
  description?: string
  placement?: 'center' | 'bottom' | 'left' | 'right'
  dismissible?: boolean
}>(), { placement: 'center', dismissible: true })

const open = defineModel<boolean>('open', { default: false })
provide(dialogCloseKey, () => { open.value = false })
const element = ref<HTMLDialogElement>()
const titleId = useId()
const descriptionId = useId()
const placementClasses = {
  center: 'm-auto max-w-[min(36rem,calc(100%-2rem))]',
  bottom: 'm-0 mt-auto max-h-[85dvh] w-full max-w-full',
  left: 'm-0 mr-auto h-dvh max-h-dvh w-[min(28rem,100%)]',
  right: 'm-0 ml-auto h-dvh max-h-dvh w-[min(28rem,100%)]',
}

watchPostEffect(() => {
  const dialog = element.value
  if (!dialog) return
  if (open.value && !dialog.open) dialog.showModal()
  if (!open.value && dialog.open) dialog.close()
})

function close() {
  if (!element.value?.open) open.value = false
}
</script>

<template>
  <slot name="trigger" :open="() => { open = true }" />
  <dialog
    ref="element" class="overflow-auto border border-ink bg-surface-raised p-0 text-ink backdrop:bg-black/55"
    :class="placementClasses[placement]" :aria-labelledby="titleId" :aria-describedby="description ? descriptionId : undefined"
    @close="close" @cancel="(event) => { if (!dismissible) event.preventDefault() }"
  >
    <div class="flex items-center justify-between gap-3 border-t-3 border-signal bg-surface-inverse px-4 py-3 text-ink-inverse">
      <h2 :id="titleId" class="text-lg font-bold">{{ title }}</h2>
      <IconButton v-if="dismissible" label="关闭" variant="inverse" size="sm" @click="open = false">×</IconButton>
    </div>
    <div class="p-4">
      <p v-if="description" :id="descriptionId" class="mb-3 text-sm text-ink-muted">{{ description }}</p>
      <slot />
    </div>
    <footer v-if="$slots.footer" class="border-t border-rule p-4"><slot name="footer" :close="() => { open = false }" /></footer>
  </dialog>
</template>
