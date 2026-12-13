import { onBeforeUnmount, onMounted, ref, watch, type Ref } from 'vue'

const DURATION = 650
const SAMPLES = 65

export function roundedSpringProgress(milliseconds: number) {
  const time = Math.max(0, milliseconds) / 1000
  const frequency = Math.sqrt(75)
  return 1 - Math.exp(-15 * time) * (Math.cos(frequency * time) + (15 / frequency) * Math.sin(frequency * time))
}

const offsets = Array.from({ length: SAMPLES + 1 }, (_, index) => ({
  offset: index / SAMPLES,
  time: (index / SAMPLES) * DURATION,
}))

function springPosition(time: number, start: number, end: number, velocity: number) {
  const seconds = time / 1000
  const frequency = Math.sqrt(75)
  return start + (end - start) * roundedSpringProgress(time) + (velocity * Math.exp(-15 * seconds) * Math.sin(frequency * seconds)) / frequency
}

function springVelocity(time: number, start: number, end: number, velocity: number) {
  const seconds = time / 1000
  const frequency = Math.sqrt(75)
  return Math.exp(-15 * seconds) * (velocity * Math.cos(frequency * seconds) + ((300 * (end - start) - 15 * velocity) / frequency) * Math.sin(frequency * seconds))
}

function translation(transform: string) {
  if (transform === 'none') return 0
  const values = transform.match(/^matrix\((.+)\)$/)?.[1]?.split(',')
  return values ? Number.parseFloat(values[4] ?? '0') : 0
}

export function useSpringHighlight(target: Ref<string | null>) {
  const element = ref<HTMLElement | null>(null)
  let previous: string | null = null
  let animation: Animation | null = null
  let movement = { start: 0, end: 0, velocity: 0 }
  let observer: ResizeObserver | undefined
  let media: MediaQueryList | undefined

  const settle = () => {
    animation?.cancel()
    animation = null
  }

  const update = (next: string | null) => {
    const node = element.value
    if (!node) return
    const before = previous
    previous = next
    if (!next) {
      settle()
      return
    }
    const from = animation
      ? getComputedStyle(node).transform
      : (() => {
          node.style.transform = before ?? next
          return getComputedStyle(node).transform
        })()
    const active = animation
    const velocity = active?.playState === 'running' && typeof active.currentTime === 'number'
      ? springVelocity(Number(active.currentTime), movement.start, movement.end, movement.velocity)
      : 0
    settle()
    node.style.transform = next
    if (!before || media?.matches || typeof node.animate !== 'function') return
    const start = translation(from)
    const end = translation(getComputedStyle(node).transform)
    if (Math.abs(end - start) < 0.01 && Math.abs(velocity) < 0.01) return
    movement = { start, end, velocity }
    const running = node.animate(
      offsets.map(({ offset, time }) => ({
        offset,
        transform: `translateX(${offset === 1 ? end : springPosition(time, start, end, velocity)}px)`,
      })),
      { duration: DURATION, easing: 'linear' },
    )
    animation = running
    running.onfinish = () => {
      if (animation === running) animation = null
    }
  }

  watch(target, update, { flush: 'post' })

  const onMediaChange = () => {
    if (media?.matches) settle()
  }

  onMounted(() => {
    media = window.matchMedia?.('(prefers-reduced-motion: reduce)')
    if (typeof ResizeObserver !== 'undefined' && element.value) {
      observer = new ResizeObserver(settle)
      observer.observe(element.value)
    }
    media?.addEventListener('change', onMediaChange)
    update(target.value)
  })

  onBeforeUnmount(() => {
    observer?.disconnect()
    media?.removeEventListener('change', onMediaChange)
    settle()
  })

  return element
}
