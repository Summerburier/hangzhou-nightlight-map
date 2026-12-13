import { onBeforeUnmount, ref, watch } from 'vue'

export function useDialogPresence(open: () => boolean, exitDuration: number, initial = false) {
  const mounted = ref(initial || open())
  const exiting = ref(false)
  let timer: number | undefined

  const clear = () => {
    if (timer !== undefined) window.clearTimeout(timer)
    timer = undefined
  }

  watch(open, (next) => {
    if (next) {
      clear()
      exiting.value = false
      mounted.value = true
      return
    }
    if (!mounted.value) return
    exiting.value = true
    clear()
    timer = window.setTimeout(() => {
      mounted.value = false
      exiting.value = false
      timer = undefined
    }, exitDuration)
  })

  onBeforeUnmount(clear)

  return { mounted, exiting }
}
