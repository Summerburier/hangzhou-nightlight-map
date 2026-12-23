<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import Feature from 'ol/Feature'
import OlMap from 'ol/Map'
import View from 'ol/View'
import { defaults as defaultControls, ScaleLine } from 'ol/control'
import GeoJSON from 'ol/format/GeoJSON'
import { gcj02ToWgs84 } from '../../utils/coordTransform'
import Point from 'ol/geom/Point'
import { MultiPolygon, Polygon } from 'ol/geom'
import BaseLayer from 'ol/layer/Base'
import Graticule from 'ol/layer/Graticule'
import ImageLayer from 'ol/layer/Image'
import TileLayer from 'ol/layer/Tile'
import VectorLayer from 'ol/layer/Vector'
import { fromLonLat, toLonLat, transformExtent } from 'ol/proj'
import { getRenderPixel } from 'ol/render'
import ImageStatic from 'ol/source/ImageStatic'
import VectorSource from 'ol/source/Vector'
import XYZ from 'ol/source/XYZ'
import { Circle as CircleStyle, Fill, Stroke, Style, Text } from 'ol/style'
import { appEnv, resolveAssetUrl } from '../../config/env'
import { basemaps, references } from '../../config/map'
import { createPrioritizedTileLoadFunction } from '../../utils/tileQueue'
import type { BasemapId, Candidate, LayerId, MapCatalog, MapMode, ThematicStackId } from '../../types/map'
import Button from '../ui/controls/Button.vue'
import { Plus, Minus, Crosshair } from './icons'
import ButtonGroup from '../ui/controls/ButtonGroup.vue'
import IconButton from '../ui/controls/IconButton.vue'
import Tag from '../ui/display/Tag.vue'
import Alert from '../ui/feedback/Alert.vue'

const props = defineProps<{
  referenceFiles: string[]
  catalog: MapCatalog
  basemap: BasemapId
  theme: 'dark' | 'light'
  mode: MapMode
  frame?: import('../../types/map').MonthlyFrame
  year: number
  fromYear: number
  toYear: number
  pair: string
  overlays: LayerId[]
  primaryVisible: boolean
  layerOrder: ThematicStackId[]
  layerOpacities: Record<ThematicStackId, number>
  swipe: number
  selectedId: string | null
  hoveredId: string | null
  clickedCoord: [number, number] | null
  candidateReload: number
  graticuleVisible: boolean
  initialView?: { lon: number; lat: number; zoom: number } | null
  mobileToolsOffset?: boolean
}>()

const emit = defineEmits<{
  select: [candidate: Candidate]
  hoverCandidate: [id: string | null]
  candidates: [items: Candidate[]]
  candidateStatus: [status: 'idle' | 'loading' | 'ready' | 'error']
  mapClick: [coord: [number, number]]
  viewChange: [view: { lon: number; lat: number; zoom: number }]
  readout: [info: { position: string; zoom: string }]
  toggleGraticule: []
}>()

const target = ref<HTMLElement>()
const currentPosition = ref('119.650° E · 29.880° N')
const currentZoom = ref('Z9.0')
const loadFailed = ref(false)
const mapLoading = ref(false)
const hoverTip = ref<{ x: number; y: number; name: string } | null>(null)

let map: OlMap | undefined
let resizeObserver: ResizeObserver | undefined
let graticuleLayer: Graticule | undefined
let basemapLayers: BaseLayer[] = []
let stackLayers: Partial<Record<ThematicStackId, BaseLayer[]>> = {}

const tiles = new globalThis.Map<string, XYZ>()
const basemapSources = new globalThis.Map<string, XYZ>()
const annualLayerCache = new globalThis.Map<string, BaseLayer>()
const warmAnnualKeys = new Set<string>()
let detachImageListener: (() => void) | undefined
interface CrossfadeState {
  prevLayer: BaseLayer
  nextLayer: BaseLayer
  nextKey: string
  progress: number
  rafId: number | undefined
}
let crossfade: CrossfadeState | null = null
let waitingColdNext: { prevLayer: BaseLayer; nextLayer: BaseLayer } | null = null
let nonAnnualPrimaryEntry: { key: string; layers: BaseLayer[] } | null = null
let landCoverEntry: { key: string; layer: BaseLayer } | null = null
let overlapEntry: { key: string; layer: BaseLayer } | null = null
let lastCatalogVersion = ''
let swapSeq = 0
let swapFallbackTimer: number | undefined
let loadingTimer: number | undefined
let prewarmTimer: number | undefined
let prewarmFallbackTimer: number | undefined
let prewarmCompleteListener: (() => void) | null = null
let prewarmingLayers: { key: string; layer: BaseLayer }[] = []
let activeFinalizeSwap: (() => void) | null = null
// Only the two original DataV assets use GCJ-02. Convert before OL projects the view.
function datavSource(file: string) {
  const source = new VectorSource({
    loader: async (_extent, _resolution, projection) => {
      const response = await fetch(resolveAssetUrl(`/data/${props.catalog.version}/${file}.geojson`))
      if (!response.ok) throw new Error(`DataV: ${response.status}`)
      const features = new GeoJSON().readFeatures(await response.json())
      for (const feature of features) {
        const geometry = feature.getGeometry()
        geometry?.applyTransform((input, output = input, dimension = 2, stride = dimension) => {
          for (let i = 0; i < input.length; i += stride) {
            const [lon, lat] = gcj02ToWgs84(input[i]!, input[i + 1]!)
            output[i] = lon
            output[i + 1] = lat
          }
          return output
        })
        geometry?.transform('EPSG:4326', projection)
        for (const key of ['center', 'centroid']) {
          const point = feature.get(key)
          if (Array.isArray(point) && point.length >= 2) feature.set(key, gcj02ToWgs84(point[0], point[1]))
        }
      }
      return features
    },
  })
  source.on('featuresloaderror', () => { loadFailed.value = true })
  return source
}

const districtFile = 'hangzhou_datav_districts_reference'
const districts = datavSource(districtFile)
const candidateSource = new VectorSource()
const clickPinSource = new VectorSource()

const candidatesLayer = new VectorLayer({
  source: candidateSource,
  style: (feature) => {
    const id = feature.get('id')
    const isSelected = id === props.selectedId
    const isHovered = id === props.hoveredId
    return new Style({
      stroke: new Stroke({
        color: isSelected ? '#FFFA00' : isHovered ? '#FFFFFF' : '#4FE0C1',
        width: isSelected ? 3.2 : isHovered ? 2.6 : 1.9,
        lineDash: isSelected || isHovered ? undefined : [6, 3],
      }),
      fill: new Fill({
        color: isSelected
          ? 'rgba(255, 250, 0, 0.22)'
          : isHovered
            ? 'rgba(79, 224, 193, 0.28)'
            : 'rgba(79, 224, 193, 0.12)',
      }),
    })
  },
})

const clickPinLayer = new VectorLayer({
  zIndex: 90,
  source: clickPinSource,
  style: new Style({
    image: new CircleStyle({
      radius: 6,
      fill: new Fill({ color: 'rgba(255, 250, 0, 0.28)' }),
      stroke: new Stroke({ color: '#FFFA00', width: 2 }),
    }),
  }),
})

const citySource = datavSource('boundary')
let cityPath: Path2D | undefined
citySource.on('featuresloadend', () => {
  const path = new Path2D()
  for (const feature of citySource.getFeatures()) {
    const geometry = feature.getGeometry()
    const polygons = geometry instanceof MultiPolygon ? geometry.getPolygons()
      : geometry instanceof Polygon ? [geometry] : []
    for (const polygon of polygons) {
      for (const ring of polygon.getCoordinates()) {
        ring.forEach(([x, y], i) => i ? path.lineTo(x!, y!) : path.moveTo(x!, y!))
        path.closePath()
      }
    }
  }
  cityPath = path
  map?.render()
})

function clipToCity(layer: ImageLayer<ImageStatic>) {
  layer.on('prerender', ({ context, frameState, inversePixelTransform }) => {
    if (!(context instanceof CanvasRenderingContext2D)) return
    context.save()
    if (!cityPath || !frameState || !inversePixelTransform) return
    // Project the cached outline into this canvas, including rotation and device scale.
    const matrix = new DOMMatrix(inversePixelTransform)
      .multiply(new DOMMatrix(frameState.coordinateToPixelTransform))
    const mask = new Path2D()
    mask.addPath(cityPath, matrix)
    context.clip(mask, 'evenodd')
  })
  layer.on('postrender', ({ context }) => {
    if (context instanceof CanvasRenderingContext2D) context.restore()
  })
  return layer
}

const studyBoundaryLayer = new VectorLayer({
  zIndex: 55,
  source: citySource,
  style: new Style({
    stroke: new Stroke({ color: 'rgba(196, 210, 220, 0.42)', width: 1.2, lineDash: [8, 6] }),
  }),
})

const geographyLabels = new VectorLayer({
  zIndex: 60,
  declutter: true,
  source: districts,
  style: (feature) =>
    new Style({
      geometry: new Point(fromLonLat(feature.get('centroid') ?? feature.get('center'))),
      text: new Text({
        text: feature.get('name'),
        font: '500 14px "MiSans", "LXGW Neo XiHei", sans-serif',
        fill: new Fill({color:props.theme === 'light' ? '#233643' : '#f5f7f2'}),
        stroke: new Stroke({ color: props.theme === 'light' ? '#ffffff' : '#10161b', width: 3.5 }),
      }),
    }),
})

function isLightVectorBasemap(): boolean {
  return props.theme === 'light' && props.basemap === 'tianditu' && appEnv.hasTiandituToken
}

function buildGraticuleLayer(lightVectorMode: boolean): Graticule {
  return new Graticule({
    zIndex: 70,
    className: 'ol-layer atlas-graticule',
    visible: props.graticuleVisible,
    strokeStyle: new Stroke({
      color: lightVectorMode ? 'rgba(20, 48, 82, 0.42)' : 'rgba(130, 214, 238, 0.42)',
      width: 1.2,
      lineDash: [4, 4],
    }),
    showLabels: true,
    lonLabelStyle: new Text({
      font: '500 12px "Space Grotesk Variable", "Space Grotesk", "MiSans", "LXGW Neo XiHei", sans-serif',
      fill: new Fill({ color: lightVectorMode ? '#142840' : '#d8eef8' }),
      stroke: new Stroke({ color: lightVectorMode ? '#ffffff' : '#0b1218', width: 3 }),
    }),
    latLabelStyle: new Text({
      font: '500 12px "Space Grotesk Variable", "Space Grotesk", "MiSans", "LXGW Neo XiHei", sans-serif',
      fill: new Fill({ color: lightVectorMode ? '#142840' : '#d8eef8' }),
      stroke: new Stroke({ color: lightVectorMode ? '#ffffff' : '#0b1218', width: 3 }),
    }),
  })
}

function projectedExtent() {
  return transformExtent(props.catalog.extent, 'EPSG:4326', 'EPSG:3857')
}

function thematicLayer(id: LayerId, value = '', opacity = 1, disableTransition = false) {
  const layer = props.catalog.layers.find((entry) => entry.id === id)
  if (!layer || layer.kind === 'geojson') return
  const frame = (id === 'night-lights' || id === 'night-light-change') ? props.frame : undefined
  const url = frame ? resolveAssetUrl(`/data/${props.catalog.version}/${frame.filename}`) : resolveAssetUrl(layer.assetKey ? layer.url.replace(`{${layer.assetKey}}`, value) : layer.url)
  if (layer.kind === 'image') {
    if (id === 'light-ecology-overlap' && value !== props.catalog.defaultPair) return
    // cover.png is downsampled from the full WorldCover TIFF, not the VIIRS grid.
    const extent = id === 'land-cover' && props.catalog.version === 'hz-20261211'
      ? [118.345, 29.188833333333335, 120.72191666666666, 30.5665]
      : frame?.extent ?? props.catalog.extent
    const image = new ImageStatic({ projection: 'EPSG:4326', imageExtent: extent, url, interpolate: false })
    image.on('imageloaderror', () => { loadFailed.value = true })
    return clipToCity(new ImageLayer({ opacity, source: image }))
  }
  let source = tiles.get(url)
  if (!source) {
    const priority = id === 'night-lights' || id === 'night-light-change' ? 0 : 1
    source = new XYZ({
      url,
      minZoom: layer.minZoom,
      maxZoom: layer.maxZoom,
      cacheSize: 512,
      transition: disableTransition ? 0 : 120,
      tileLoadFunction: createPrioritizedTileLoadFunction(priority),
      wrapX: false,
    })
    source.on('tileloaderror', () => {
      if (
        map
          ?.getLayers()
          .getArray()
          .some((item) => item instanceof TileLayer && item.getVisible() && item.getSource() === source)
      ) {
        loadFailed.value = true
      }
    })
    tiles.set(url, source)
  }
  return new TileLayer({ source, opacity, preload: 0, extent: projectedExtent() })
}

function clipComparison(layer: TileLayer<XYZ> | ImageLayer<ImageStatic>, side: 'left' | 'right') {
  layer.on('prerender', (event) => {
    const context = event.context
    const size = map?.getSize()
    if (!(context instanceof CanvasRenderingContext2D) || !size) return
    const [width, height] = size
    const x = (width! * props.swipe) / 100
    const left = side === 'left' ? 0 : x
    const right = side === 'left' ? x : width!
    const corners = [[left, 0], [right, 0], [right, height!], [left, height!]]
    context.save()
    context.beginPath()
    for (const [index, corner] of corners.entries()) {
      const pixel = getRenderPixel(event, corner)
      if (index === 0) context.moveTo(pixel[0]!, pixel[1]!)
      else context.lineTo(pixel[0]!, pixel[1]!)
    }
    context.closePath()
    context.clip()
  })
  layer.on('postrender', ({ context }) => {
    if (context instanceof CanvasRenderingContext2D) context.restore()
  })
}

function getBasemapSource(key: string, url: string, projection = 'EPSG:3857', maxZoom = 18) {
  let source = basemapSources.get(key)
  if (!source) {
    source = new XYZ({
      url,
      projection,
      maxZoom,
      cacheSize: 512,
      transition: 150,
      wrapX: false,
    })
    basemapSources.set(key, source)
  }
  return source
}

function isUsingOfflineFallback(basemapId: BasemapId): boolean {
  return basemapId === 'offline' || !appEnv.hasTiandituToken
}

function createBasemapLayers(): BaseLayer[] {
  const id = basemaps.some((entry) => entry.id === props.basemap) ? props.basemap : appEnv.defaultBasemap
  if (id === 'tianditu' && appEnv.hasTiandituToken) {
    return [
      new TileLayer({
        zIndex: 0,
        preload: 0,
        className: 'ol-layer atlas-basemap-vector',
        source: getBasemapSource('tdt-vec', appEnv.tianditu.vecUrl),
      }),
      new TileLayer({
        zIndex: 1,
        preload: 0,
        className: 'ol-layer atlas-basemap-vector',
        source: getBasemapSource('tdt-cva', appEnv.tianditu.cvaUrl),
      }),
    ]
  }
  if (id === 'tianditu-img' && appEnv.hasTiandituToken) {
    return [
      new TileLayer({
        zIndex: 0,
        preload: 0,
        className: 'ol-layer atlas-basemap-satellite',
        source: getBasemapSource('tdt-img', appEnv.tianditu.imgUrl),
      }),
      new TileLayer({
        zIndex: 1,
        preload: 0,
        className: 'ol-layer atlas-basemap-labels',
        source: getBasemapSource('tdt-cia', appEnv.tianditu.ciaUrl),
      }),
    ]
  }

  return [
    new VectorLayer({
      zIndex: 0,
      source: districts,
      style: new Style({ fill: new Fill({color:props.theme === 'light' ? '#d9e1de' : '#192c38'}), stroke: new Stroke({color:'#587084',width:1}) }),
    }),
  ]
}

function easeInOutCubic(t: number): number {
  return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2
}

/** 恒定亮度合成透明曲线：使 alphaTop + alphaBot * (1 - alphaTop) 严格等于 targetOpacity，彻底消除叠闪 */
function applyCrossfadeAlphas(state: CrossfadeState, targetOpacity: number) {
  const alphaTop = targetOpacity * state.progress
  const alphaBot = alphaTop >= 0.999 ? 0 : Math.max(0, (targetOpacity - alphaTop) / (1 - alphaTop))
  state.prevLayer.setOpacity(alphaBot)
  state.nextLayer.setOpacity(alphaTop)
}

function applyStackOrderAndOpacity() {
  const total = props.layerOrder.length
  props.layerOrder.forEach((id, index) => {
    const baseZ = 20 + (total - 1 - index) * 2
    const opacity = (props.layerOpacities[id] ?? 100) / 100
    if (id === 'primary-light' && crossfade) {
      crossfade.prevLayer.setZIndex(baseZ)
      crossfade.nextLayer.setZIndex(baseZ + 1)
      applyCrossfadeAlphas(crossfade, opacity)
      return
    }
    if (id === 'primary-light' && waitingColdNext) {
      waitingColdNext.nextLayer.setZIndex(baseZ)
      waitingColdNext.nextLayer.setOpacity(0.001)
      waitingColdNext.prevLayer.setZIndex(baseZ + 1)
      waitingColdNext.prevLayer.setOpacity(opacity)
      return
    }
    const entries = stackLayers[id]
    if (!entries) return
    entries.forEach((layer, subIndex) => {
      layer.setZIndex(baseZ + subIndex)
      layer.setOpacity(opacity)
    })
  })
}

function refreshGraticuleLayer() {
  if (!map) return
  if (graticuleLayer) map.removeLayer(graticuleLayer)
  graticuleLayer = buildGraticuleLayer(isLightVectorBasemap())
  map.addLayer(graticuleLayer)
}

function syncBasemapLayers() {
  if (!map) return
  for (const old of basemapLayers) {
    map.removeLayer(old)
  }
  basemapLayers = createBasemapLayers()
  for (const layer of basemapLayers) {
    map.addLayer(layer)
  }
  const offlineMode = isUsingOfflineFallback(props.basemap)
  geographyLabels.setVisible(offlineMode)
  refreshGraticuleLayer()
}

function syncCandidatesVisibility() {
  const visible = props.overlays.includes('candidate-zones')
  candidatesLayer.setVisible(visible)
  stackLayers['candidate-zones'] = visible ? [candidatesLayer] : []
}

function syncSingleOverlay(
  id: 'land-cover' | 'light-ecology-overlap',
  current: { key: string; layer: BaseLayer } | null,
): { key: string; layer: BaseLayer } | null {
  if (!map) return current
  const enabled = props.overlays.includes(id)
  const desiredKey = enabled ? `${props.catalog.version}|${id === 'land-cover' ? props.catalog.landCoverYear : props.pair}` : null

  if (!desiredKey) {
    if (current) map.removeLayer(current.layer)
    stackLayers[id] = []
    return null
  }
  if (current && current.key === desiredKey) {
    stackLayers[id] = [current.layer]
    return current
  }
  if (current) map.removeLayer(current.layer)
  const opacity = (props.layerOpacities[id] ?? (id === 'land-cover' ? 55 : 75)) / 100
  const layer = thematicLayer(id, props.pair, opacity)
  if (!layer) {
    stackLayers[id] = []
    return null
  }
  map.addLayer(layer)
  stackLayers[id] = [layer]
  return { key: desiredKey, layer }
}

const referenceLayers = new globalThis.Map<string, BaseLayer>()
function syncReferences() {
  if (!map) return
  for (const {file, color} of references) {
    const rank = props.referenceFiles.indexOf(file)
    const visible = rank >= 0
    // 专题图层使用 20–27，参考图层始终位于其上、标注之下。
    const zIndex = 54 - rank
    const existing = referenceLayers.get(file)
    if (existing) {
      if (visible) existing.setZIndex(zIndex)
      existing.setVisible(visible)
      continue
    }
    if (!visible) continue
    const layer = new VectorLayer({
      zIndex,
      source: file === districtFile ? districts : new VectorSource({
        format: new GeoJSON(),
        url: resolveAssetUrl(`/data/${props.catalog.version}/${file}.geojson`),
      }),
      style: new Style({
        image: new CircleStyle({radius: 5, fill:new Fill({color}), stroke:new Stroke({color:'#141a20',width:1.5})}),
        fill: new Fill({color:color+'22'}),
        stroke: new Stroke({color,width:1.4}),
      }),
    })
    referenceLayers.set(file,layer)
    map.addLayer(layer)
  }
}
watch(() => props.referenceFiles, syncReferences)

function syncOverlayLayers() {
  landCoverEntry = syncSingleOverlay('land-cover', landCoverEntry)
  overlapEntry = syncSingleOverlay('light-ecology-overlap', overlapEntry)
}

function primaryKey() {
  const key = props.frame?.filename ?? (props.mode === 'change' ? 'change:' + props.pair : props.year)
  return `${props.catalog.version}:${key}`
}

function cancelPrewarm() {
  if (prewarmTimer !== undefined) {
    window.clearTimeout(prewarmTimer)
    prewarmTimer = undefined
  }
  if (prewarmFallbackTimer !== undefined) {
    window.clearTimeout(prewarmFallbackTimer)
    prewarmFallbackTimer = undefined
  }
  if (prewarmCompleteListener && map) {
    map.un('rendercomplete', prewarmCompleteListener)
    prewarmCompleteListener = null
  }
  const activeKey = primaryKey()
  for (const { key, layer } of prewarmingLayers) {
    if (key !== activeKey && layer !== crossfade?.prevLayer && layer !== crossfade?.nextLayer) {
      layer.setVisible(false)
    }
  }
  prewarmingLayers = []
}

function prewarmAnnualYears(activeKey: string) {
  cancelPrewarm()
  if (props.frame || !map || props.mode === 'compare' || !props.primaryVisible) return
  prewarmTimer = window.setTimeout(() => {
    prewarmTimer = undefined
    if (props.frame || !map || props.mode === 'compare' || !props.primaryVisible) return

    const spawned: { key: string; layer: BaseLayer }[] = []
    const change = props.mode === 'change'
    const values = change ? props.catalog.pairs.map(pair => pair.id) : props.catalog.years.map(String)
    for (const value of values) {
      const key = `${props.catalog.version}:${change ? 'change:' : ''}${value}`
      if (key === activeKey || warmAnnualKeys.has(key)) continue
      let layer = annualLayerCache.get(key)
      if (!layer) {
        layer = thematicLayer(change ? 'night-light-change' : 'night-lights', value, 0.001, true)
        if (!layer) continue
        annualLayerCache.set(key, layer)
        map.addLayer(layer)
      }
      layer.setZIndex(18)
      layer.setOpacity(0.001)
      layer.setVisible(true)
      spawned.push({ key, layer })
    }
    if (!spawned.length) return
    prewarmingLayers = spawned

    const finishPrewarm = () => {
      if (prewarmFallbackTimer !== undefined) {
        window.clearTimeout(prewarmFallbackTimer)
        prewarmFallbackTimer = undefined
      }
      if (prewarmCompleteListener && map) {
        map.un('rendercomplete', prewarmCompleteListener)
        prewarmCompleteListener = null
      }
      const currentKey = primaryKey()
      for (const { key, layer } of spawned) {
        warmAnnualKeys.add(key)
        if (key !== currentKey && layer !== crossfade?.prevLayer && layer !== crossfade?.nextLayer) {
          layer.setVisible(false)
        }
      }
      prewarmingLayers = []
    }

    prewarmCompleteListener = finishPrewarm
    map.once('rendercomplete', finishPrewarm)
    prewarmFallbackTimer = window.setTimeout(finishPrewarm, 1200)
  }, 350)
}

function cancelPendingAnnualSwap() {
  ++swapSeq
  detachImageListener?.()
  detachImageListener = undefined
  if (swapFallbackTimer !== undefined) {
    window.clearTimeout(swapFallbackTimer)
    swapFallbackTimer = undefined
  }
  if (activeFinalizeSwap && map) {
    map.un('rendercomplete', activeFinalizeSwap)
    activeFinalizeSwap = null
  }
  if (crossfade?.rafId !== undefined) {
    window.cancelAnimationFrame(crossfade.rafId)
  }
  crossfade = null
  waitingColdNext = null
}

function clearNonAnnualPrimary() {
  if (!map || !nonAnnualPrimaryEntry) return
  for (const layer of nonAnnualPrimaryEntry.layers) {
    map.removeLayer(layer)
  }
  nonAnnualPrimaryEntry = null
}

function hideAnnualLayers(exceptKey?: string) {
  for (const [key, layer] of annualLayerCache) {
    if (key !== exceptKey) layer.setVisible(false)
  }
}

function syncPrimaryLayers() {
  if (!map) return
  loadFailed.value = false

  if (!props.primaryVisible) {
    cancelPrewarm()
    cancelPendingAnnualSwap()
    hideAnnualLayers()
    clearNonAnnualPrimary()
    stackLayers['primary-light'] = []
    applyStackOrderAndOpacity()
    return
  }

  const primaryOpacity = (props.layerOpacities['primary-light'] ?? 72) / 100

  if (props.mode !== 'compare') {
    clearNonAnnualPrimary()
    const nextKey = primaryKey()
    if (crossfade?.nextKey === nextKey) return
    cancelPrewarm()
    if (waitingColdNext) waitingColdNext.nextLayer.setVisible(false)

    // 若上一段淡入淡出尚未结束，保留其目标层作为本轮的稳态底帧并停止动画
    let prevLayer: BaseLayer | undefined
    if (crossfade) {
      if (crossfade.rafId !== undefined) window.cancelAnimationFrame(crossfade.rafId)
      if (crossfade.prevLayer !== annualLayerCache.get(nextKey)) {
        crossfade.prevLayer.setVisible(false)
      }
      prevLayer = crossfade.nextLayer
      crossfade = null
    } else {
      let prevZ = -Infinity
      for (const [key, layer] of annualLayerCache) {
        if (key !== nextKey && layer.getVisible() && (layer.getZIndex() ?? 0) >= 20) {
          const z = layer.getZIndex() ?? 0
          if (z >= prevZ) {
            prevLayer?.setVisible(false)
            prevLayer = layer
            prevZ = z
          } else {
            layer.setVisible(false)
          }
        }
      }
    }

    cancelPendingAnnualSwap()
    const seq = swapSeq

    let nextLayer = annualLayerCache.get(nextKey)
    if (!nextLayer) {
      nextLayer = props.mode === 'change'
        ? thematicLayer('night-light-change', props.pair, primaryOpacity, true)
        : thematicLayer('night-lights', String(props.year), primaryOpacity, true)
      if (nextLayer) {
        const cacheLimit = props.catalog.years.length + props.catalog.pairs.length + 4
        if (annualLayerCache.size >= cacheLimit) {
          for (const [key, cached] of annualLayerCache) {
            if (!cached.getVisible() && key.endsWith('.png')) {
              map.removeLayer(cached)
              annualLayerCache.delete(key)
              warmAnnualKeys.delete(key)
              break
            }
          }
        }
        annualLayerCache.set(nextKey, nextLayer)
        map.addLayer(nextLayer)
      }
    }

    if (!nextLayer) {
      hideAnnualLayers()
      stackLayers['primary-light'] = []
      applyStackOrderAndOpacity()
      return
    }

    if (prevLayer && prevLayer !== nextLayer) {
      const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
      const beginCrossfade = () => {
        if (seq !== swapSeq || !map) return
        if (swapFallbackTimer !== undefined) {
          window.clearTimeout(swapFallbackTimer)
          swapFallbackTimer = undefined
        }
        if (activeFinalizeSwap) {
          map.un('rendercomplete', activeFinalizeSwap)
          activeFinalizeSwap = null
        }
        waitingColdNext = null
        warmAnnualKeys.add(nextKey)
        if (reducedMotion) {
          hideAnnualLayers(nextKey)
          nextLayer!.setVisible(true)
          stackLayers['primary-light'] = [nextLayer!]
          applyStackOrderAndOpacity()
          return
        }

        const state: CrossfadeState = {
          prevLayer: prevLayer!,
          nextLayer: nextLayer!,
          nextKey,
          progress: 0,
          rafId: undefined,
        }
        crossfade = state
        prevLayer!.setVisible(true)
        nextLayer!.setVisible(true)
        stackLayers['primary-light'] = [prevLayer!, nextLayer!]
        applyStackOrderAndOpacity()

        const durationMs = 380
        const startTs = performance.now()
        const step = (now: number) => {
          if (seq !== swapSeq || crossfade !== state) return
          const raw = Math.max(0, Math.min(1, (now - startTs) / durationMs))
          state.progress = easeInOutCubic(raw)
          const targetAlpha = (props.layerOpacities['primary-light'] ?? 72) / 100
          applyCrossfadeAlphas(state, targetAlpha)
          map?.render()

          if (raw < 1) {
            state.rafId = window.requestAnimationFrame(step)
            return
          }
          crossfade = null
          hideAnnualLayers(nextKey)
          nextLayer!.setOpacity(targetAlpha)
          stackLayers['primary-light'] = [nextLayer!]
          applyStackOrderAndOpacity()
          prewarmAnnualYears(nextKey)
        }
        state.rafId = window.requestAnimationFrame(step)
      }

      const imageLayer = nextLayer instanceof ImageLayer ? nextLayer : undefined
      if (!imageLayer && warmAnnualKeys.has(nextKey)) {
        beginCrossfade()
      } else {
        // 冷瓦片首次加载：旧年份保持满目标透明置顶，新年份低位静默拉取并就绪后立即平滑融合
        waitingColdNext = { prevLayer, nextLayer }
        prevLayer.setVisible(true)
        nextLayer.setOpacity(0.001)
        nextLayer.setVisible(true)
        stackLayers['primary-light'] = [nextLayer, prevLayer]
        applyStackOrderAndOpacity()

        if (imageLayer) {
          // PNG decoding finishes before reprojection. Wait until OL has drawn this view.
          const ready = () => {
            if (seq === swapSeq) window.requestAnimationFrame(beginCrossfade)
          }
          imageLayer.once('postrender', ready)
          detachImageListener = () => imageLayer.un('postrender', ready)
        } else {
          activeFinalizeSwap = beginCrossfade
          map.once('rendercomplete', beginCrossfade)
          swapFallbackTimer = window.setTimeout(beginCrossfade, 420)
        }
      }
      return
    }

    // 首次进入年度视图：点亮当前年份并预热同序列其余年份
    hideAnnualLayers(nextKey)
    nextLayer.setOpacity(primaryOpacity)
    nextLayer.setVisible(true)
    stackLayers['primary-light'] = [nextLayer]
    applyStackOrderAndOpacity()
    const markWarm = () => {
      if (seq !== swapSeq || primaryKey() !== nextKey) return
      warmAnnualKeys.add(nextKey)
      prewarmAnnualYears(nextKey)
    }
    if (warmAnnualKeys.has(nextKey)) {
      prewarmAnnualYears(nextKey)
    } else {
      map.once('rendercomplete', markWarm)
    }
    return
  }

  // 双期对比独立管理两侧图层。
  cancelPrewarm()
  cancelPendingAnnualSwap()
  hideAnnualLayers()
  const desiredKey = `compare:${props.catalog.version}:${props.fromYear}:${props.toYear}`

  if (!nonAnnualPrimaryEntry || nonAnnualPrimaryEntry.key !== desiredKey) {
    clearNonAnnualPrimary()
    const created: BaseLayer[] = []
    const mainLayer = thematicLayer('night-lights', String(props.fromYear), primaryOpacity)
    if (mainLayer) {
      if (props.mode === 'compare') clipComparison(mainLayer, 'left')
      created.push(mainLayer)
      map.addLayer(mainLayer)
    }
    if (props.mode === 'compare') {
      const rightLayer = thematicLayer('night-lights', String(props.toYear), primaryOpacity)
      if (rightLayer) {
        clipComparison(rightLayer, 'right')
        created.push(rightLayer)
        map.addLayer(rightLayer)
      }
    }
    nonAnnualPrimaryEntry = { key: desiredKey, layers: created }
  }

  stackLayers['primary-light'] = nonAnnualPrimaryEntry.layers
  applyStackOrderAndOpacity()
}

function resetThematicCaches() {
  cancelPrewarm()
  cancelPendingAnnualSwap()
  warmAnnualKeys.clear()
  if (map) {
    for (const layer of annualLayerCache.values()) map.removeLayer(layer)
  }
  annualLayerCache.clear()
  clearNonAnnualPrimary()
  if (map && landCoverEntry) map.removeLayer(landCoverEntry.layer)
  landCoverEntry = null
  if (map && overlapEntry) map.removeLayer(overlapEntry.layer)
  overlapEntry = null
}

function reloadThematicLayers() {
  tiles.clear()
  resetThematicCaches()
  loadFailed.value = false
  syncOverlayLayers()
  syncCandidatesVisibility()
  syncPrimaryLayers()
}

function initPersistentLayers() {
  if (!map) return
  lastCatalogVersion = props.catalog.version
  syncReferences()
  map.addLayer(studyBoundaryLayer)
  map.addLayer(geographyLabels)
  map.addLayer(candidatesLayer)
  map.addLayer(clickPinLayer)

  syncBasemapLayers()
  syncOverlayLayers()
  syncCandidatesVisibility()
  syncPrimaryLayers()
}

watch(
  () => [props.catalog, props.pair, props.overlays.includes('candidate-zones'), props.candidateReload] as const,
  async ([catalog, pair, visible], _previous, onCleanup) => {
    candidateSource.clear()
    emit('candidates', [])
    emit('candidateStatus', visible ? 'loading' : 'idle')
    if (!visible) return
    const url = catalog.layers.find((layer) => layer.id === 'candidate-zones')?.url
    if (!url) {
      emit('candidateStatus', 'error')
      return
    }
    const controller = new AbortController()
    onCleanup(() => controller.abort())
    try {
      const response = await fetch(resolveAssetUrl(url), { signal: controller.signal })
      if (!response.ok) throw new Error('GeoJSON request failed')
      const features = new GeoJSON().readFeatures(await response.json(), { featureProjection: 'EPSG:3857' })
      if (!controller.signal.aborted) {
        candidateSource.addFeatures(features.filter((feature) => feature.get('pair') === pair))
        publishCandidates()
      }
    } catch {
      if (!controller.signal.aborted) emit('candidateStatus', 'error')
    }
  },
  { immediate: true },
)

function publishCandidates() {
  const candidates = candidateSource.getFeatures().flatMap((feature) => {
    const { id, name, pair, regionId, regionName, summary } = feature.getProperties()
    return typeof id === 'string' && typeof name === 'string' && typeof pair === 'string'
      ? [{ id, name, pair, regionId, regionName, summary }]
      : []
  })
  emit('candidates', candidates.sort((a, b) => a.name.localeCompare(b.name, 'zh-CN')))
  emit('candidateStatus', 'ready')
}

function getSafePadding(extraBottom = 0): [number, number, number, number] {
  const isDesktop = window.matchMedia('(min-width: 64rem)').matches
  if (isDesktop) {
    const dockEl = document.querySelector('[aria-label="主控工作台"]')
    const dockOpen = document.querySelector('.atlas-workbench')?.getAttribute('data-dock-open') === 'true'
    const dockRight = dockEl && dockOpen ? dockEl.getBoundingClientRect().right : 56
    const rightFlyout = document.querySelector('[data-hud="right-flyout"][data-open]')?.getBoundingClientRect()
    return [84, rightFlyout ? window.innerWidth - rightFlyout.left + 68 : 84, 84, dockRight + 20]
  }
  return [76, 36, Math.max(96, extraBottom + 24), 36]
}

function locate(id: string, extraBottom = 0) {
  const geometry = candidateSource.getFeatures().find((feature) => feature.get('id') === id)?.getGeometry()
  if (!geometry || !map) return
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  map.getView().fit(geometry.getExtent(), {
    padding: getSafePadding(extraBottom),
    maxZoom: 12.5,
    duration: reducedMotion ? 0 : 280,
  })
}

function focusRegion(center: [number, number], zoomLevel: number) {
  const view = map?.getView()
  if (!view) return
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  view.animate({
    center: fromLonLat(center),
    zoom: zoomLevel,
    duration: reducedMotion ? 0 : 280,
  })
}

function reset() {
  const size = map?.getSize()
  if (!size?.[0] || !size[1]) return
  const view = map?.getView()
  if (!view) return
  view.fit(projectedExtent(), { size, padding: getSafePadding(0), nearest: false })

}

function zoom(amount: number) {
  const view = map?.getView()
  if (!view) return
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  view.animate({ zoom: (view.getZoom() ?? 9) + amount, duration: reducedMotion ? 0 : 180 })
}

onMounted(() => {
  const startCenter = props.initialView
    ? fromLonLat([props.initialView.lon, props.initialView.lat])
    : fromLonLat([119.65, 29.88])
  const startZoom = props.initialView?.zoom ?? 9

  map = new OlMap({
    target: target.value,
    controls: defaultControls({ zoom: false, rotate: false }).extend([new ScaleLine({ units: 'metric' })]),
    view: new View({
      center: startCenter,
      zoom: startZoom,
      minZoom: 3.5,
      maxZoom: 18,
      enableRotation: false,
      extent: transformExtent([72.0, 16.0, 136.5, 55.0], 'EPSG:4326', 'EPSG:3857'),
    }),
  })

  map.on('loadstart', () => {
    if (loadingTimer === undefined && prewarmingLayers.length === 0) {
      loadingTimer = window.setTimeout(() => {
        if (prewarmingLayers.length === 0) mapLoading.value = true
        loadingTimer = undefined
      }, 220)
    }
  })
  map.on('loadend', () => {
    if (loadingTimer !== undefined) {
      window.clearTimeout(loadingTimer)
      loadingTimer = undefined
    }
    mapLoading.value = false
  })
  initPersistentLayers()

  if (!props.initialView) {
    window.requestAnimationFrame(() => reset())
  }

  resizeObserver = new ResizeObserver(() => {
    map?.updateSize()
  })
  if (target.value) resizeObserver.observe(target.value)

  map.on('moveend', () => {
    const view = map?.getView()
    const c = view?.getCenter()
    const z = view?.getZoom()
    if (!c || z === undefined) return
    const [lon, lat] = toLonLat(c)
    currentPosition.value = `${lon!.toFixed(3)}° E · ${lat!.toFixed(3)}° N`
    currentZoom.value = `Z${z.toFixed(1)}`
    emit('readout', { position: currentPosition.value, zoom: currentZoom.value })
    emit('viewChange', { lon: Number(lon!.toFixed(4)), lat: Number(lat!.toFixed(4)), zoom: Number(z.toFixed(2)) })
  })

  map.on('pointermove', (event) => {
    const [lon, lat] = toLonLat(event.coordinate)
    currentPosition.value = `${lon!.toFixed(3)}° E · ${lat!.toFixed(3)}° N`
    emit('readout', { position: currentPosition.value, zoom: currentZoom.value })
    if (event.dragging) {
      hoverTip.value = null
      return
    }
    const hit = map?.forEachFeatureAtPixel(
      event.pixel,
      (feature) => feature,
      { layerFilter: (layer) => layer === candidatesLayer, hitTolerance: 6 },
    )
    if (target.value) target.value.style.cursor = hit ? 'pointer' : ''
    if (hit) {
      const id = hit.get('id')
      const name = hit.get('name')
      if (typeof id === 'string') emit('hoverCandidate', id)
      if (typeof name === 'string') {
        hoverTip.value = { x: event.pixel[0]!, y: event.pixel[1]!, name }
      }
    } else {
      emit('hoverCandidate', null)
      hoverTip.value = null
    }
  })

  map.on('singleclick', ({ pixel, coordinate }) => {
    let hitCandidate = false
    map?.forEachFeatureAtPixel(
      pixel,
      (feature) => {
        hitCandidate = true
        emit('select', {
          id: feature.get('id'),
          name: feature.get('name'),
          pair: feature.get('pair'),
          regionId: feature.get('regionId'),
          regionName: feature.get('regionName'),
          summary: feature.get('summary'),
        })
        return true
      },
      { layerFilter: (layer) => layer === candidatesLayer, hitTolerance: 6 },
    )
    if (!hitCandidate) {
      const [lon, lat] = toLonLat(coordinate)
      if (lon !== undefined && lat !== undefined) emit('mapClick', [lon, lat])
    }
  })
})

watch(() => props.basemap, syncBasemapLayers)
watch(
  () => props.catalog.version,
  (nextVersion) => {
    if (nextVersion === lastCatalogVersion) return
    lastCatalogVersion = nextVersion
    resetThematicCaches()
    syncOverlayLayers()
    syncPrimaryLayers()
  },
)
watch(
  () => [props.catalog, props.pair, props.overlays],
  () => {
    syncOverlayLayers()
    syncCandidatesVisibility()
    applyStackOrderAndOpacity()
  },
  { deep: true },
)
watch(
  () => [props.catalog, props.mode, props.frame, props.year, props.fromYear, props.toYear, props.pair, props.primaryVisible],
  syncPrimaryLayers,
)
watch(
  [() => props.layerOrder, () => props.layerOpacities],
  applyStackOrderAndOpacity,
  { deep: true },
)
watch(
  () => props.graticuleVisible,
  (visible) => {
    graticuleLayer?.setVisible(visible)
  },
)
watch(() => props.theme, () => {
  if (isUsingOfflineFallback(props.basemap)) {
    geographyLabels.changed()
    syncBasemapLayers()
  } else refreshGraticuleLayer()
})
watch(() => props.swipe, () => map?.render())
watch(() => [props.selectedId, props.hoveredId], () => candidatesLayer.changed())
watch(
  () => props.clickedCoord,
  (coord) => {
    clickPinSource.clear()
    if (coord) clickPinSource.addFeature(new Feature({ geometry: new Point(fromLonLat(coord)) }))
  },
  { immediate: true },
)

function onMapPointerEnter() {
  const active = document.activeElement
  if (
    active instanceof HTMLInputElement ||
    active instanceof HTMLTextAreaElement ||
    active instanceof HTMLSelectElement ||
    document.querySelector('[role="dialog"]')
  ) {
    return
  }
  target.value?.focus({ preventScroll: true })
}

defineExpose({ locate, focusRegion, reset, zoom })

onBeforeUnmount(() => {
  cancelPrewarm()
  cancelPendingAnnualSwap()
  if (loadingTimer !== undefined) {
    window.clearTimeout(loadingTimer)
    loadingTimer = undefined
  }
  resizeObserver?.disconnect()
  map?.dispose()
})
</script>

<template>
  <div class="absolute inset-0" :class="isUsingOfflineFallback(basemap) ? (theme === 'light' ? 'bg-[#eff1ed]' : 'bg-[#0e1318]') : 'bg-map-surface'">
    <div
      ref="target"
      class="map-target absolute inset-0 outline-none! focus:outline-none! focus-visible:outline-none!"
      tabindex="0"
      aria-label="杭州夜间灯光与生态空间交互地图，可使用方向键平移，加减键缩放"
      @pointerenter="onMapPointerEnter"
    />

    <!-- 要素悬停轻量提示（<= 0.1s 响应） -->
    <div
      v-if="hoverTip"
      role="tooltip"
      class="pointer-events-none absolute z-(--z-float) max-w-56 -translate-x-1/2 -translate-y-[calc(100%+12px)] border border-signal bg-map-label px-2.5 py-1.5 text-xs text-ink shadow-md"
      :style="{ left: `${hoverTip.x}px`, top: `${hoverTip.y}px` }"
    >
      <strong class="block font-semibold text-ink">{{ hoverTip.name }}</strong>
      <span class="font-tech text-[10px] text-accent-ink">查看数据详情</span>
    </div>

    <!-- 移动端右侧工具栏（桌面端统一收编至右侧 OSM 风格垂直图标轨） -->
    <div
      class="desktop:hidden absolute right-3 z-(--z-float) grid justify-items-center gap-2 transition-[bottom,top] duration-(--duration-fast)"
      :class="mobileToolsOffset ? 'bottom-26' : 'top-18'"
      aria-label="地图操控工具"
    >
      <ButtonGroup orientation="vertical" gap="sm" class="p-1 drop-shadow-md" aria-label="缩放、复位与经纬网">
        <IconButton variant="floating" size="lg" label="放大地图" @click="zoom(1)"><Plus class="size-6" /></IconButton>
        <IconButton variant="floating" size="lg" label="缩小地图" @click="zoom(-1)"><Minus class="size-6" /></IconButton>
        <IconButton variant="floating" size="lg" label="复位至杭州全境" @click="reset">
          <Crosshair class="size-6" />
        </IconButton>
        <IconButton
          variant="control"
          size="lg"

          :class="graticuleVisible ? 'text-accent-ink!' : ''"
          :pressed="graticuleVisible"
          label="切换经纬网格"
          @click="emit('toggleGraticule')"
        >
          <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
            <circle cx="12" cy="12" r="9" />
            <ellipse cx="12" cy="12" rx="4.2" ry="9" />
            <path d="M3.5 9h17M3.5 15h17" />
          </svg>
        </IconButton>
      </ButtonGroup>
    </div>

    <!-- 左上状态告警/加载提示 -->
    <Alert v-if="loadFailed" tone="warning" class="absolute top-16 left-3 z-(--z-float) max-w-xs desktop:top-4 desktop:left-92">
      部分地图瓦片加载失败
      <Button variant="light" size="sm" class="ml-2" @click="reloadThematicLayers()">重试</Button>
    </Alert>
    <Tag v-else-if="mapLoading" variant="inverse" size="sm" class="absolute top-16 left-3 z-(--z-float) border-l-2 border-l-signal desktop:top-4 desktop:left-92" role="status">
      正在读取瓦片…
    </Tag>

    <!-- 实时 WGS84 坐标与缩放级别读数（供桌面与移动端底部测绘条读取或单独显示） -->
    <div class="pointer-events-none sr-only" aria-live="off">{{ currentPosition }} {{ currentZoom }}</div>
  </div>
</template>
