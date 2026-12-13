import { computed, ref, watch } from 'vue'

export type AlertAction = () => boolean | void | PromiseLike<boolean | void>
export type AlertActionKind = 'confirm' | 'cancel' | 'dismiss' | 'close'

export function useAlertActions(options: {
  open: () => boolean
  setOpen: (value: boolean) => void
  loading: () => boolean
  onConfirm?: AlertAction
  onCancel?: AlertAction
  onDismiss?: AlertAction
  onClose?: AlertAction
}) {
  const pending = ref(false)
  let locked = false
  let session = 0

  const busy = computed(() => options.loading() || pending.value)

  watch(options.open, () => {
    session += 1
    locked = false
    pending.value = false
  })

  async function run(kind: AlertActionKind) {
    if (!options.open() || locked || options.loading()) return
    locked = true
    pending.value = true
    const current = session
    try {
      const action = kind === 'confirm' ? options.onConfirm : kind === 'cancel' ? options.onCancel : kind === 'dismiss' ? options.onDismiss : undefined
      const result = await action?.()
      if (result === false || !options.open() || session !== current) return
      const closeResult = await options.onClose?.()
      if (closeResult !== false && options.open() && session === current) options.setOpen(false)
    } catch {
      // 回调拒绝或抛错时保留当前弹窗。
    } finally {
      locked = false
      if (options.open()) pending.value = false
    }
  }

  return { busy, run }
}
