import type { BasemapId, LayerId, MapMode, ThematicStackId } from '../types/map'
import { appEnv } from './env'

export const BASEMAP_STORAGE_KEY = 'atlas-default-basemap'
export const hasTiandituToken = appEnv.hasTiandituToken
export const defaultBasemap = appEnv.defaultBasemap

export const references = [
  {file:'hangzhou_datav_districts_reference', name:'区县参考界', color:'#b9c6e4'},
  {file:'hangzhou_worldcover_water_2021_100m', name:'水体 · 2021', color:'#38bdf8'},
  {file:'hangzhou_waterways_schematic', name:'水系示意', color:'#60a5fa'},
  {file:'hangzhou_wdpa_polygons', name:'WDPA 保护地', color:'#22c55e'},
  {file:'hangzhou_protected_areas_classified_20261203', name:'保护区（含示意）', color:'#5eead4'},
  {file:'hangzhou_light_sources_verified_20261203', name:'代表光源', color:'#ffb14c'},
  {file:'inspection_candidates_20261203', name:'候选区中心点', color:'#f472b6'},
]

export function isReferenceLayer(id: ThematicStackId): id is `ref:${string}` {
  return id.startsWith('ref:')
}

export const defaultLayerOrder: ThematicStackId[] = [
  ...references.map(({ file }) => `ref:${file}` as const).reverse(),
  'candidate-zones',
  'primary-light',
  'light-ecology-overlap',
  'land-cover',
]

export const defaultLayerOpacities: Record<ThematicStackId, number> = {
  ...Object.fromEntries(references.map(({ file }) => [`ref:${file}`, 100])),
  'candidate-zones': 100,
  'primary-light': 72,
  'light-ecology-overlap': 75,
  'land-cover': 55,
}

export const basemaps: { id: BasemapId; name: string; description: string }[] = [
  { id: 'tianditu', name: '天地图矢量', description: '国家地理信息公共服务平台矢量与注记底图（CGCS2000 零偏移）' },
  { id: 'tianditu-img', name: '天地图影像', description: '国家地理信息公共服务平台卫星影像与中文注记（CGCS2000 零偏移）' },
  { id: 'offline', name: '区县底图', description: 'MySQL 发布的杭州区县参考界及地名' },
]

function isValidBasemap(value: string | null): value is BasemapId {
  return basemaps.some((entry) => entry.id === value)
}

export function readSavedDefaultBasemap(): BasemapId | null {
  try {
    const raw = window.localStorage.getItem(BASEMAP_STORAGE_KEY)
    return isValidBasemap(raw) ? raw : null
  } catch {
    return null
  }
}

export function resolveInitialBasemap(): BasemapId {
  return readSavedDefaultBasemap() ?? appEnv.defaultBasemap
}

export function saveDefaultBasemap(id: BasemapId): void {
  try {
    window.localStorage.setItem(BASEMAP_STORAGE_KEY, id)
  } catch {
    // 隐私模式禁用本地存储时静默降级
  }
}

export function clearSavedDefaultBasemap(): void {
  try {
    window.localStorage.removeItem(BASEMAP_STORAGE_KEY)
  } catch {
    // 隐私模式禁用本地存储时静默降级
  }
}

export const modes: { id: MapMode; code: string; name: string; shortName: string; description: string }[] = [
  { id: 'annual', code: '01', name: '夜光分布', shortName: '分布', description: '按单一年度查看夜间灯光辐亮度' },
  { id: 'change', code: '02', name: '夜光变化', shortName: '变化', description: '晚期减早期 · 蓝色减弱，琥珀色增强' },
  { id: 'compare', code: '02-S', name: '夜光对比', shortName: '对比', description: '拖动分界线，同图例比对两期夜光' },
]

export const overlays: { id: LayerId; code: string; name: string; detail: string; color: string }[] = [
  { id: 'land-cover', code: '03', name: '生态空间分布', detail: '林地、水体与草本湿地底类', color: '#43845A' },
  { id: 'light-ecology-overlap', code: '04', name: '夜光—生态关系', detail: '增亮像元与生态空间叠置区', color: '#E78E46' },
  { id: 'candidate-zones', code: '05', name: '重点候选区', detail: '点按地图轮廓查看数据详情', color: '#4FE0C1' },
]

export const ecologicalClassLabels: Record<number, { name: string; color: string }> = {
  10: { name: '树木覆盖 / 林地', color: '#43845A' },
  20: { name: '灌木', color: '#ffbb22' },
  30: { name: '草地', color: '#c4cf57' },
  80: { name: '永久水体', color: '#448FA8' },
  90: { name: '草本湿地', color: '#6DA88B' },
}

export const swipeLimits = { min: 4, max: 96 }
