export function roundedGroupBoundary(event: KeyboardEvent) {
  if (event.defaultPrevented || (event.key !== 'Home' && event.key !== 'End')) return
  const root = event.currentTarget as HTMLElement | null
  const options = root?.querySelectorAll<HTMLButtonElement>('[data-rounded-option]:not([disabled]):not([aria-disabled="true"])')
  if (!options?.length) return
  const target = event.key === 'Home' ? options[0] : options[options.length - 1]
  if (!target) return
  event.preventDefault()
  target.focus()
  target.click()
}
