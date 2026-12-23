<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import { references, defaultLayerOpacities, modes, overlays as overlayOptions } from '../../config/map'
import type { LayerId, MapCatalog, MapMode, ThematicStackId, YearPair } from '../../types/map'
import TimeSeries from './TimeSeries.vue'
import type { MonthlyFrame } from '../../types/map'
import Button from '../ui/controls/Button.vue'
import { AccordionItem, IconButton, SectionTitle, Panel, Tabs, TabList, Tab, TabPanel } from '../ui'
import Checkbox from '../ui/controls/Checkbox.vue'
import Select from '../ui/controls/Select.vue'
import Slider from '../ui/controls/Slider.vue'
import Tooltip from '../ui/overlays/Tooltip.vue'

const referenceOrder = defineModel<typeof references>('referenceOrder', { required: true })
const referenceList = ref<HTMLElement>()
const referenceFiles = defineModel<string[]>('referenceFiles', { required: true })
const props = defineProps<{
  catalog: MapCatalog
  mode: MapMode
  pair: string
  frame?: MonthlyFrame
  year: number
  comparison: YearPair
  overlays: LayerId[]
  primaryVisible: boolean
  layerOrder: ThematicStackId[]
  layerOpacities: Record<ThematicStackId, number>
  candidateCount: number
}>()

const emit = defineEmits<{
  mode: [value: MapMode]
  pair: [value: string]
  frame: [MonthlyFrame | undefined]
  year: [value: number]
  compare: [side: 'fromYear' | 'toYear', value: number]
  toggle: [id: LayerId]
  togglePrimary: []
  reorder: [order: ThematicStackId[]]
  layerOpacity: [id: ThematicStackId, value: number]
  resetLayers: []
  clear: []
}>()

const expandedLayers = ref<Record<ThematicStackId, boolean>>({
  'candidate-zones': false,
  'primary-light': false,
  'light-ecology-overlap': false,
  'land-cover': false,
})

interface ActiveDrag {
  group: "reference" | "thematic"
  id: string
  fromIndex: number
  name: string
  color: string
  pointerId: number
  offsetX: number
  offsetY: number
  left: number
  top: number
  width: number
  dropSlot: number
}

const listEl = ref<HTMLElement>()
const activeDrag = ref<ActiveDrag | null>(null)
let prevBodyCursor = ''
let prevBodyUserSelect = ''

const modeOptions = modes.map(({ id, name }) => ({ id, name }))
const yearOptions = computed(() =>
  props.catalog.years.map((value) => ({ value: String(value), label: `${value} 年` })),
)
const fromOptions = computed(() =>
  yearOptions.value.map((item) => ({ ...item, disabled: Number(item.value) >= props.comparison.toYear })),
)
const toOptions = computed(() =>
  yearOptions.value.map((item) => ({ ...item, disabled: Number(item.value) <= props.comparison.fromYear })),
)

onBeforeUnmount(() => {
  finishDrag(false)
})

interface StackLayerMeta {
  id: ThematicStackId
  name: string
  color: string
  tip: string
  checked: boolean
}

function stackLayerMeta(id: ThematicStackId): StackLayerMeta {
  if (id === 'primary-light') {
    const modeLabel =
      props.mode === 'change' ? '夜光变化' : props.mode === 'compare' ? '夜光对比' : props.frame ? '月度夜光分布' : '年度夜光分布'
    return {
      id,
      name: modeLabel,
      color: '#F0A94A',
      tip: `主观测夜光辐亮度图层（默认不透明度 ${defaultLayerOpacities['primary-light']}%），随顶部观测模式自动联动，可直接叠加或单独调节透明度。`,
      checked: props.primaryVisible,
    }
  }
  const overlay = overlayOptions.find((entry) => entry.id === id)!
  let tip = overlay.detail
  if (overlay.id === 'land-cover') {
    tip = `${props.catalog.landCoverYear} 年 ESA WorldCover 生态地类参照，展示林地、永久水体与草本湿地分布（默认不透明度 ${defaultLayerOpacities['land-cover']}%）。`
  } else if (overlay.id === 'light-ecology-overlap') {
    tip = `增亮像元与生态空间叠置关系图，用于识别夜间灯光向生态边缘外溢区段（默认不透明度 ${defaultLayerOpacities['light-ecology-overlap']}%）。`
  } else if (overlay.id === 'candidate-zones') {
    tip = `结合暗夜基底、高生态覆盖与周边增亮梯度筛选的候选区轮廓（默认不透明度 ${defaultLayerOpacities['candidate-zones']}%）。`
  }
  return {
    id,
    name: overlay.name,
    color: overlay.color,
    tip,
    checked: props.overlays.includes(overlay.id),
  }
}

const stackItems = computed(() => props.layerOrder.map((id) => stackLayerMeta(id)))

function toggleLayer(meta: StackLayerMeta) {
  if (meta.id === 'primary-light') {
    emit('togglePrimary')
    return
  }
  emit('toggle', meta.id)
}

function toggleExpand(id: ThematicStackId) {
  expandedLayers.value[id] = !expandedLayers.value[id]
}

function showLineBefore(index: number): boolean {
  const drag = activeDrag.value
  if (!drag) return false
  return drag.dropSlot === index && index !== drag.fromIndex && index !== drag.fromIndex + 1
}

function showLineAfter(index: number): boolean {
  const drag = activeDrag.value
  if (!drag) return false
  return index === stackItems.value.length - 1 && drag.dropSlot === stackItems.value.length && drag.fromIndex !== stackItems.value.length - 1
}

function onWindowPointerMove(event: PointerEvent) {
  const drag = activeDrag.value
  if (!drag || event.pointerId !== drag.pointerId) return
  drag.top = event.clientY - drag.offsetY

  const list = drag.group === 'reference' ? referenceList : listEl
  const rows = Array.from(list.value?.querySelectorAll<HTMLElement>('[data-layer-id]') ?? [])
  let slot = rows.length
  for (let i = 0; i < rows.length; i++) {
    const rect = rows[i]!.getBoundingClientRect()
    if (event.clientY < rect.top + rect.height / 2) {
      slot = i
      break
    }
  }
  drag.dropSlot = slot
}

function onWindowPointerUp(event: PointerEvent) {
  const drag = activeDrag.value
  if (!drag || event.pointerId !== drag.pointerId) return
  finishDrag(true)
}

function onWindowPointerCancel(event: PointerEvent) {
  const drag = activeDrag.value
  if (!drag || event.pointerId !== drag.pointerId) return
  finishDrag(false)
}

function finishDrag(commit: boolean) {
  const drag = activeDrag.value
  window.removeEventListener('pointermove', onWindowPointerMove)
  window.removeEventListener('pointerup', onWindowPointerUp)
  window.removeEventListener('pointercancel', onWindowPointerCancel)
  if (!drag) return

  activeDrag.value = null
  document.body.style.cursor = prevBodyCursor
  document.body.style.userSelect = prevBodyUserSelect

  if (!commit) return
  const insertAt = drag.dropSlot > drag.fromIndex ? drag.dropSlot - 1 : drag.dropSlot
  if (insertAt !== drag.fromIndex) {
    if (drag.group === 'reference') {
      const next = [...referenceOrder.value]
      const [moved] = next.splice(drag.fromIndex, 1)
      if (!moved || moved.file !== drag.id) return
      next.splice(insertAt, 0, moved)
      referenceOrder.value = next
      return
    }
    if (props.layerOrder[drag.fromIndex] !== drag.id) return
    const next = [...props.layerOrder]
    const [moved] = next.splice(drag.fromIndex, 1)
    if (!moved) return
    next.splice(insertAt, 0, moved)
    emit('reorder', next)
  }
}

function startLayerDrag(item: StackLayerMeta | typeof references[number], index: number, event: PointerEvent) {
  if (event.button !== 0 || activeDrag.value) return
  const rowEl = (event.currentTarget as HTMLElement | null)?.closest<HTMLElement>('[data-layer-id]')
  if (!rowEl) return
  event.preventDefault()

  const rect = rowEl.getBoundingClientRect()
  prevBodyCursor = document.body.style.cursor
  prevBodyUserSelect = document.body.style.userSelect
  document.body.style.cursor = 'grabbing'
  document.body.style.userSelect = 'none'

  activeDrag.value = {
    group: 'file' in item ? 'reference' : 'thematic',
    id: 'file' in item ? item.file : item.id,
    fromIndex: index,
    name: item.name,
    color: item.color,
    pointerId: event.pointerId,
    offsetX: event.clientX - rect.left,
    offsetY: event.clientY - rect.top,
    left: rect.left,
    top: rect.top,
    width: rect.width,
    dropSlot: index,
  }

  window.addEventListener('pointermove', onWindowPointerMove)
  window.addEventListener('pointerup', onWindowPointerUp)
  window.addEventListener('pointercancel', onWindowPointerCancel)
}
</script>

<template>
  <section class="grid gap-5" aria-label="专题图层控制">
    <!-- 主观测模式切换（逐段错峰入场） -->
    <div class="grid gap-3 animate-shift-in [--shift-x:-8px] [animation-delay:110ms]">
      <SectionTitle :level="3">观测模式</SectionTitle>
      <Tabs label="观测方式" variant="block" size="sm" :model-value="mode"
        @update:model-value="value => { const entry = modes.find(item => item.id === value); if (entry) emit('mode', entry.id) }">
        <TabList label="观测方式" class="grid! grid-cols-3">
          <Tab v-for="entry in modeOptions" :key="entry.id" :value="entry.id" class="min-w-0 px-1! data-[state=active]:bg-action! data-[state=active]:text-on-action!">{{ entry.name }}</Tab>
        </TabList>
        <TabPanel v-for="entry in modeOptions" :key="entry.id" :value="entry.id" class="mt-0!">
          <Panel class="grid min-w-0 gap-3 border-t-0 p-3">
        <TimeSeries v-if="entry.id !== 'compare'" :catalog="catalog" :change="entry.id === 'change'" :frame="frame"
          :year="year" :pair="pair" @year="emit('year', $event)" @pair="emit('pair', $event)" @frame="emit('frame', $event)" />
        <div v-else class="grid grid-cols-2 gap-2.5">
          <label class="grid gap-1.5 text-[13px] font-medium text-ink-secondary">
            <span>左侧 · 早期</span>
            <Select
              variant="outline"
              size="sm"
              :model-value="String(comparison.fromYear)"
              :items="fromOptions"
              label="左侧早期年份"
              @update:model-value="(value) => typeof value === 'string' && emit('compare', 'fromYear', Number(value))"
            />
          </label>
          <label class="grid gap-1.5 text-[13px] font-medium text-ink-secondary">
            <span>右侧 · 晚期</span>
            <Select
              variant="outline"
              size="sm"
              :model-value="String(comparison.toYear)"
              :items="toOptions"
              label="右侧晚期年份"
              @update:model-value="(value) => typeof value === 'string' && emit('compare', 'toYear', Number(value))"
            />
          </label>
        </div>
          </Panel>
        </TabPanel>
      </Tabs>
    </div>

    <!-- 专题图层栈（PS / ArcGIS 风格手柄拖拽排序 + 默认收起的图层参数面板） -->
    <div class="grid gap-3 border-t border-line pt-4 animate-shift-in [--shift-x:-8px] [animation-delay:170ms]">
      <div class="flex items-center justify-between gap-2">
        <div class="min-w-0">
          <SectionTitle :level="3">专题图层</SectionTitle>
        </div>
        <Button variant="text" size="sm" class="shrink-0" :disabled="!overlays.length" @click="emit('clear')">清除叠加</Button>
      </div>

      <div ref="listEl" class="grid divide-y divide-line border-y border-line" role="list" aria-label="专题图层叠放顺序">
        <div
          v-for="(item, index) in stackItems"
          :key="item.id"
          role="listitem"
          :data-layer-id="item.id"
          class="relative grid gap-2 border py-2 pr-2.5 pl-3 transition-colors duration-(--duration-fast) before:pointer-events-none before:absolute before:inset-y-0 before:left-0 before:w-1 before:transition-colors before:duration-(--duration-fast) before:content-['']"
          :class="[
            activeDrag?.id === item.id
              ? 'border-dashed border-line-strong bg-surface-sunken/70 opacity-100'
              : item.checked
                ? 'bg-surface-muted/60'
                : 'hover:bg-surface-muted/40',
          ]"
        >
          <!-- PS / ArcGIS 插入引导线（上方） -->
          <div
            v-if="activeDrag?.group === 'thematic' && showLineBefore(index)"
            class="pointer-events-none absolute -top-1.5 right-0 left-0 z-20 flex items-center"
            aria-hidden="true"
          >
            <span class="size-2 shrink-0 bg-signal" />
            <span class="h-0.5 flex-1 bg-signal" />
          </div>

          <!-- 卡片主行：左侧抓手 + 色块 + 图层名，右侧 ArcGIS 参数展开按钮 + 显隐复选框 -->
          <div class="flex min-h-7 items-center justify-between gap-2">
            <div class="flex min-w-0 flex-1 items-center gap-2">
              <IconButton size="sm" class="touch-none cursor-grab" label="拖拽调整图层顺序"
                title="按住拖动调整图层上下顺序"
                @pointerdown="startLayerDrag(item, index, $event)"
              >
                <svg viewBox="0 0 12 16" class="h-3.5 w-2.5" fill="currentColor" aria-hidden="true">
                  <circle cx="3" cy="3" r="1.2" />
                  <circle cx="9" cy="3" r="1.2" />
                  <circle cx="3" cy="8" r="1.2" />
                  <circle cx="9" cy="8" r="1.2" />
                  <circle cx="3" cy="13" r="1.2" />
                  <circle cx="9" cy="13" r="1.2" />
                </svg>
              </IconButton>
              <span
                class="size-3 shrink-0 border border-black/20"
                :style="{ backgroundColor: item.color }"
                aria-hidden="true"
              />
              <div
                class="flex min-w-0 flex-1 cursor-pointer items-center gap-1"
                @click="toggleLayer(item)"
              >
                <Tooltip :label="item.tip" side="right" align="center">
                  <span
                    tabindex="0"
                    class="truncate text-[14px] font-semibold text-ink cursor-help decoration-line-strong/80 decoration-dotted underline-offset-4 transition-colors hover:text-accent-ink hover:underline focus-visible:outline-2 focus-visible:outline-focus"
                  >
                    {{ item.name }}
                  </span>
                </Tooltip>
                <span
                  v-if="item.id === 'candidate-zones' && item.checked"
                  class="shrink-0 font-tech text-xs font-semibold text-accent-ink tabular-nums"
                >
                  ({{ candidateCount }})
                </span>
              </div>
            </div>

            <div class="flex shrink-0 items-center gap-1.5" @click.stop>
              <Tooltip label="图层参数" side="top">
                <IconButton size="sm" :pressed="expandedLayers[item.id]" :aria-expanded="expandedLayers[item.id]" label="展开或收起图层参数"
                  @click="toggleExpand(item.id)"
                >
                  <svg
                    viewBox="0 0 12 12"
                    class="size-3 transition-transform duration-(--duration-fast)"
                    :class="expandedLayers[item.id] && 'rotate-180'"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.8"
                    aria-hidden="true"
                  >
                    <path d="M2.5 4.5 6 8l3.5-3.5" stroke-linecap="square" />
                  </svg>
                </IconButton>
              </Tooltip>

              <Checkbox
                :model-value="item.checked"
                :aria-label="item.name"
                class="shrink-0"
                @update:model-value="toggleLayer(item)"
              />
            </div>
          </div>

          <!-- 默认收起的 ArcGIS 风格图层参数展开框（可扩展更多单层参数） -->
          <div v-if="expandedLayers[item.id]" class="grid gap-2.5 border-t border-line pt-2.5" @click.stop>
            <div>
              <div class="mb-0.5 flex items-center justify-between text-xs text-ink-secondary">
                <span>不透明度</span>
                <div class="flex items-center gap-2">
                  <Button size="sm" variant="text"
                    v-if="layerOpacities[item.id] !== defaultLayerOpacities[item.id]"
                    type="button"
                    class="text-[13px] text-accent-ink underline-offset-2 hover:underline"
                    @click="emit('layerOpacity', item.id, defaultLayerOpacities[item.id])"
                  >
                    恢复默认 ({{ defaultLayerOpacities[item.id] }}%)
                  </Button>
                  <span class="font-tech font-bold text-ink tabular-nums">{{ layerOpacities[item.id] }}%</span>
                </div>
              </div>
              <Slider
                :model-value="layerOpacities[item.id]"
                :min="10"
                :max="100"
                :step="5"
                :marks="[{ value: 10, label: '10%' }, { value: 55, label: '55%' }, { value: 100, label: '100%' }]"
                :label="`${item.name}不透明度`"
                @update:model-value="(val) => { if (typeof val === 'number') emit('layerOpacity', item.id, val) }"
              />
            </div>
          </div>

          <!-- PS / ArcGIS 插入引导线（最末行下方） -->
          <div
            v-if="activeDrag?.group === 'thematic' && showLineAfter(index)"
            class="pointer-events-none absolute right-0 -bottom-1.5 left-0 z-20 flex items-center"
            aria-hidden="true"
          >
            <span class="size-2 shrink-0 bg-signal" />
            <span class="h-0.5 flex-1 bg-signal" />
          </div>
        </div>
      </div>
    </div>

    <AccordionItem :title="`参考图层 · ${referenceFiles.length} / ${references.length}`">
      <div ref="referenceList" class="grid gap-1" role="list" aria-label="参考图层叠放顺序">
        <div v-for="(entry, index) in referenceOrder" :key="entry.file" :data-layer-id="entry.file"
          role="listitem" class="flex items-center gap-2 border-y-2 border-transparent"
          :class="{
            'opacity-50': activeDrag?.id === entry.file,
            'border-t-signal!': activeDrag?.group === 'reference' && showLineBefore(index),
            'border-b-signal!': activeDrag?.group === 'reference' && index === referenceOrder.length - 1 && showLineBefore(index + 1),
          }">
           <IconButton size="sm" class="touch-none cursor-grab" label="拖拽调整参考图层顺序"
            title="按住拖动调整图层上下顺序"
            @pointerdown="startLayerDrag(entry, index, $event)"
           >
            <svg viewBox="0 0 12 16" class="h-3.5 w-2.5" fill="currentColor" aria-hidden="true">
              <circle cx="3" cy="3" r="1.2" />
              <circle cx="9" cy="3" r="1.2" />
              <circle cx="3" cy="8" r="1.2" />
              <circle cx="9" cy="8" r="1.2" />
              <circle cx="3" cy="13" r="1.2" />
              <circle cx="9" cy="13" r="1.2" />
            </svg>
           </IconButton>
          <Checkbox :model-value="referenceFiles.includes(entry.file)"
            @update:model-value="checked => referenceFiles = checked ? [...referenceFiles, entry.file] : referenceFiles.filter(file => file !== entry.file)">
            <span class="size-2" :style="{background:entry.color}"></span>{{ entry.name }}
          </Checkbox>
        </div>
      </div>
    </AccordionItem>
    <!-- 拖拽时跟随指针的完全不透明图层幽灵条（杜绝系统默认半透明残影与光标闪烁） -->
    <Teleport to="body">
      <div
        v-if="activeDrag"
        data-hud="drag-layer-preview"
        class="pointer-events-none fixed z-[9999] flex items-center gap-2 border border-signal bg-surface-raised px-3 py-2 text-ink shadow-xl"
        :style="{ left: `${activeDrag.left}px`, top: `${activeDrag.top}px`, width: `${activeDrag.width}px` }"
        aria-hidden="true"
      >
        <svg viewBox="0 0 12 16" class="h-3.5 w-2.5 shrink-0 text-accent-ink" fill="currentColor">
          <circle cx="3" cy="3" r="1.2" />
          <circle cx="9" cy="3" r="1.2" />
          <circle cx="3" cy="8" r="1.2" />
          <circle cx="9" cy="8" r="1.2" />
          <circle cx="3" cy="13" r="1.2" />
          <circle cx="9" cy="13" r="1.2" />
        </svg>
        <span class="size-3 shrink-0 border border-black/20" :style="{ backgroundColor: activeDrag.color }" />
        <span class="truncate text-[14px] font-semibold">{{ activeDrag.name }}</span>
      </div>
    </Teleport>
  </section>
</template>
