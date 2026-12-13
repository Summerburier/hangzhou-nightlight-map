<script setup lang="ts">
import { computed, nextTick, onScopeDispose, ref, shallowRef, watch } from 'vue'
import { getAnalysisCell, getCandidate, getStatistics } from '../api/map'
import BasemapSettingsPanel from '../components/map/BasemapSettingsPanel.vue'
import InspectorPanel from '../components/map/InspectorPanel.vue'
import KpiBar from '../components/map/KpiBar.vue'
import LayerPanel from '../components/map/LayerPanel.vue'
import MapCanvas from '../components/map/MapCanvas.vue'
import MapLegend from '../components/map/MapLegend.vue'
import SearchBox from '../components/map/SearchBox.vue'
import { Plus, Minus, Crosshair } from '../components/map/icons'
import SwipeControl from '../components/map/SwipeControl.vue'
import Button from '../components/ui/controls/Button.vue'
import ButtonGroup from '../components/ui/controls/ButtonGroup.vue'
import IconButton from '../components/ui/controls/IconButton.vue'
import Marquee from '../components/ui/graphics/Marquee.vue'
import AnimatedDialog from '../components/ui/game/AnimatedDialog.vue'
import { TopBar, SectionTitle } from '../components/ui'
import Drawer from '../components/ui/overlays/Drawer.vue'
import Tooltip from '../components/ui/overlays/Tooltip.vue'
import TooltipProvider from '../components/ui/overlays/TooltipProvider.vue'
import {
  clearSavedDefaultBasemap,
  defaultBasemap,
  defaultLayerOpacities,
  defaultLayerOrder,
  readSavedDefaultBasemap,
  resolveInitialBasemap,
  saveDefaultBasemap,
} from '../config/map'

import type {
  AnalysisCell,
  BasemapId,
  Candidate,
  CandidateDetail,
  LayerId,
  MapCatalog,
  MapMode,
  RegionOption,
  RegionalStatistics,
  ThematicStackId,
} from '../types/map'

// 解析 URL 永久链接参数（支持分享复现）
function readInitialUrlState() {
  const params = new URLSearchParams(window.location.search)
  const rawMode = params.get('mode')
  const mode: MapMode =
    rawMode === 'annual' || rawMode === 'compare' || rawMode === 'change' ? rawMode : 'change'
  const pair = params.get('pair')
  const year = Number(params.get('year'))
  const from = Number(params.get('from'))
  const to = Number(params.get('to'))
  const overlaysParam = params.get('overlays')
  const validOverlays: LayerId[] = ['land-cover', 'light-ecology-overlap', 'candidate-zones']
  const overlays = overlaysParam !== null
    ? overlaysParam
        .split(',')
        .filter((id): id is LayerId => validOverlays.includes(id as LayerId))
    : (['candidate-zones'] as LayerId[])
  const region = params.get('region') ?? '330100'
  const selected = params.get('selected')
  const lon = Number(params.get('lon'))
  const lat = Number(params.get('lat'))
  const z = Number(params.get('z'))
  const initialView =
    params.has('lon') && params.has('lat') && params.has('z') && Math.abs(lon) <= 180 && Math.abs(lat) <= 85 && Number.isFinite(z) && z >= 3 && z <= 18
      ? { lon, lat, zoom: z }
      : null
  return { mode, pair, year, from, to, overlays, region, selected, initialView }
}

const urlInit = readInitialUrlState()
const narrowToolbar = window.matchMedia('(max-width: 359px)')
const toolbarSize = ref<'sm' | 'md'>(narrowToolbar.matches ? 'sm' : 'md')
function syncToolbarSize() {
  toolbarSize.value = narrowToolbar.matches ? 'sm' : 'md'
}
narrowToolbar.addEventListener('change', syncToolbarSize)
onScopeDispose(() => narrowToolbar.removeEventListener('change', syncToolbarSize))

const props = defineProps<{ published: MapCatalog }>()
const catalog = shallowRef(props.published)
const referenceFiles = ref<string[]>([])
const frame = shallowRef(props.published.frames?.find(item =>
  item.filename === new URLSearchParams(location.search).get('frame') &&
  ((urlInit.mode === 'change' && item.group === 'difference') || (urlInit.mode === 'annual' && item.group === 'monthly'))
))
const mode = ref<MapMode>(urlInit.mode)

watch(mode, () => { frame.value = undefined })
const initialPair =
  props.published.pairs.find((entry) => entry.id === urlInit.pair) ??
  props.published.pairs.find((entry) => entry.id === props.published.defaultPair)!
const pair = ref(initialPair.id)
const year = ref(
  props.published.years.includes(urlInit.year) ? urlInit.year : initialPair.toYear,
)
const comparison = ref(
  props.published.years.includes(urlInit.from) &&
    props.published.years.includes(urlInit.to) &&
    urlInit.from < urlInit.to
    ? { id: `${urlInit.from}-${urlInit.to}`, fromYear: urlInit.from, toYear: urlInit.to }
    : { ...initialPair },
)

const overlays = ref<LayerId[]>(urlInit.overlays)
const savedDefaultBasemap = ref<BasemapId | null>(readSavedDefaultBasemap())
const basemap = ref<BasemapId>(resolveInitialBasemap())
const primaryVisible = ref(true)
const layerOrder = ref<ThematicStackId[]>([...defaultLayerOrder])
const layerOpacities = ref<Record<ThematicStackId, number>>({ ...defaultLayerOpacities })
const swipe = ref(50)
const graticuleVisible = ref(false)
const regionId = ref(catalog.value.regions?.some(region => region.id === urlInit.region) ? urlInit.region : "330100")
const stats = ref<RegionalStatistics>()
const statsLoading = ref(false)

const candidates = ref<Candidate[]>([])
const candidateStatus = ref<'idle' | 'loading' | 'ready' | 'error'>('idle')
const candidateReload = ref(0)
const selected = ref<Candidate>()
const hoveredId = ref<string | null>(null)
const detail = ref<CandidateDetail>()
const detailLoading = ref(false)
const detailFailed = ref(false)
const detailAttempt = ref(0)

const cellCoord = ref<[number, number] | null>(null)
const cellData = ref<AnalysisCell | null>(null)
const cellLoading = ref(false)
const cellFailed = ref(false)
const cellAttempt = ref(0)

const dockOpen = ref(true)
// 暗黑 / 白天模式状态（同步 html[data-theme]、meta[name="theme-color"] 与 localStorage）
const theme = ref<'dark' | 'light'>(
  typeof document !== 'undefined' && document.documentElement.dataset.theme === 'light' ? 'light' : 'dark',
)

function applyTheme(next: 'dark' | 'light') {
  theme.value = next
  document.documentElement.dataset.theme = next
  const meta = document.querySelector('meta[name="theme-color"]')
  if (meta) meta.setAttribute('content', next === 'light' ? '#f7f8fa' : '#1e2126')
  try {
    window.localStorage.setItem('atlas-theme', next)
  } catch {
    // 隐私模式禁用本地存储时静默降级
  }
}

function toggleTheme() {
  applyTheme(theme.value === 'dark' ? 'light' : 'dark')
}

// 右侧 OSM 风格图标轨展开的全高贴边抽屉（默认收起保持地图视野通透，点击对应图标展开）
const rightPanel = ref<'legend' | 'inspector' | 'kpi' | 'settings' | null>(null)
const inspectorOpen = computed({
  get: () => rightPanel.value === 'inspector',
  set: (v: boolean) => { rightPanel.value = v ? 'inspector' : null },
})
const inspectorTab = ref<'candidates' | 'cell'>('candidates')
const kpiOpen = computed({
  get: () => rightPanel.value === 'kpi',
  set: (v: boolean) => { rightPanel.value = v ? 'kpi' : null },
})
const showAbout = ref(false)
const showMobileSettings = ref(false)
const shareCopied = ref(false)
const shareFailed = ref(false)
const statsFailed = ref(false)

// 移动端状态：顶部搜索展开 + 三态 Bottom Sheet
const mobileSearchOpen = ref(false)
const mobileTab = ref<'layers' | 'legend' | 'stats' | 'inspect'>('layers')
const sheetSnap = ref<'peek' | 'half' | 'full'>('peek')
const sheetDragging = ref(false)
const dragHeightPx = ref<number | null>(null)
let dragStartY = 0
let dragStartHeight = 0
let sheetMoved = false

function toggleRightPanel(panel: 'legend' | 'inspector' | 'kpi' | 'settings') {
  rightPanel.value = rightPanel.value === panel ? null : panel
}

const rightDrawerOpen = computed({
  get: () => rightPanel.value !== null,
  set: (v: boolean) => { if (!v) rightPanel.value = null },
})

const rightDrawerTitle = computed(() => {
  if (rightPanel.value === 'legend') return '图例'
  if (rightPanel.value === 'inspector') return '空间核查'
  if (rightPanel.value === 'kpi') return '区域统计'
  if (rightPanel.value === 'settings') return '地图与底图设置'
  return ''
})

const readout = ref({ position: '119.650° E · 29.880° N', zoom: 'Z9.0' })
const mapViewState = ref<{ lon: number; lat: number; zoom: number } | null>(urlInit.initialView)
const canvas = ref<InstanceType<typeof MapCanvas>>()

const regions = computed<RegionOption[]>(
  () => catalog.value.regions ?? [{ id: '330100', name: '杭州市全域' }],
)
const displayedPair = computed(() => catalog.value.pairs.find((entry) => entry.id === pair.value))
const period = computed(() => (mode.value === 'compare' ? comparison.value.id : pair.value))
const periodAvailable = computed(
  () => !frame.value && mode.value !== 'annual' && catalog.value.pairs.some((entry) => entry.id === period.value),
)
const activeOverlays = computed(() =>
  overlays.value.filter((id) => (periodAvailable.value && period.value === catalog.value.defaultPair) || id === 'land-cover'),
)
const candidateVisible = computed(() => activeOverlays.value.includes('candidate-zones'))

const caption = computed(() => {
  if (frame.value) return frame.value.label
  if (mode.value === 'annual') return `${year.value}`
  const entry = mode.value === 'compare' ? comparison.value : displayedPair.value
  return entry ? `${entry.fromYear}—${entry.toYear}` : '—'
})

const modeShortLabel = computed(() =>
  frame.value ? (mode.value === 'change' ? '同月差值' : '月度重建') : mode.value === 'change' ? '变化图' : mode.value === 'compare' ? '双期卷帘' : '年度分布',
)

const displayedLayers = computed(() => {
  const primaryId: LayerId = mode.value === 'change' ? 'night-light-change' : 'night-lights'
  return layerOrder.value.flatMap((stackId) => {
    if (stackId === 'primary-light') {
      if (!primaryVisible.value) return []
      const layer = catalog.value.layers.find((entry) => entry.id === primaryId)
      const legend = layer && catalog.value.legends[layer.legendId]
      return layer && legend ? [{ id: layer.id, name: layer.name, legend }] : []
    }
    if (!activeOverlays.value.includes(stackId)) return []
    const layer = catalog.value.layers.find((entry) => entry.id === stackId)
    const legend = layer && catalog.value.legends[layer.legendId]
    return layer && legend ? [{ id: layer.id, name: layer.name, legend }] : []
  })
})

const sources = computed(() => Object.entries(catalog.value.sources))

const sheetStyle = computed(() => {
  if (dragHeightPx.value !== null) return { height: `${dragHeightPx.value}px` }
  if (sheetSnap.value === 'full') return { height: '82dvh' }
  if (sheetSnap.value === 'half') return { height: '48dvh' }
  return { height: '86px' }
})

function setDefaultBasemap(id: BasemapId) {
  saveDefaultBasemap(id)
  savedDefaultBasemap.value = id
}

function resetDefaultBasemap() {
  clearSavedDefaultBasemap()
  savedDefaultBasemap.value = null
  basemap.value = defaultBasemap
}

function setLayerOpacity(id: ThematicStackId, value: number) {
  layerOpacities.value = { ...layerOpacities.value, [id]: value }
}

function resetThematicLayers() {
  layerOrder.value = [...defaultLayerOrder]
  layerOpacities.value = { ...defaultLayerOpacities }
  primaryVisible.value = true
}

function setComparison(side: 'fromYear' | 'toYear', value: number) {
  const next = { ...comparison.value, [side]: value }
  if (next.fromYear >= next.toYear) return
  comparison.value = { ...next, id: `${next.fromYear}-${next.toYear}` }
}

function toggleOverlay(id: LayerId) {
  overlays.value = overlays.value.includes(id)
    ? overlays.value.filter((layer) => layer !== id)
    : [...overlays.value, id]
}

function ensureCandidatesEnabled() {
  if (!overlays.value.includes('candidate-zones')) {
    overlays.value = [...overlays.value, 'candidate-zones']
  }
}

function selectRegion(region: RegionOption) {
  regionId.value = region.id
  if (region.center && region.zoom) {
    canvas.value?.focusRegion(region.center, region.zoom)
  }
}

async function selectCandidate(candidate: Candidate, locate = false) {
  selected.value = candidate
  inspectorOpen.value = true
  inspectorTab.value = 'candidates'
  mobileTab.value = 'inspect'
  sheetSnap.value = 'half'

  await nextTick()
  if (locate) {
    const isMobile = !window.matchMedia('(min-width: 64rem)').matches
    const extraBottom = isMobile ? Math.round(window.innerHeight * 0.48) : 0
    canvas.value?.locate(candidate.id, extraBottom)
  }
}

function clearCandidate() {
  selected.value = undefined
  inspectorTab.value = 'candidates'
}

function handleMapClick(coord: [number, number]) {
  cellCoord.value = coord
  inspectorOpen.value = true
  inspectorTab.value = 'cell'
  mobileTab.value = 'inspect'
  sheetSnap.value = 'half'
}

function clearCell() {
  cellCoord.value = null
  cellData.value = null
  cellFailed.value = false
}

function openMobileSection(tab: 'layers' | 'legend' | 'stats' | 'inspect') {
  mobileTab.value = tab
  sheetSnap.value = sheetSnap.value === 'peek' ? 'half' : sheetSnap.value
}

// 移动端 Bottom Sheet 手势拖拽
function onSheetPointerDown(event: PointerEvent) {
  const target = event.currentTarget as HTMLElement
  target.setPointerCapture(event.pointerId)
  sheetMoved = false
  sheetDragging.value = true
  dragStartY = event.clientY
  const sheet = target.closest('.atlas-mobile-sheet') as HTMLElement | null
  dragStartHeight = sheet?.getBoundingClientRect().height ?? 86
  dragHeightPx.value = dragStartHeight
}

function onSheetPointerMove(event: PointerEvent) {
  if (!sheetDragging.value) return
  const deltaY = dragStartY - event.clientY
  if (Math.abs(deltaY) > 5) sheetMoved = true
  const nextHeight = Math.max(82, Math.min(window.innerHeight * 0.86, dragStartHeight + deltaY))
  dragHeightPx.value = nextHeight
}

function onSheetPointerUp(event: PointerEvent) {
  if (!sheetDragging.value) return
  const target = event.currentTarget as HTMLElement
  if (target.hasPointerCapture(event.pointerId)) target.releasePointerCapture(event.pointerId)
  const h = dragHeightPx.value ?? 86
  const vh = window.innerHeight
  if (h < vh * 0.24) sheetSnap.value = 'peek'
  else if (h < vh * 0.65) sheetSnap.value = 'half'
  else sheetSnap.value = 'full'
  sheetDragging.value = false
  dragHeightPx.value = null
}

function cycleSheet() {
  if (sheetMoved) { sheetMoved = false; return }
  sheetSnap.value = sheetSnap.value === 'peek' ? 'half' : 'peek'
}

async function sharePermalink() {
  shareFailed.value = false
  try {
    await navigator.clipboard.writeText(window.location.href)
    shareCopied.value = true
    window.setTimeout(() => { shareCopied.value = false }, 2200)
  } catch {
    shareFailed.value = true
  }
}

// 切换模式到卷帘时，在移动端自动收起 Bottom Sheet 让出视野
watch(mode, (next) => {
  if (next === 'compare' && !window.matchMedia('(min-width: 64rem)').matches) {
    sheetSnap.value = 'peek'
  }
})

// 同步统计（随对比期与行政区变化）
watch(
  [catalog, period, regionId, mode, frame],
  async ([cat, activePeriod, reg], _prev, onCleanup) => {
    stats.value = undefined
    statsFailed.value = false
    statsLoading.value = false
    if (!periodAvailable.value) return
    const queryPair = activePeriod
    const controller = new AbortController()
    onCleanup(() => controller.abort())
    statsLoading.value = true
    try {
      const response = await getStatistics(cat.version, queryPair, reg, controller.signal)
      if (!controller.signal.aborted) stats.value = response
    } catch {
      if (!controller.signal.aborted) statsFailed.value = true
    } finally {
      if (!controller.signal.aborted) statsLoading.value = false
    }
  },
  { immediate: true },
)

// 同步候选区详情
watch([catalog, mode, period, candidateVisible], () => {
  if (selected.value && (!candidateVisible.value || selected.value.pair !== period.value)) {
    selected.value = undefined
  }
})

watch([selected, detailAttempt], async ([candidate], _prev, onCleanup) => {
  detail.value = undefined
  detailFailed.value = false
  detailLoading.value = false
  if (!candidate) return
  const controller = new AbortController()
  onCleanup(() => controller.abort())
  detailLoading.value = true
  try {
    const response = await getCandidate(candidate.id, catalog.value.version, controller.signal)
    if (!controller.signal.aborted) detail.value = response
  } catch {
    if (!controller.signal.aborted) detailFailed.value = true
  } finally {
    if (!controller.signal.aborted) detailLoading.value = false
  }
})

// 同步点击网格点查（GET /api/v1/analysis-cells）
watch([cellCoord, cellAttempt, period, mode, catalog, frame], async ([coord], _prev, onCleanup) => {
  cellData.value = null
  cellFailed.value = false
  cellLoading.value = false
  if (!coord) return
  const activePair = periodAvailable.value ? period.value : undefined
  const controller = new AbortController()
  onCleanup(() => controller.abort())
  cellLoading.value = true
  try {
    const response = await getAnalysisCell(
      catalog.value.version,
      coord[0],
      coord[1],
      activePair ?? '',
      controller.signal,
    )
    if (!controller.signal.aborted) cellData.value = response.item
  } catch {
    if (!controller.signal.aborted) cellFailed.value = true
  } finally {
    if (!controller.signal.aborted) cellLoading.value = false
  }
})

// URL 永久链接同步（可复现状态）
watch(
  [mode, pair, year, comparison, overlays, regionId, selected, mapViewState, frame],
  () => {
    const params = new URLSearchParams()
    params.set('mode', mode.value)
    if (frame.value) params.set('frame',frame.value.filename)
    if (mode.value === 'annual') params.set('year', String(year.value))
    else if (mode.value === 'compare') {
      params.set('from', String(comparison.value.fromYear))
      params.set('to', String(comparison.value.toYear))
    } else {
      params.set('pair', pair.value)
    }
    params.set('overlays', overlays.value.join(','))
    if (regionId.value !== '330100') params.set('region', regionId.value)
    if (selected.value) params.set('selected', selected.value.id)
    if (mapViewState.value) {
      params.set('lon', String(mapViewState.value.lon))
      params.set('lat', String(mapViewState.value.lat))
      params.set('z', String(mapViewState.value.zoom))
    }
    const nextUrl = `${window.location.pathname}?${params.toString()}`
    window.history.replaceState(null, '', nextUrl)
  },
  { deep: true },
)

// 首次载入时如 URL 指定了候选区 ID，待候选区加载完成后自动选中定位
watch(candidates, (list) => {
  if (urlInit.selected && !selected.value && list.length) {
    const match = list.find((c) => c.id === urlInit.selected)
    if (match) void selectCandidate(match, !urlInit.initialView)
    urlInit.selected = null
  }
})


</script>

<template>
  <TooltipProvider>
    <main
      class="atlas-workbench"
      :data-dock-open="dockOpen"
      :data-inspector-open="inspectorOpen"
      :data-sheet-expanded="sheetSnap !== 'peek'"
      aria-label="杭州夜间灯光与生态空间交互地图工作台"
    >
    <!-- 1. 全画布主视图（100vw × 100dvh） -->
    <MapCanvas :reference-files="referenceFiles" :frame="frame"
      ref="canvas"
      :catalog="catalog"
      :basemap="basemap"
      :theme="theme"
      :mode="mode"
      :year="year"
      :from-year="comparison.fromYear"
      :to-year="comparison.toYear"
      :pair="period"
      :overlays="activeOverlays"
      :primary-visible="primaryVisible"
      :layer-order="layerOrder"
      :layer-opacities="layerOpacities"
      :swipe="swipe"
      :selected-id="selected?.id ?? null"
      :hovered-id="hoveredId"
      :clicked-coord="cellCoord"
      :candidate-reload="candidateReload"
      :graticule-visible="graticuleVisible"
      :initial-view="urlInit.initialView"
      :mobile-tools-offset="sheetSnap === 'peek'"
      @select="selectCandidate($event, true)"
      @hover-candidate="hoveredId = $event"
      @candidates="candidates = $event"
      @candidate-status="candidateStatus = $event"
      @map-click="handleMapClick"
      @view-change="mapViewState = $event"
      @readout="readout = $event"
      @toggle-graticule="graticuleVisible = !graticuleVisible"
    />

    <!-- 双期卷帘交互层 -->
    <SwipeControl
      v-if="mode === 'compare'"
      :position="swipe"
      :from-year="comparison.fromYear"
      :to-year="comparison.toYear"
      :dock-open="dockOpen"
      :inspector-open="rightDrawerOpen"
      :kpi-open="kpiOpen"
      :mobile-sheet-snap="sheetSnap"
      :mobile-search-open="mobileSearchOpen"
      @change="swipe = $event"
    />

    <!-- 2. 桌面端：左侧 Google Maps 风格（收起仅保留顶部 3 横展开按钮，展开为完整侧栏带 TopBar 风格 × 关闭钮与分步入场动效） -->
    <aside
      class="hidden desktop:flex fixed top-0 bottom-7 left-0 z-(--z-nav) flex-col border-r border-line-strong bg-surface shadow-lg transition-[width] duration-(--duration-base) ease-exit"
      :class="dockOpen ? 'w-90' : 'w-14'"
      aria-label="主控工作台"
    >
        <!-- 收起态：仅保留 1 枚清晰三横（≡）展开按钮，无冗余图标 -->
        <div v-if="!dockOpen" class="flex h-full flex-col items-center border-t-3 border-t-signal bg-surface-raised pt-3.5">
          <Tooltip label="展开主控侧栏" side="right">
            <IconButton variant="control" size="md" label="展开主控侧栏" @click="dockOpen = true">
              <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="square" aria-hidden="true">
                <path d="M4 6.5h16M4 12h16M4 17.5h16" />
              </svg>
            </IconButton>
          </Tooltip>
        </div>

        <!-- 展开态：加大主标题 + 充裕间距搜索栏 + 错峰入场动效 -->
        <template v-else>
          <header class="relative z-20 grid shrink-0 gap-3 border-b border-line bg-surface-raised pb-3">
            <div class="relative flex items-center justify-between bg-action pr-2">
              <SectionTitle variant="band" :level="1" eyebrow="杭州 · 夜间灯光与生态空间">寻找城市最后的黑夜</SectionTitle>
              <Tooltip label="收起侧栏" side="right">
                <IconButton variant="plain" size="md" class="group shrink-0 bg-transparent! text-on-action! hover:bg-black/10!" label="收起左侧边栏" @click="dockOpen = false">
                  <svg
                    viewBox="0 0 24 24"
                    class="size-5 transition-transform duration-(--duration-base) ease-standard group-hover:rotate-90"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2.1"
                    stroke-linecap="square"
                    aria-hidden="true"
                  >
                    <path d="M6 6 18 18M18 6 6 18" />
                  </svg>
                </IconButton>
              </Tooltip>
            </div>

            <div class="relative z-20 mx-4 animate-shift-in [--shift-x:-8px] [animation-delay:75ms]">
              <SearchBox
                :candidates="candidates"
                :regions="regions"
                :candidate-visible="candidateVisible"
                enable-shortcut
                @select-candidate="selectCandidate($event, true)"
                @select-region="selectRegion"
                @hover-candidate="hoveredId = $event"
                @enable-candidates="ensureCandidatesEnabled"
              />
            </div>
          </header>

          <div class="atlas-scroll relative z-0 grid min-h-0 flex-1 content-start gap-4 overflow-y-auto p-4">
            <LayerPanel v-model:reference-files="referenceFiles" :frame="frame" @frame="frame = $event" :catalog="catalog"
              :mode="mode"
              :pair="pair"
              :year="year"
              :comparison="comparison"
              :period-available="periodAvailable && period === catalog.defaultPair"
              :overlays="activeOverlays"
              :primary-visible="primaryVisible"
              :layer-order="layerOrder"
              :layer-opacities="layerOpacities"
              :candidate-count="candidates.length"
              @mode="mode = $event"
              @pair="pair = $event"
              @year="year = $event"
              @compare="setComparison"
              @toggle="toggleOverlay"
              @toggle-primary="primaryVisible = !primaryVisible"
              @reorder="layerOrder = $event"
              @layer-opacity="setLayerOpacity"
              @reset-layers="resetThematicLayers"
              @clear="overlays = []"
            />
          </div>
        </template>
      </aside>

      <!-- 3. 桌面端：右侧 OpenStreetMap 风格垂直图标轨（40px 控件 + 22px 粗描边清晰 SVG，按钮间留白防拥挤） -->
      <nav
        aria-label="地图工具与数据面板图标轨"
        class="hidden desktop:flex fixed top-3 z-(--z-nav) flex-col items-stretch gap-2.5 transition-[right] duration-(--duration-base) ease-exit"
        :class="rightDrawerOpen ? 'right-[21.75rem] min-[80rem]:right-[23.25rem]' : 'right-3'"
      >
        <!-- 指北针（放大制图级北向箭标，视觉醒目清晰） -->
        <div
          class="grid justify-items-center gap-1 border border-line-strong border-t-3 border-t-signal bg-map-label px-2 py-2.5 text-ink shadow-md backdrop-blur-md"
          role="img"
          aria-label="指北针，正北向上"
        >
          <strong class="font-tech text-sm leading-none font-bold tracking-wider text-accent-ink">N</strong>
          <svg viewBox="0 0 28 36" class="h-9 w-7" aria-hidden="true">
            <path d="M14 2 25 32 14 25 3 32Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="miter" />
            <path d="M14 2v23L3 32Z" fill="currentColor" />
            <path d="M14 25v7" stroke="currentColor" stroke-width="1.4" opacity="0.55" />
            <path d="M1.5 18h2.5M24 18h2.5" stroke="currentColor" stroke-width="1.4" opacity="0.55" />
          </svg>
        </div>

        <!-- OSM 组 1：缩放、复位与经纬网 -->
        <ButtonGroup orientation="vertical" gap="sm" class="border border-line-strong bg-map-label p-1.5 shadow-md backdrop-blur-md" aria-label="缩放、复位与经纬网">
          <Tooltip label="放大地图" side="left">
            <IconButton variant="control" size="md" label="放大地图" @click="canvas?.zoom(1)">
              <Plus class="size-5" />
            </IconButton>
          </Tooltip>
          <Tooltip label="缩小地图" side="left">
            <IconButton variant="control" size="md" label="缩小地图" @click="canvas?.zoom(-1)">
              <Minus class="size-5" />
            </IconButton>
          </Tooltip>
          <Tooltip label="复位至杭州全境" side="left">
            <IconButton variant="control" size="md" label="复位至杭州全境" @click="canvas?.reset()">
              <Crosshair class="size-5" />
            </IconButton>
          </Tooltip>
          <Tooltip label="切换经纬网格" side="left">
            <IconButton
              :variant="graticuleVisible ? 'accent' : 'control'"
              size="md"
              :pressed="graticuleVisible"
              label="切换经纬网格"
              @click="graticuleVisible = !graticuleVisible"
            >
              <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <circle cx="12" cy="12" r="9" />
                <ellipse cx="12" cy="12" rx="4.2" ry="9" />
                <path d="M3.5 9h17M3.5 15h17" />
              </svg>
            </IconButton>
          </Tooltip>
        </ButtonGroup>

        <!-- OSM 组 2：动态图例 / 检视与证据 / 区域统计 / 分享 / 数据说明弹窗 -->
        <ButtonGroup orientation="vertical" gap="sm" class="border border-line-strong bg-map-label p-1.5 shadow-md backdrop-blur-md" aria-label="数据标注与检视面板">
          <Tooltip label="动态专题图例" side="left">
            <IconButton
              :variant="rightPanel === 'legend' ? 'accent' : 'control'"
              size="md"
              :pressed="rightPanel === 'legend'"
              label="展开或收起动态图例"
              @click="toggleRightPanel('legend')"
            >
              <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" aria-hidden="true">
                <rect x="3" y="4.5" width="4.5" height="4.5" fill="currentColor" stroke="none" />
                <path d="M10.5 6.75h10.5" stroke-linecap="square" />
                <rect x="3" y="10" width="4.5" height="4.5" fill="currentColor" stroke="none" />
                <path d="M10.5 12.25h10.5" stroke-linecap="square" />
                <rect x="3" y="15.5" width="4.5" height="4.5" fill="currentColor" stroke="none" />
                <path d="M10.5 17.75h10.5" stroke-linecap="square" />
              </svg>
            </IconButton>
          </Tooltip>

          <Tooltip :label="`检视与核查证据 (${candidates.length})`" side="left">
            <IconButton
              :variant="rightPanel === 'inspector' ? 'accent' : 'control'"
              size="md"
              class="relative"
              :pressed="rightPanel === 'inspector'"
              label="展开或收起检视与证据面板"
              @click="toggleRightPanel('inspector')"
            >
              <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" aria-hidden="true">
                <path d="M4 4.5h16v15H4z" />
                <path d="M8 9.5h8M8 14h5" stroke-linecap="square" />
              </svg>
              <span
                v-if="candidates.length"
                class="pointer-events-none absolute -top-1 -right-1 grid min-w-4.5 place-items-center bg-signal px-1 font-tech text-[13px] leading-4 font-bold text-on-action tabular-nums"
              >
                {{ candidates.length }}
              </span>
            </IconButton>
          </Tooltip>

          <Tooltip label="查看统计" side="left">
            <IconButton
              :variant="rightPanel === 'kpi' ? 'accent' : 'control'"
              size="md"
              :pressed="rightPanel === 'kpi'"
              label="展开或收起区域统计"
              @click="toggleRightPanel('kpi')"
            >
              <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="square" aria-hidden="true">
                <path d="M4 19.5h16M7 16v-5m5 5V6.5m5 9.5V8.5" />
              </svg>
            </IconButton>
          </Tooltip>

          <Tooltip :label="shareFailed ? '复制失败，请手动复制地址栏' : shareCopied ? '已复制视图链接' : '分享当前视图链接'" side="left">
            <IconButton
              :variant="shareCopied ? 'accent' : 'control'"
              size="md"
              label="分享当前视图链接"
              @click="sharePermalink"
            >
              <svg v-if="shareCopied" viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="square" aria-hidden="true">
                <path d="M4.5 12.5 9.5 17.5 19.5 6.5" />
              </svg>
              <svg v-else viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="square" aria-hidden="true">
                <path d="M14 4.5h5.5V10M19.5 4.5l-9 9M19.5 14.5v5h-15v-15h5" />
              </svg>
            </IconButton>
          </Tooltip>

          <Tooltip label="底图与地图设置" side="left">
            <IconButton
              :variant="rightPanel === 'settings' ? 'accent' : 'control'"
              size="md"
              :pressed="rightPanel === 'settings'"
              label="打开底图与地图设置"
              @click="toggleRightPanel('settings')"
            >
              <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" aria-hidden="true">
                <path d="M4 7h5M13 7h7M9 4.5v5M4 12h11M19 12h1M15 9.5v5M4 17h4M12 17h8M8 14.5v5" />
              </svg>
            </IconButton>
          </Tooltip>

          <Tooltip :label="theme === 'dark' ? '切换至白昼模式' : '切换至暗黑模式'" side="left">
            <IconButton
              variant="control"
              size="md"
              :pressed="theme === 'light'"
              :label="theme === 'dark' ? '切换至白昼模式' : '切换至暗黑模式'"
              @click="toggleTheme"
            >
              <svg v-if="theme === 'dark'" viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="square" aria-hidden="true">
                <circle cx="12" cy="12" r="4.5" />
                <path d="M12 2.5v2.5M12 19v2.5M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M2.5 12H5M19 12h2.5M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8" />
              </svg>
              <svg v-else viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="miter" aria-hidden="true">
                <path d="M20.5 14.5A8.5 8.5 0 1 1 9.5 3.5a7 7 0 0 0 11 11Z" />
              </svg>
            </IconButton>
          </Tooltip>

          <Tooltip label="数据说明与制图口径" side="left">
            <IconButton
              variant="control"
              size="md"
              label="打开数据说明弹窗"
              @click="showAbout = true"
            >
              <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="square" aria-hidden="true">
                <circle cx="12" cy="12" r="9" />
                <path d="M12 11v5.5M12 7.5h.01" />
              </svg>
            </IconButton>
          </Tooltip>
        </ButtonGroup>
      </nav>

    <!-- 4. 桌面端：直接使用组件库 Drawer（非模态工作台抽屉，保留斜纹顶带、信号黄边线与旋转关闭钮） -->
    <Drawer
      v-model:open="rightDrawerOpen"
      :modal="false"
      side="right"
      size="md"
      accent
      :title="rightDrawerTitle"
      data-hud="right-flyout"
      class="hidden desktop:flex"
    >
      <p v-if="rightPanel === 'legend' || rightPanel === 'inspector'" class="mb-3 text-sm text-ink-secondary">{{ modeShortLabel }} · {{ caption }}</p>
      <MapLegend v-if="rightPanel === 'legend'" :legends="displayedLayers" />

      <InspectorPanel :version="catalog.version"
        v-else-if="rightPanel === 'inspector'"
        v-model:tab="inspectorTab"
        :candidates="candidates"
        :candidate-status="candidateStatus"
        :candidate-visible="candidateVisible"
        :period-available="periodAvailable && period === catalog.defaultPair"
        :selected="selected"
        :hovered-id="hoveredId"
        :detail="detail"
        :detail-loading="detailLoading"
        :detail-failed="detailFailed"
        :cell-coord="cellCoord"
        :cell-data="cellData"
        :cell-loading="cellLoading"
        :cell-failed="cellFailed"
        @select-candidate="selectCandidate"
        @hover-candidate="hoveredId = $event"
        @clear-candidate="clearCandidate"
        @locate-candidate="canvas?.locate($event)"
        @retry-candidates="candidateReload++"
        @retry-detail="detailAttempt++"
        @enable-candidates="ensureCandidatesEnabled"
        @retry-cell="cellAttempt++"
        @clear-cell="clearCell"
      />

      <KpiBar
        v-else-if="rightPanel === 'kpi'"
        :regions="regions"
        :region-id="regionId"
        :stats="stats"
        :loading="statsLoading"
        :failed="statsFailed"
        compact
        :period-label="periodAvailable ? caption : '当前视图无已发布差值'"
        @change-region="(id) => { const r = regions.find((x) => x.id === id); if (r) selectRegion(r) }"
      />

      <BasemapSettingsPanel
        v-else-if="rightPanel === 'settings'"
        :basemap="basemap"
        :saved-default-basemap="savedDefaultBasemap"
        :env-default-basemap="defaultBasemap"
        :graticule-visible="graticuleVisible"
        :theme="theme"
        @update:basemap="basemap = $event"
        @set-default="setDefaultBasemap"
        @reset-default="resetDefaultBasemap"
        @toggle-graticule="graticuleVisible = !graticuleVisible"
        @reset-layers="resetThematicLayers"
      />
    </Drawer>

    <!-- 4d. 桌面端地图画布最左下角：实时经纬度与缩放读数条（与比例尺共享 --hud-scale-left 与同一过渡曲线，完全同步滑动） -->
    <div
      data-hud="desktop-readout"
      class="atlas-desktop-readout hidden desktop:flex fixed bottom-8.5 z-(--z-float) items-center gap-2 border border-line bg-map-label px-2.5 py-1 font-tech text-[13px] text-ink-secondary tabular-nums shadow-xs backdrop-blur-md"
    >
      <span class="size-1.5 shrink-0 bg-signal" aria-hidden="true" />
      <span class="text-ink">{{ readout.position }}</span>
      <span aria-hidden="true">·</span>
      <span class="text-accent-ink">{{ readout.zoom }}</span>
      <span v-if="catalog.updatedAt" aria-hidden="true" class="hidden min-[80rem]:inline">·</span>
      <span v-if="catalog.updatedAt" class="hidden min-[80rem]:inline">更新 {{ catalog.updatedAt }}</span>
    </div>

    <!-- 5. 移动端与平板端 (< 1024px)：顶部极简悬浮栏 -->
    <header
      class="desktop:hidden fixed top-2.5 right-2.5 left-2.5 z-(--z-nav) grid grid-cols-1 gap-2"
      aria-label="移动端顶部工具栏"
    >
      <TopBar class="min-w-0 flex-nowrap! gap-1! border border-line-strong bg-surface! px-2! py-2! text-ink! shadow-md [&>div]:gap-1!">
        <template #brand>
          <div class="min-w-0 border-l-3 border-signal pl-2">
            <h1 class="truncate text-[clamp(14px,calc((100vw-232px)/9),18px)] font-bold leading-tight">寻找城市最后的黑夜</h1>
            <p class="mt-1 truncate font-tech text-[13px] leading-tight text-ink-secondary">{{ modeShortLabel }} · {{ caption }}</p>
          </div>
        </template>
        <template #tools>
          <IconButton
            :size="toolbarSize"
            :variant="mobileSearchOpen ? 'accent' : 'control'"

            label="搜索区县或候选区"
            :pressed="mobileSearchOpen"
            @click="mobileSearchOpen = !mobileSearchOpen"
          >
            <svg class="size-4" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
              <circle cx="9" cy="9" r="5.5" />
              <path d="m13.5 13.5 3.5 3.5" stroke-linecap="square" />
            </svg>
          </IconButton>
          <IconButton :size="toolbarSize" variant="control" :pressed="theme === 'light'"
            :label="theme === 'dark' ? '切换至白昼模式' : '切换至暗黑模式'" @click="toggleTheme">
              <svg v-if="theme === 'dark'" viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="square" aria-hidden="true">
                <circle cx="12" cy="12" r="4.5" />
                <path d="M12 2.5v2.5M12 19v2.5M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M2.5 12H5M19 12h2.5M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8" />
              </svg>
              <svg v-else viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="miter" aria-hidden="true">
                <path d="M20.5 14.5A8.5 8.5 0 1 1 9.5 3.5a7 7 0 0 0 11 11Z" />
              </svg>
          </IconButton>
          <IconButton :size="toolbarSize" variant="control" label="底图与地图设置" @click="showMobileSettings = true">
            <svg viewBox="0 0 24 24" class="size-4.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" aria-hidden="true">
              <path d="M4 7h5M13 7h7M9 4.5v5M4 12h11M19 12h1M15 9.5v5M4 17h4M12 17h8M8 14.5v5" />
            </svg>
          </IconButton>
          <IconButton :size="toolbarSize" variant="control" label="数据说明" @click="showAbout = true">
            <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
              <circle cx="12" cy="12" r="9" />
              <path d="M12 11v5.5M12 7.5h.01" />
            </svg>
          </IconButton>
        </template>
      </TopBar>

      <!-- 展开式手机搜索框 -->
      <div v-if="mobileSearchOpen" class="border border-line-strong bg-surface p-2 shadow-lg animate-menu-in">
        <SearchBox
          :candidates="candidates"
          :regions="regions"
          :candidate-visible="candidateVisible"
          @select-candidate="(c) => { mobileSearchOpen = false; selectCandidate(c, true) }"
          @select-region="(r) => { mobileSearchOpen = false; selectRegion(r) }"
          @hover-candidate="hoveredId = $event"
          @enable-candidates="ensureCandidatesEnabled"
        />
      </div>
    </header>

    <!-- 移动端左下角坐标读数（仅 peek 态显示，避开底部抽屉） -->
    <div
      v-if="sheetSnap === 'peek'"
      data-hud="mobile-readout"
      class="desktop:hidden pointer-events-none fixed bottom-24 left-2.5 z-(--z-float) border border-line bg-map-label px-2 py-1 font-tech text-[13px] text-ink tabular-nums"
    >
      {{ readout.position }} · {{ readout.zoom }}
    </div>

    <!-- 6. 移动端与平板端：三态可拖拽 Bottom Sheet 抽屉 -->
    <section
      class="atlas-mobile-sheet desktop:hidden fixed right-0 bottom-0 left-0 z-(--z-nav) flex flex-col border-t-2 border-t-signal bg-surface/98 shadow-lg backdrop-blur-xs"
      :data-dragging="sheetDragging"
      :style="sheetStyle"
      aria-label="专题地图移动操作面板"
    >
      <!-- 拖动把手与 Peek 快捷区 -->
      <div class="shrink-0 border-b border-line bg-surface-raised px-3 pt-1.5 pb-2">
        <div
          role="button"
          tabindex="0"
          aria-label="上下拖动或点击切换抽屉高度"
          class="mx-auto mb-1.5 flex h-6 w-28 cursor-ns-resize touch-none items-center justify-center"
          @pointerdown="onSheetPointerDown"
          @pointermove="onSheetPointerMove"
          @pointerup="onSheetPointerUp"
          @pointercancel="onSheetPointerUp"
          @click="cycleSheet"
          @keydown.enter.prevent="cycleSheet"
          @keydown.space.prevent="cycleSheet"
        >
          <span aria-hidden="true" class="h-1 w-10 bg-line-strong"></span>
        </div>

        <!-- Peek 状态快捷标签条（单手拇指操作区，每按钮 >= 40px 高度） -->
        <div class="grid grid-cols-4 gap-1.5">
          <Button size="md" grid-cell :variant="sheetSnap !== 'peek' && mobileTab === 'layers' ? 'action' : 'control'"
            @click="openMobileSection('layers')"
          >
            图层
          </Button>
          <Button size="md" grid-cell :variant="sheetSnap !== 'peek' && mobileTab === 'legend' ? 'action' : 'control'"
            @click="openMobileSection('legend')"
          >
            图例
          </Button>
          <Button size="md" grid-cell :variant="sheetSnap !== 'peek' && mobileTab === 'stats' ? 'action' : 'control'"
            @click="openMobileSection('stats')"
          >
            统计
          </Button>
          <Button size="md" grid-cell :aria-label="`核查，${candidates.length} 个候选区`" :variant="sheetSnap !== 'peek' && mobileTab === 'inspect' ? 'action' : 'control'"
            @click="openMobileSection('inspect')"
          >
            核查
          </Button>
        </div>
      </div>

      <!-- 展开区内容 -->
      <div v-show="sheetSnap !== 'peek'" class="atlas-scroll min-h-0 flex-1 overflow-y-auto p-3">
        <div class="mb-3 flex flex-wrap items-center justify-between gap-2 border-b border-line pb-3 text-ink-secondary">
          <h2 class="shrink-0 border-l-4 border-signal pl-2 text-[22px] leading-tight font-bold text-ink">{{ { layers: '图层设置', legend: '图例', stats: '区域统计', inspect: '空间核查' }[mobileTab] }}</h2>
          <Button size="sm" variant="light" @click="sheetSnap = 'peek'">收起</Button>
        </div>

        <LayerPanel v-model:reference-files="referenceFiles" :frame="frame" @frame="frame = $event" v-if="mobileTab === 'layers'"
          :catalog="catalog"
          :mode="mode"
          :pair="pair"
          :year="year"
          :comparison="comparison"
          :period-available="periodAvailable && period === catalog.defaultPair"
          :overlays="activeOverlays"
          :primary-visible="primaryVisible"
          :layer-order="layerOrder"
          :layer-opacities="layerOpacities"
          :candidate-count="candidates.length"
          @mode="mode = $event"
          @pair="pair = $event"
          @year="year = $event"
          @compare="setComparison"
          @toggle="toggleOverlay"
          @toggle-primary="primaryVisible = !primaryVisible"
          @reorder="layerOrder = $event"
          @layer-opacity="setLayerOpacity"
          @reset-layers="resetThematicLayers"
          @clear="overlays = []"
        />

        <MapLegend v-else-if="mobileTab === 'legend'" :legends="displayedLayers" />

        <KpiBar
          v-else-if="mobileTab === 'stats'"
          :regions="regions"
          :region-id="regionId"
          :stats="stats"
          :loading="statsLoading"
          :failed="statsFailed"
          :period-label="periodAvailable ? caption : '当前视图无已发布差值'"
          compact
          @change-region="(id) => { const r = regions.find((x) => x.id === id); if (r) selectRegion(r) }"
        />

        <InspectorPanel :version="catalog.version"
          v-else
          v-model:tab="inspectorTab"
          :candidates="candidates"
          :candidate-status="candidateStatus"
          :candidate-visible="candidateVisible"
          :period-available="periodAvailable && period === catalog.defaultPair"
          :selected="selected"
          :hovered-id="hoveredId"
          :detail="detail"
          :detail-loading="detailLoading"
          :detail-failed="detailFailed"
          :cell-coord="cellCoord"
          :cell-data="cellData"
          :cell-loading="cellLoading"
          :cell-failed="cellFailed"
          @select-candidate="selectCandidate"
          @hover-candidate="hoveredId = $event"
          @clear-candidate="clearCandidate"
          @locate-candidate="canvas?.locate($event, 260)"
          @retry-candidates="candidateReload++"
          @retry-detail="detailAttempt++"
          @enable-candidates="ensureCandidatesEnabled"
          @retry-cell="cellAttempt++"
          @clear-cell="clearCell"
        />
      </div>
    </section>

    <footer class="atlas-source-ticker hidden desktop:flex fixed inset-x-0 bottom-0 z-(--z-nav) h-7 items-center border-t border-line bg-surface font-tech text-ink-secondary">
      <Marquee :duration="48" :show-toggle="false" class="atlas-ticker-track" aria-label="当前地图数据说明">
        <span>目录版本 {{ catalog.version }} · 跨版本差值仅供探索</span>
        <span>夜光 {{ caption }} · 生态参照 {{ catalog.landCoverYear }} 年</span>
        <span v-for="[id, source] in sources" :key="id">{{ source.product }}</span>
      </Marquee>
    </footer>

    <!-- 移动端底图与地图设置弹窗 -->
    <AnimatedDialog
      v-model:open="showMobileSettings"
      class-name="atlas-source-dialog"
      title="地图与底图设置"
      description="切换天地图或区县底图，管理默认选项与辅助显示"
      width="min(26rem, 94vw)"
    >
      <div class="mb-3 grid">
        <Button size="sm" @click="sharePermalink">{{ shareCopied ? '已复制链接' : '分享当前视图' }}</Button>
      </div>
      <BasemapSettingsPanel
        :basemap="basemap"
        :saved-default-basemap="savedDefaultBasemap"
        :env-default-basemap="defaultBasemap"
        :graticule-visible="graticuleVisible"
        :theme="theme"
        @update:basemap="basemap = $event"
        @set-default="setDefaultBasemap"
        @reset-default="resetDefaultBasemap"
        @toggle-graticule="graticuleVisible = !graticuleVisible"
        @reset-layers="resetThematicLayers"
      />
    </AnimatedDialog>

    <!-- 7. 数据说明与口径透明弹窗 -->
    <AnimatedDialog
      v-model:open="showAbout"
      class-name="atlas-source-dialog"
      title="数据说明与制图口径"
      description="观测数据来源、空间基准与指标说明"
      width="min(38rem, 94vw)"
    >
      <div class="grid gap-3 text-sm leading-relaxed text-neutral-800">
        <p class="border-l-3 border-signal bg-neutral-100 p-2.5 text-xs">
          <strong>当前发布状态：</strong>
          目录版本 {{ catalog.version }} · 跨版本差值仅供探索
          <span v-if="catalog.updatedAt"> · 更新日期 {{ catalog.updatedAt }}</span>
        </p>
        <p v-if="catalog.analysis?.methodSummary" class="text-xs text-neutral-700">
          <strong>分析方法：</strong>{{ catalog.analysis.methodSummary }}
        </p>
        <ul class="grid list-disc gap-1 pl-5 text-xs text-neutral-700">
          <li>坐标系：矢量轮廓与点击位置采用 WGS84（EPSG:4326），底图与瓦片统一采用 Web Mercator（EPSG:3857）。</li>
          <li>01/02 夜光图层：全期采用同一辐亮度单位（nW·cm⁻²·sr⁻¹）与固定色标断点，保证跨年与卷帘可比性。</li>
          <li>03/04 生态参照：固定以 {{ catalog.landCoverYear }} 年 ESA WorldCover v200 为地类参照，避免跨算法年份误差分。</li>
          <li>05 重点核查候选区：筛选结果作为待核查空间线索，需结合实地踏勘与灯光管理台账综合判定。</li>
        </ul>
        <div class="border-t border-neutral-300 pt-2">
          <p class="mb-1 font-tech text-xs font-semibold text-neutral-900 uppercase">数据来源</p>
          <ul class="grid list-disc gap-1 pl-5 text-xs">
            <li v-for="[id, source] in sources" :key="id">
              <a v-if="source.url" :href="source.url" target="_blank" rel="noopener noreferrer" class="underline">{{ source.product }} · {{ source.name }}</a>
              <span v-else>{{ source.product }} · {{ source.name }}</span>
            </li>
          </ul>
        </div>
      </div>
    </AnimatedDialog>
    </main>
  </TooltipProvider>
</template>
