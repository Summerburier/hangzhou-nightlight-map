<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'

const props = withDefaults(defineProps<{
  value?: number
  open?: boolean
  fullscreen?: boolean
  label?: string
  status?: string
  tagline?: string
  caption?: string
  hideDecor?: boolean
  onReveal?: () => void
  onExited?: () => void
}>(), { open: true, fullscreen: true, label: '加载中', status: 'LOADING', hideDecor: false })

defineOptions({ inheritAttrs: false })

const root = ref<HTMLElement | null>(null)
const mounted = ref(props.open)
const revealed = ref(false)
let fired = false
let timer: number | undefined

function reveal() {
  if (fired) return
  fired = true
  revealed.value = true
  props.onReveal?.()
}

function clearTimer() {
  if (timer !== undefined) window.clearTimeout(timer)
  timer = undefined
}

watch(() => props.open, (next) => {
  if (next) {
    clearTimer()
    mounted.value = true
    revealed.value = false
    fired = false
    return
  }
  if (!mounted.value) return
  clearTimer()
  timer = window.setTimeout(() => {
    reveal()
    mounted.value = false
    timer = undefined
    props.onExited?.()
  }, 2400)
})

const leaving = computed(() => mounted.value && !props.open)
const blocking = computed(() => mounted.value && (props.open || !revealed.value))
const indeterminate = computed(() => props.value === undefined)
const current = computed(() => (indeterminate.value ? 0 : Math.min(Math.max(props.value ?? 0, 0), 100)))
const shown = computed(() => (props.open ? current.value : 100))
const travelling = computed(() => indeterminate.value && props.open)

watch([leaving, root], ([value, node], _old, onCleanup) => {
  if (!value || !node) return
  const onStart = (event: TransitionEvent) => {
    if (event.target === node && event.propertyName === 'opacity') reveal()
  }
  node.addEventListener('transitionstart', onStart)
  onCleanup(() => node.removeEventListener('transitionstart', onStart))
}, { immediate: true })

watch([() => props.fullscreen, blocking, root], ([fullscreen, blocked, node], _old, onCleanup) => {
  if (!fullscreen || !blocked) return
  const page = document.documentElement
  const previousOverflow = page.style.overflow
  const previousFocus = document.activeElement
  page.style.overflow = 'hidden'
  node?.focus({ preventScroll: true })
  onCleanup(() => {
    page.style.overflow = previousOverflow
    if (previousFocus instanceof HTMLElement && previousFocus.isConnected) previousFocus.focus({ preventScroll: true })
  })
}, { immediate: true })

onBeforeUnmount(clearTimer)

const rootStyle = computed(() => ({
  '--ef-splash-progress': shown.value,
  '--ef-splash-percent': Math.round(shown.value),
}))

const progressClass = '[transition:--ef-splash-progress_500ms_var(--ease-exit),--ef-splash-percent_500ms_var(--ease-exit)]'
const leavingClass = '[transition:--ef-splash-progress_500ms_var(--ease-exit),--ef-splash-percent_500ms_var(--ease-exit),opacity_1s_var(--ease-standard)_1.4s]'

function onKeydown(event: KeyboardEvent) {
  if (props.fullscreen && blocking.value && event.key === 'Tab') event.preventDefault()
}
</script>

<template>
  <div
    v-if="mounted"
    v-bind="$attrs"
    ref="root"
    tabindex="-1"
    data-theme="dark"
    :data-state="open ? 'open' : 'closing'"
    :style="rootStyle"
    :class="[
      'overflow-hidden bg-surface text-ink outline-none [container-type:size]',
      fullscreen ? 'fixed inset-0 z-[var(--z-loader)]' : 'absolute inset-0',
      leaving ? leavingClass : progressClass,
      leaving && 'opacity-0',
      !blocking && 'pointer-events-none',
    ]"
    @keydown="onKeydown"
  >
    <div class="absolute inset-0 [--_status:max(var(--ef-splash-unit),var(--text-xs))] [--_tagline:max(calc(var(--ef-splash-unit)*1.5),var(--text-xs))] [--ef-splash-unit:0.625cqw] cq-portrait:[--ef-splash-unit:1.4815cqw]">
      <div
        v-if="$slots.backdrop"
        aria-hidden="true"
        class="absolute inset-0 blur-[calc((100_-_var(--ef-splash-progress))*0.08px)] *:size-full [&>img]:object-cover"
      >
        <slot name="backdrop" />
      </div>

      <div
        v-if="$slots.logo"
        class="absolute top-[min(calc(var(--ef-splash-unit)*27.625),calc(100%_-_var(--ef-splash-unit)*44.25))] left-[64.4531%] flex h-[calc(var(--ef-splash-unit)*16.75)] w-[calc(var(--ef-splash-unit)*16.5)] items-center justify-center cq-portrait:top-[min(calc(var(--ef-splash-unit)*50),41.667%)] cq-portrait:left-1/2 cq-portrait:h-[calc(var(--ef-splash-unit)*20.9375)] cq-portrait:w-[calc(var(--ef-splash-unit)*19.3125)] cq-portrait:-translate-1/2 [&>:is(img,svg)]:size-full [&>img]:object-contain"
      >
        <slot name="logo" />
      </div>

      <div class="absolute top-[min(calc(var(--ef-splash-unit)*63.375),calc(100%_-_var(--ef-splash-unit)*8.5))] right-[calc(var(--ef-splash-unit)*2)] left-[64.4531%] cq-portrait:top-auto cq-portrait:right-[calc(var(--ef-splash-unit)*4.625)] cq-portrait:bottom-[calc(var(--ef-splash-unit)*5.75)] cq-portrait:left-[calc(var(--ef-splash-unit)*4.625)]">
        <svg
          v-if="!hideDecor && !$slots.decor"
          viewBox="0 0 24 21"
          aria-hidden="true"
          class="absolute -top-[calc(var(--ef-splash-unit)*2.5)] -left-[calc(var(--ef-splash-unit)*3.375)] h-[calc(var(--ef-splash-unit)*1.3125)] w-[calc(var(--ef-splash-unit)*1.4375)] fill-action cq-portrait:hidden"
        >
          <path d="M0 0h11.6L5.8 10zM12.4 0H24l-5.8 10zM6.2 11h11.6L12 21z" />
        </svg>
        <div v-if="!hideDecor" aria-hidden="true" class="absolute bottom-full left-0">
          <slot name="decor">
            <div class="flex min-h-[calc(var(--ef-splash-unit)*4)] flex-col items-start justify-between gap-[calc(var(--ef-splash-unit)*0.5)] text-neutral-600">
              <svg viewBox="0 0 12 12" fill="none" stroke="currentColor" class="size-[calc(var(--ef-splash-unit)*1.125)]">
                <path d="M.5.5h11v11H.5zM6 3v6M3 6h6" />
              </svg>
              <p v-if="caption !== undefined || $slots.caption" class="font-latin text-[length:max(calc(var(--ef-splash-unit)*0.75),var(--text-micro))] leading-[1.2] font-medium tracking-label whitespace-pre-line text-ink-tertiary uppercase cq-portrait:hidden">
                <slot name="caption">{{ caption }}</slot>
              </p>
              <svg viewBox="0 0 62 18" fill="currentColor" class="h-[calc(var(--ef-splash-unit)*1.125)] w-[calc(var(--ef-splash-unit)*3.875)]">
                <template v-for="y in [0, 11]" :key="y">
                  <rect v-for="x in [0, 11, 22, 33, 44, 55]" :key="`${x}-${y}`" :x="x" :y="y" width="7" height="7" />
                </template>
              </svg>
            </div>
          </slot>
        </div>
        <span
          aria-hidden="true"
          class="mt-[calc(var(--ef-splash-unit)*1.25)] mb-[calc(var(--ef-splash-unit))] -ml-[calc(var(--ef-splash-unit)*21.625)] block h-0.5 w-[calc(var(--ef-splash-unit)*70)] bg-linear-to-r from-transparent via-neutral-0/10 to-transparent"
        ></span>
        <p v-if="tagline !== undefined || $slots.tagline" class="text-[length:var(--_tagline)] leading-[1.35] [overflow-wrap:anywhere]">
          <slot name="tagline">{{ tagline }}</slot>
        </p>
      </div>

      <div
        role="progressbar"
        :aria-label="label"
        aria-valuemin="0"
        aria-valuemax="100"
        :aria-valuenow="travelling ? undefined : shown"
        class="absolute top-0 left-0 h-full w-[calc(var(--ef-splash-unit)*1.25)] forced-colors:outline forced-colors:-outline-offset-1 forced-colors:outline-[CanvasText] cq-portrait:top-auto cq-portrait:bottom-[calc(var(--ef-splash-unit)*17.75_+_(var(--_status)_-_var(--ef-splash-unit))*1.25_+_(var(--_tagline)_-_var(--ef-splash-unit)*1.5)*1.35)] cq-portrait:h-[calc(var(--ef-splash-unit)*2.5)] cq-portrait:w-[82.4074%]"
      >
        <span v-if="travelling" class="absolute inset-0 overflow-hidden">
          <span class="absolute inset-x-0 top-0 h-2/5 animate-indeterminate-y bg-action motion-reduce:translate-y-3/4 forced-colors:bg-[Highlight] cq-portrait:inset-x-auto cq-portrait:inset-y-0 cq-portrait:left-0 cq-portrait:h-auto cq-portrait:w-2/5 cq-portrait:animate-indeterminate cq-portrait:motion-reduce:translate-x-3/4 cq-portrait:motion-reduce:translate-y-0" />
        </span>
        <span v-else class="absolute top-0 left-0 h-[calc(var(--ef-splash-progress)*1%)] w-full bg-action forced-colors:bg-[Highlight] cq-portrait:h-full cq-portrait:w-[calc(var(--ef-splash-progress)*1%)]" />

        <div
          aria-hidden="true"
          class="absolute top-[calc(var(--ef-splash-progress)*1%)] left-[calc(var(--ef-splash-unit)*3.125)] h-0 whitespace-nowrap cq-portrait:top-auto cq-portrait:-bottom-[calc(var(--ef-splash-unit)*1.75)] cq-portrait:left-[calc(var(--ef-splash-progress)*1%)] cq-portrait:ml-[calc(var(--ef-splash-unit)*0.75)]"
          :class="travelling && 'translate-y-[calc(var(--ef-splash-unit)*3)] cq-portrait:translate-y-0'"
        >
          <p v-if="!indeterminate" class="absolute bottom-[calc(var(--ef-splash-unit)*1.625)] left-0 leading-none text-action">
            <span class="mb-[calc(var(--ef-splash-unit)*0.25)] block h-[calc(var(--ef-splash-unit)*1.875)] w-[calc(var(--ef-splash-unit)*0.5)] rounded-[calc(var(--ef-splash-unit)*0.25)] bg-action"></span>
            <span class="text-[length:calc(var(--ef-splash-unit)*4.375)] font-medium tabular-nums [counter-reset:ef-splash_var(--ef-splash-percent)] before:content-[counter(ef-splash)]"></span>
            <span class="text-[length:calc(var(--ef-splash-unit)*3.25)]">%</span>
          </p>
          <p class="absolute -top-[calc(var(--ef-splash-unit)*0.5)] left-0 text-[length:var(--_status)] leading-[1.25] text-ink-tertiary">
            <span class="block h-[calc(var(--ef-splash-unit)*0.5)] w-[calc(var(--ef-splash-unit)*1.25)] border-x-[length:calc(var(--ef-splash-unit)*0.5)] border-current"></span>
            <slot name="status">{{ status }}</slot>
          </p>
        </div>
      </div>
    </div>

    <span
      v-if="leaving"
      aria-hidden="true"
      class="absolute inset-0 origin-left animate-fill bg-action [animation-delay:500ms] [animation-timing-function:cubic-bezier(1,0,0.7,1)] motion-reduce:hidden forced-colors:bg-[Highlight]"
    ></span>
  </div>
</template>
