<script setup lang="ts">
import Dialog from './Dialog.vue'

withDefaults(defineProps<{
  title: string
  description?: string
  side?: 'left' | 'right' | 'bottom'
  size?: 'sm' | 'md' | 'lg'
  accent?: boolean
  modal?: boolean
  dismissible?: boolean
  closeLabel?: string
}>(), {
  side: 'right',
  size: 'md',
  accent: true,
  modal: true,
  dismissible: true,
  closeLabel: '关闭抽屉',
})

const open = defineModel<boolean>('open', { default: false })

const sizeClass = {
  sm: 'w-80',
  md: 'w-84 min-[80rem]:w-90',
  lg: 'w-[28rem]',
}

const sidePosition = {
  right: 'top-0 right-0 bottom-7 border-l border-line-strong',
  left: 'top-0 left-0 bottom-7 border-r border-line-strong',
  bottom: 'inset-x-0 bottom-0 max-h-[85dvh] border-t border-line-strong',
}

const accentClass = {
  right: 'border-l-3 border-l-action',
  left: 'border-r-3 border-r-action',
  bottom: 'border-t-3 border-t-action',
}

const closedTransform = {
  right: 'translate-x-full pointer-events-none',
  left: '-translate-x-full pointer-events-none',
  bottom: 'translate-y-full pointer-events-none',
}
</script>

<template>
  <!-- 模态抽屉复用 Dialog 焦点锁；非模态工作台抽屉保留 Endfield 原版斜纹顶带、行动色边线与旋转关闭按钮，且允许悬停操作地图 -->
  <Dialog
    v-if="modal"
    v-model:open="open"
    :title="title"
    :description="description"
    :placement="side"
    :dismissible="dismissible"
  >
    <template v-if="$slots.trigger" #trigger="slotProps"><slot name="trigger" v-bind="slotProps" /></template>
    <slot />
    <template v-if="$slots.footer" #footer="slotProps"><slot name="footer" v-bind="slotProps" /></template>
  </Dialog>

  <aside
    v-else
    :aria-label="title"
    :aria-hidden="!open"
    :data-side="side"
    :data-open="open ? '' : undefined"
    class="fixed z-(--z-nav) flex flex-col bg-surface text-ink shadow-lg transition-transform duration-(--duration-base) ease-exit"
    :class="[
      sidePosition[side],
      side !== 'bottom' && sizeClass[size],
      accent && accentClass[side],
      open ? 'translate-x-0 translate-y-0' : closedTransform[side],
    ]"
  >
    <!-- 参照上游 Drawer.tsx overlayHeader：斜纹深色标题带 + 悬停旋转 90° 的 24px 叉号按钮 -->
    <header class="hatch relative flex min-h-13 shrink-0 items-center justify-between gap-2 border-b border-line bg-surface-raised pr-12 pl-4 text-ink">
      <div class="min-w-0 py-2.5">
        <h2 class="font-display text-[22px] leading-tight font-bold tracking-tight text-ink">{{ title }}</h2>
        <p v-if="description" class="truncate text-xs text-ink-secondary">{{ description }}</p>
      </div>
      <button
        v-if="dismissible"
        type="button"
        :aria-label="closeLabel"
        class="group absolute top-1/2 right-1.5 inline-flex size-10 -translate-y-1/2 items-center justify-center text-ink transition-colors hover:text-accent-ink focus-visible:-outline-offset-2 focus-visible:outline-2 focus-visible:outline-focus"
        @click="open = false"
      >
        <svg
          viewBox="0 0 24 24"
          class="size-6 transition-transform duration-(--duration-base) ease-standard group-hover:rotate-90"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="square"
          aria-hidden="true"
        >
          <path d="M6 6 18 18M18 6 6 18" />
        </svg>
      </button>
    </header>

    <div class="atlas-scroll min-h-0 flex-1 overflow-x-hidden overflow-y-auto p-4">
      <slot />
    </div>

    <footer v-if="$slots.footer" class="flex shrink-0 flex-wrap justify-end gap-3 border-t border-line bg-surface-raised px-4 py-3">
      <slot name="footer" :close="() => { open = false }" />
    </footer>
  </aside>
</template>
