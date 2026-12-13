import Polygon from 'ol/geom/Polygon'
import { getArea } from 'ol/sphere'
import { fromLonLat } from 'ol/proj'
import type {
  AnalysisCell,
  CandidateDetail,
  LayerId,
  MapCatalog,
  RegionalStatistics,
} from '../types/map'

const layerNames: Record<LayerId, string> = {
  'night-lights': '夜间灯光分布',
  'night-light-change': '夜间灯光变化',
  'land-cover': '生态空间分布',
  'light-ecology-overlap': '夜光—生态关系',
  'candidate-zones': '重点核查候选区',
}

const unit = 'nW·cm⁻²·sr⁻¹'

/** 杭州市简明行政边界（WGS84） */
export const hangzhouBoundaryLonLat: [number, number][] = [
  [118.88, 30.35], [119.16, 30.46], [119.48, 30.58], [119.78, 30.52],
  [120.06, 30.58], [120.38, 30.51], [120.68, 30.39], [120.72, 30.22],
  [120.46, 30.08], [120.35, 29.92], [120.05, 29.85], [119.84, 29.66],
  [119.56, 29.52], [119.35, 29.26], [119.04, 29.18], [118.72, 29.24],
  [118.42, 29.45], [118.38, 29.74], [118.58, 29.98], [118.76, 30.18],
  [118.88, 30.35],
]

/** 钱塘江—富春江—新安江水系主干线（WGS84） */
export const qiantangRiverLonLat: [number, number][] = [
  [118.92, 29.55], [119.14, 29.46], [119.30, 29.48], [119.52, 29.64],
  [119.68, 29.79], [119.86, 29.95], [119.98, 30.04], [120.11, 30.16],
  [120.22, 30.24], [120.36, 30.31], [120.58, 30.36], [120.78, 30.33],
]

/** 千岛湖与西湖水域简明轮廓 */
export const qiandaoLakeLonLat: [number, number][] = [
  [118.68, 29.62], [118.88, 29.68], [119.09, 29.61], [119.12, 29.49],
  [118.92, 29.45], [118.72, 29.52], [118.68, 29.62],
]

export const westLakeLonLat: [number, number][] = [
  [120.132, 30.258], [120.156, 30.259], [120.159, 30.236], [120.134, 30.235], [120.132, 30.258],
]

/** 射线法判断经纬度点是否落在多边形环内 */
export function pointInRing(lon: number, lat: number, ring: readonly [number, number][]): boolean {
  let inside = false
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const xi = ring[i]![0]
    const yi = ring[i]![1]
    const xj = ring[j]![0]
    const yj = ring[j]![1]
    const intersect = yi > lat !== yj > lat && lon < ((xj - xi) * (lat - yi)) / (yj - yi + 1e-12) + xi
    if (intersect) inside = !inside
  }
  return inside
}

/** 点到折线最小角度距离（经度做余弦纬度修正） */
export function distanceToPolyline(lon: number, lat: number, line: readonly [number, number][]): number {
  const cosLat = 0.867 // cos(29.9°)
  let minDist = Infinity
  for (let i = 0; i < line.length - 1; i++) {
    const ax = line[i]![0] * cosLat
    const ay = line[i]![1]
    const bx = line[i + 1]![0] * cosLat
    const by = line[i + 1]![1]
    const px = lon * cosLat
    const py = lat
    const dx = bx - ax
    const dy = by - ay
    const lenSq = dx * dx + dy * dy
    const t = lenSq > 0 ? Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / lenSq)) : 0
    const dist = Math.hypot(px - (ax + t * dx), py - (ay + t * dy))
    if (dist < minDist) minDist = dist
  }
  return minDist
}

/** 确定性多尺度空间纹理场（模拟河谷走廊、浅丘起伏与城乡边缘细部肌理） */
export function spatialTexture(lon: number, lat: number): number {
  const u = (lon - 119.5) * 18
  const v = (lat - 29.8) * 20
  const o1 = Math.sin(u * 0.85 + Math.cos(v * 0.92)) * Math.cos(v * 0.78 - Math.sin(u * 0.64))
  const o2 = 0.5 * Math.sin(u * 2.3 - v * 1.9 + 1.1) * Math.cos(u * 1.7 + v * 2.5)
  const o3 = 0.25 * Math.sin(u * 5.4 + v * 4.7) * Math.cos(v * 6.1 - u * 3.8)
  return (o1 + o2 + o3) / 1.75
}

export const demoCatalog: MapCatalog = {
  version: 'demo',
  updatedAt: '2026-11-29',
  extent: [118.31, 29.04, 120.79, 30.62],
  years: [2015, 2020, 2024],
  pairs: [
    { id: '2015-2020', fromYear: 2015, toYear: 2020 },
    { id: '2015-2024', fromYear: 2015, toYear: 2024 },
    { id: '2020-2024', fromYear: 2020, toYear: 2024 },
  ],
  defaultPair: '2015-2024',
  landCoverYear: 2021,
  analysis: {
    radianceUnit: unit,
    ecologicalClassCodes: [10, 80, 90],
    brighteningThreshold: 0.5,
    methodSummary:
      '在双期均有效且已对齐的 VIIRS 像元上计算「晚期减早期」，叠置 ESA WorldCover 2021 林地/水体/湿地占比（聚合至夜光分析网格），筛选夜间仍具黑夜基底且周边呈增亮胁迫的生态关注区。',
  },
  regions: [
    { id: '330100', name: '杭州市全域', center: [119.65, 29.88], zoom: 9 },
    { id: '330106', name: '西湖区 · 钱塘江北岸', center: [120.11, 30.22], zoom: 11.4 },
    { id: '330110', name: '余杭区 · 良渚生态带', center: [119.97, 30.34], zoom: 11.2 },
    { id: '330109', name: '萧山区 · 湘湖走廊', center: [120.23, 30.12], zoom: 11.2 },
    { id: '330111', name: '富阳区 · 富春江沿岸', center: [119.93, 30.04], zoom: 11 },
    { id: '330112', name: '临安区 · 青山湖与天目山麓', center: [119.62, 30.25], zoom: 10.6 },
    { id: '330122', name: '桐庐县 · 富春山水廊道', center: [119.66, 29.80], zoom: 10.8 },
    { id: '330127', name: '淳安县 · 千岛湖生态保育区', center: [119.04, 29.58], zoom: 10.4 },
  ],
  legends: {
    'night-lights': {
      unit,
      items: [
        { label: '极低 / 暗夜基底', color: '#27364d', min: null, max: 2 },
        { label: '较低亮度', color: '#4f6d82', min: 2, max: 8 },
        { label: '中等亮度', color: '#ce8951', min: 8, max: 20 },
        { label: '高亮度核心', color: '#ffdd99', min: 20, max: null },
        { label: '无数据 / 缺测', color: null },
      ],
    },
    'night-light-change': {
      unit,
      items: [
        { label: '显著减弱', color: '#4175B7', min: null, max: -1.5 },
        { label: '轻微减弱', color: '#5894BA', min: -1.5, max: -0.5 },
        { label: '基本稳定', color: '#7D8997', min: -0.5, max: 0.5 },
        { label: '轻微增强', color: '#D47B46', min: 0.5, max: 1.5 },
        { label: '显著增强', color: '#F49A48', min: 1.5, max: null },
        { label: '无数据 / 缺测', color: null },
      ],
    },
    'land-cover': {
      unit: null,
      items: [
        { label: '树木覆盖 / 林地', color: '#43845A', code: 10 },
        { label: '永久水体', color: '#448FA8', code: 80 },
        { label: '草本湿地', color: '#6DA88B', code: 90 },
        { label: '非生态 / 无数据', color: null },
      ],
    },
    'light-ecology-overlap': {
      unit: null,
      items: [
        { label: '生态空间内显著增亮（≥1.5）', color: '#E78E46' },
        { label: '生态空间边缘轻度增亮（0.5–1.5）', color: '#BCA3DA' },
        { label: '非重叠或无数据', color: null },
      ],
    },
    'candidate-zones': {
      unit: null,
      items: [
        { label: '重点核查候选区边界', color: '#4FE0C1' },
        { label: '当前选中 / 高亮候选区', color: '#FFFA00' },
      ],
    },
  },
  layers: (Object.keys(layerNames) as LayerId[]).map((id) => ({
    id,
    name: layerNames[id],
    kind: id === 'candidate-zones' ? 'geojson' : 'xyz',
    assetKey: null,
    url: '',
    legendId: id,
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  })),
  sources: {
    'viirs-demo': {
      name: 'NOAA/VIIRS 年度夜间灯光确定性模拟栅格',
      product: 'Annual VNL V2.2 口径样例',
      url: 'https://eogdata.mines.edu/products/vnl/',
    },
    'worldcover-demo': {
      name: 'ESA WorldCover 2021 土地覆盖参照模拟样例',
      product: 'v200 生态地类口径',
      url: 'https://esa-worldcover.org/en/data-access',
    },
  },
}

interface UrbanPlume {
  lon: number
  lat: number
  sx: number
  sy: number
  angle: number
  amp2015: number
  g1520: number
  g2024: number
}

/** 杭州城镇建成区与科创走廊各向异性核（贴合真实空间格局） */
const urbanPlumes: UrbanPlume[] = [
  // 武林—湖滨—钱江新城核心
  { lon: 120.176, lat: 30.268, sx: 0.088, sy: 0.068, angle: -0.25, amp2015: 32.0, g1520: 0.06, g2024: 0.04 },
  // 滨江—钱江世纪城—萧山北翼
  { lon: 120.248, lat: 30.188, sx: 0.095, sy: 0.072, angle: 0.35, amp2015: 19.5, g1520: 0.24, g2024: 0.18 },
  // 萧山机场—钱塘大江东产业带
  { lon: 120.455, lat: 30.262, sx: 0.135, sy: 0.065, angle: 0.12, amp2015: 11.8, g1520: 0.26, g2024: 0.24 },
  // 城西科创大走廊（未来科技城—云城）
  { lon: 119.992, lat: 30.286, sx: 0.115, sy: 0.048, angle: -0.14, amp2015: 12.2, g1520: 0.42, g2024: 0.22 },
  // 良渚—仁和北翼组团
  { lon: 120.038, lat: 30.382, sx: 0.075, sy: 0.052, angle: 0.2, amp2015: 10.4, g1520: 0.28, g2024: 0.19 },
  // 临平—塘栖东北走廊
  { lon: 120.305, lat: 30.422, sx: 0.085, sy: 0.056, angle: 0.3, amp2015: 14.5, g1520: 0.22, g2024: 0.16 },
  // 临安城区—青山湖科技城北岸
  { lon: 119.738, lat: 30.252, sx: 0.092, sy: 0.046, angle: -0.08, amp2015: 10.2, g1520: 0.25, g2024: 0.32 },
  // 富阳主城—银湖走廊
  { lon: 119.948, lat: 30.064, sx: 0.078, sy: 0.054, angle: 0.45, amp2015: 11.2, g1520: 0.21, g2024: 0.17 },
  // 萧山南翼（临浦—所前）
  { lon: 120.255, lat: 30.052, sx: 0.072, sy: 0.048, angle: 0.15, amp2015: 7.8, g1520: 0.24, g2024: 0.21 },
  // 桐庐县城河谷核心
  { lon: 119.692, lat: 29.788, sx: 0.068, sy: 0.044, angle: 0.52, amp2015: 9.2, g1520: 0.19, g2024: 0.15 },
  // 建德新安江—梅城沿江点
  { lon: 119.282, lat: 29.476, sx: 0.062, sy: 0.042, angle: 0.22, amp2015: 7.4, g1520: 0.15, g2024: 0.12 },
  // 淳安千岛湖镇局部建成区
  { lon: 119.046, lat: 29.612, sx: 0.052, sy: 0.040, angle: -0.2, amp2015: 7.5, g1520: 0.24, g2024: 0.22 },
]

/** 生态暗夜汇（山脊森林、湖泊水面与湿地核心区，抑制内部灯光穿透并保持高生态覆盖） */
const darkSkySinks: { lon: number; lat: number; rx: number; ry: number; suppress: number; waterWeight: number; wetlandWeight: number }[] = [
  // 西湖西南五云山—云栖—之江山林
  { lon: 120.098, lat: 30.192, rx: 0.048, ry: 0.034, suppress: 0.965, waterWeight: 0.10, wetlandWeight: 0.08 },
  // 良渚—北湖草荡北部湿林带
  { lon: 119.935, lat: 30.382, rx: 0.048, ry: 0.032, suppress: 0.92, waterWeight: 0.18, wetlandWeight: 0.28 },
  // 湘湖—石岩山生态走廊
  { lon: 120.205, lat: 30.105, rx: 0.048, ry: 0.034, suppress: 0.974, waterWeight: 0.30, wetlandWeight: 0.14 },
  // 青山湖水面及南侧水林带
  { lon: 119.782, lat: 30.210, rx: 0.050, ry: 0.030, suppress: 0.93, waterWeight: 0.36, wetlandWeight: 0.16 },
  // 富春江东洲南岸山谷湿地
  { lon: 119.992, lat: 30.015, rx: 0.044, ry: 0.028, suppress: 0.92, waterWeight: 0.28, wetlandWeight: 0.20 },
  // 五常—闲林南翼山林
  { lon: 120.015, lat: 30.228, rx: 0.044, ry: 0.030, suppress: 0.955, waterWeight: 0.12, wetlandWeight: 0.22 },
  // 桐庐富春山居北岸绿楔
  { lon: 119.642, lat: 29.825, rx: 0.046, ry: 0.030, suppress: 0.91, waterWeight: 0.18, wetlandWeight: 0.10 },
  // 千岛湖大水面暗夜核心
  { lon: 118.960, lat: 29.555, rx: 0.240, ry: 0.130, suppress: 0.93, waterWeight: 0.68, wetlandWeight: 0.10 },
  // 西湖水面
  { lon: 120.144, lat: 30.247, rx: 0.020, ry: 0.018, suppress: 0.78, waterWeight: 0.74, wetlandWeight: 0.08 },
]

/** 照明整治与老工业搬迁减亮区（2015 年存在老工业/高眩光基数，至 2020/2024 逐步腾退降亮，形成蓝色负变化斑块） */
const dimmingZones = [
  // 拱墅半山—大运河北段老工业关停复绿
  { lon: 120.148, lat: 30.365, rx: 0.048, ry: 0.034, base2015: 4.8, drop1520: 1.85, drop2024: 1.15 },
  // 西溪北翼—蒋村暗夜照明管控缓冲带
  { lon: 120.055, lat: 30.295, rx: 0.034, ry: 0.025, base2015: 3.8, drop1520: 0.95, drop2024: 1.25 },
  // 富阳江南造纸腾退生态修复区
  { lon: 119.908, lat: 29.992, rx: 0.042, ry: 0.028, base2015: 4.2, drop1520: 1.55, drop2024: 0.95 },
]

function evalPlume(lon: number, lat: number, p: UrbanPlume): number {
  const dx = lon - p.lon
  const dy = (lat - p.lat) * 1.12
  const c = Math.cos(p.angle)
  const s = Math.sin(p.angle)
  const rx = (dx * c + dy * s) / p.sx
  const ry = (-dx * s + dy * c) / p.sy
  return Math.exp(-0.5 * (rx * rx + ry * ry))
}

/** 计算给定经纬度在指定年份（如 2015 / 2020 / 2024）的模拟夜光辐亮度 */
export function sampleAnnualRadiance(lon: number, lat: number, year: number): number {
  const tex = spatialTexture(lon, lat)
  const mod = 1 + 0.22 * tex

  const t1520 = Math.max(0, Math.min(1, (year - 2015) / 5))
  const t2024 = Math.max(0, Math.min(1, (year - 2020) / 4))

  let rad = 0.16 + 0.06 * (tex + 1)
  for (const p of urbanPlumes) {
    const w = evalPlume(lon, lat, p)
    if (w < 0.002) continue
    // 外围扩张环增速显著高于早已饱和的市中心极核
    const ringFactor = 1 + 0.65 * w * (1 - w) * 4
    const g = 1 + p.g1520 * t1520 * ringFactor + p.g2024 * t2024 * ringFactor
    rad += p.amp2015 * w * g * mod
  }

  // 钱塘江—富春江沿江城镇交通微廊道
  const dRiver = distanceToPolyline(lon, lat, qiantangRiverLonLat)
  if (dRiver < 0.055 && lon > 119.25) {
    const riverBelt = Math.exp(-Math.pow(dRiver / 0.028, 2))
    rad += riverBelt * (1.25 + 0.55 * t1520 + 0.45 * t2024) * (0.85 + 0.25 * tex)
  }

  // 照明管控与老工业搬迁减亮效应（含 2015 基期工业光与逐期消减）
  for (const z of dimmingZones) {
    const d2 = Math.pow((lon - z.lon) / z.rx, 2) + Math.pow((lat - z.lat) / z.ry, 2)
    if (d2 < 6) {
      const k = Math.exp(-0.5 * d2)
      rad += k * Math.max(0.4, z.base2015 - z.drop1520 * t1520 - z.drop2024 * t2024)
    }
  }

  // 生态山体与大型湖泊暗夜汇抑制内部光散射
  let keep = 1
  for (const s of darkSkySinks) {
    const d2 = Math.pow((lon - s.lon) / s.rx, 2) + Math.pow((lat - s.lat) / s.ry, 2)
    if (d2 < 5.5) {
      keep *= 1 - s.suppress * Math.exp(-0.52 * d2)
    }
  }

  return Number(Math.max(0.08, rad * keep).toFixed(2))
}

/** 近似判定经纬度归属的演示统计分区 */
const districtAnchors: { id: string; lon: number; lat: number; weight: number }[] = [
  { id: '330106', lon: 120.12, lat: 30.23, weight: 1.25 },
  { id: '330110', lon: 119.98, lat: 30.35, weight: 1.0 },
  { id: '330109', lon: 120.28, lat: 30.14, weight: 0.95 },
  { id: '330111', lon: 119.93, lat: 30.03, weight: 0.95 },
  { id: '330112', lon: 119.56, lat: 30.24, weight: 0.78 },
  { id: '330122', lon: 119.66, lat: 29.79, weight: 0.88 },
  { id: '330127', lon: 118.98, lat: 29.55, weight: 0.72 },
]

export function classifyMockRegion(lon: number, lat: number): string {
  let bestId = '330127'
  let bestScore = Infinity
  for (const d of districtAnchors) {
    const score = Math.hypot((lon - d.lon) * 0.87, lat - d.lat) * d.weight
    if (score < bestScore) {
      bestScore = score
      bestId = d.id
    }
  }
  return bestId
}

/** 模拟研究区网格点查（与地图栅格绘制、候选区多边形取样、区域统计 100% 共享同一数学场） */
export function queryMockAnalysisCell(lon: number, lat: number, pair?: string): AnalysisCell | null {
  const [west, south, east, north] = demoCatalog.extent
  if (lon < west || lon > east || lat < south || lat > north) return null
  if (!pointInRing(lon, lat, hangzhouBoundaryLonLat)) return null

  const col = Math.floor((lon - west) / 0.0045)
  const row = Math.floor((north - lat) / 0.0045)
  const tex = spatialTexture(lon, lat)

  const dRiver = distanceToPolyline(lon, lat, qiantangRiverLonLat)
  const inQiandao = pointInRing(lon, lat, qiandaoLakeLonLat)
  const inWestLake = pointInRing(lon, lat, westLakeLonLat)

  let sinkWater = inQiandao ? 0.82 : inWestLake ? 0.84 : dRiver < 0.014 ? (0.014 - dRiver) * 48 : 0
  let sinkWetland = dRiver < 0.028 ? (0.028 - dRiver) * 6.5 : 0.03
  let sinkBoost = 0
  for (const s of darkSkySinks) {
    const d2 = Math.pow((lon - s.lon) / s.rx, 2) + Math.pow((lat - s.lat) / s.ry, 2)
    if (d2 < 4) {
      const k = Math.exp(-0.6 * d2)
      sinkWater = Math.max(sinkWater, s.waterWeight * k)
      sinkWetland = Math.max(sinkWetland, s.wetlandWeight * k)
      sinkBoost = Math.max(sinkBoost, k)
    }
  }

  const rad2021 = sampleAnnualRadiance(lon, lat, 2021)
  const urbanIntensity = Math.min(0.92, Math.pow(Math.min(1, rad2021 / 18), 0.72))

  const waterRatio = Number(Math.min(0.84, Math.max(0.01, sinkWater + 0.02 * (tex + 1))).toFixed(2))
  const wetlandRatio = Number(Math.min(0.88 - waterRatio, Math.max(0.01, sinkWetland * (1 - urbanIntensity * 0.65))).toFixed(2))
  const maxNaturalCap = Number(Math.max(0.12, 0.91 - 0.04 * Math.abs(tex)).toFixed(2))
  const rawTree = (0.76 * (1 - urbanIntensity) + 0.24 * sinkBoost + 0.05 * tex) * (1 - waterRatio * 0.85)
  const treeRatio = Number(Math.max(0.02, Math.min(maxNaturalCap - waterRatio - wetlandRatio, rawTree)).toFixed(2))

  const coverRatios = [
    { code: 10, ratio: treeRatio },
    { code: 80, ratio: waterRatio },
    { code: 90, ratio: wetlandRatio },
  ].filter((item) => item.ratio >= 0.02)

  const ecologicalCoverRatio = Number(
    Math.min(1, coverRatios.reduce((acc, item) => acc + item.ratio, 0)).toFixed(2),
  )

  const radianceSeries = demoCatalog.years.map((yr) => ({
    year: yr,
    radiance: sampleAnnualRadiance(lon, lat, yr),
  }))

  let nightLight: AnalysisCell['nightLight'] = null
  if (pair) {
    const [fromStr, toStr] = pair.split('-')
    const fromYear = Number(fromStr)
    const toYear = Number(toStr)
    if (Number.isFinite(fromYear) && Number.isFinite(toYear)) {
      const fromRadiance = sampleAnnualRadiance(lon, lat, fromYear)
      const toRadiance = sampleAnnualRadiance(lon, lat, toYear)
      nightLight = {
        pair,
        fromRadiance,
        toRadiance,
        radianceChange: Number((toRadiance - fromRadiance).toFixed(2)),
      }
    }
  }

  return {
    id: `HZ-${row}-${col}`,
    landCoverYear: demoCatalog.landCoverYear,
    coverRatios,
    ecologicalCoverRatio,
    nightLight,
    radianceSeries,
  }
}

export interface DemoCandidateRecord extends CandidateDetail {
  ring: [number, number][]
  center: [number, number]
}

export const demoCandidates: DemoCandidateRecord[] = [
  {
    id: 'cz-westlake-south',
    name: '西湖群山南麓·之江生态缘',
    pair: '2015-2024',
    regionId: '330106',
    regionName: '西湖区',
    summary: '紧邻钱塘江北岸与五云山—之江林区，外围滨江与转塘建设增亮显著，核心山谷仍维持低夜光暗夜基底（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [120.098, 30.192],
    ring: [
      [120.072, 30.204],
      [120.118, 30.206],
      [120.124, 30.180],
      [120.086, 30.174],
      [120.068, 30.188],
      [120.072, 30.204],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
  {
    id: 'cz-liangzhu-wetland',
    name: '良渚—瓶窑北部湿林过渡带',
    pair: '2015-2024',
    regionId: '330110',
    regionName: '余杭区',
    summary: '处于良渚组团北缘与北湖草荡林湿交错带，2015–2024 年间南侧城镇路网照明持续扩张，需关注湿地北缘暗夜生境保护（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [119.935, 30.382],
    ring: [
      [119.906, 30.396],
      [119.958, 30.400],
      [119.966, 30.370],
      [119.922, 30.364],
      [119.900, 30.379],
      [119.906, 30.396],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
  {
    id: 'cz-xianghu-ridge',
    name: '湘湖—石岩山南翼生态走廊',
    pair: '2015-2024',
    regionId: '330109',
    regionName: '萧山区',
    summary: '湘湖水体与南部石岩山林带交界处，处于萧山主城与南部临浦组团夹击下的暗夜生态微廊道（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [120.205, 30.105],
    ring: [
      [120.182, 30.118],
      [120.226, 30.120],
      [120.230, 30.092],
      [120.192, 30.088],
      [120.178, 30.103],
      [120.182, 30.118],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
  {
    id: 'cz-qingshan-edge',
    name: '青山湖西南湿地与林缘带',
    pair: '2015-2024',
    regionId: '330112',
    regionName: '临安区',
    summary: '青山湖水面及南侧浅丘林地，北岸科技城向西延伸带来湖岸夜光抬升梯度，湖湾南侧维持优质暗夜水林空间（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [119.782, 30.210],
    ring: [
      [119.754, 30.223],
      [119.806, 30.225],
      [119.812, 30.197],
      [119.764, 30.195],
      [119.750, 30.209],
      [119.754, 30.223],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
  {
    id: 'cz-fuchun-bend',
    name: '富春江东洲湿地南岸山谷',
    pair: '2015-2024',
    regionId: '330111',
    regionName: '富阳区',
    summary: '富春江江心洲与南岸山地森林连接带，沿江交通廊道增亮背景下内部仍保留高比例水林暗夜空间（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [119.992, 30.015],
    ring: [
      [119.966, 30.028],
      [120.014, 30.030],
      [120.018, 30.002],
      [119.974, 29.998],
      [119.962, 30.014],
      [119.966, 30.028],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
  {
    id: 'cz-qiandao-east',
    name: '千岛湖东南湖湾暗夜保育单元',
    pair: '2015-2024',
    regionId: '330127',
    regionName: '淳安县',
    summary: '千岛湖东南湖湾与深丘林地交错带，全区暗夜质量极佳，北侧城镇连接线存在微弱外围光梯度（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [119.065, 29.555],
    ring: [
      [119.035, 29.572],
      [119.092, 29.574],
      [119.098, 29.538],
      [119.045, 29.535],
      [119.030, 29.554],
      [119.035, 29.572],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
  {
    id: 'cz-yuhang-2015-2020',
    name: '五常—闲林南翼林缘（2015–2020）',
    pair: '2015-2020',
    regionId: '330110',
    regionName: '余杭区',
    summary: '2015–2020 年城西科创大走廊建设高峰期北侧夜光快速攀升，与南翼小和山—闲林山脊暗夜带形成显著梯度（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [120.015, 30.228],
    ring: [
      [119.990, 30.241],
      [120.036, 30.243],
      [120.040, 30.215],
      [119.998, 30.212],
      [119.988, 30.227],
      [119.990, 30.241],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
  {
    id: 'cz-tonglu-2015-2020',
    name: '桐庐富春山居北岸绿楔（2015–2020）',
    pair: '2015-2020',
    regionId: '330122',
    regionName: '桐庐县',
    summary: '富春江北岸山林绿楔，南侧河谷县城与沿江走廊增亮明显，绿楔内部保持完整低亮森林生态基底（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [119.642, 29.825],
    ring: [
      [119.614, 29.839],
      [119.666, 29.841],
      [119.672, 29.811],
      [119.622, 29.808],
      [119.610, 29.824],
      [119.614, 29.839],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
  {
    id: 'cz-qingshan-2020-2024',
    name: '青山湖科技城南侧水林带（2020–2024）',
    pair: '2020-2024',
    regionId: '330112',
    regionName: '临安区',
    summary: '2020–2024 年北岸产业园区夜间照明持续向湖岸扩展，南侧水林生态带构成关键光污染缓冲屏障（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [119.782, 30.210],
    ring: [
      [119.758, 30.222],
      [119.804, 30.223],
      [119.808, 30.197],
      [119.766, 30.195],
      [119.755, 30.209],
      [119.758, 30.222],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
  {
    id: 'cz-westlake-2020-2024',
    name: '云栖—五云山生态保护核心（2020–2024）',
    pair: '2020-2024',
    regionId: '330106',
    regionName: '西湖区',
    summary: '周边滨江与之江组团夜光稳步抬升，五云山—云栖山脊竹林维持稳定低辐亮度暗夜生境（模拟核查样例）。',
    areaKm2: 0,
    landCoverYear: 2021,
    center: [120.098, 30.192],
    ring: [
      [120.078, 30.204],
      [120.118, 30.205],
      [120.122, 30.181],
      [120.084, 30.178],
      [120.075, 30.192],
      [120.078, 30.204],
    ],
    metrics: { fromRadiance: 0, toRadiance: 0, radianceChange: 0, ecologicalCoverRatio: 0, surroundingRadianceChange: 0 },
    selectionCriteria: [],
    sourceIds: ['viirs-demo', 'worldcover-demo'],
  },
]

// 对每个候选区执行真实多边形内部网格采样与外围缓冲带采样，使候选区指标、点查与栅格完全自洽
for (const candidate of demoCandidates) {
  candidate.areaKm2 = Number((getArea(new Polygon([candidate.ring.map((p) => fromLonLat(p))])) / 1e6).toFixed(2))

  const lons = candidate.ring.map((p) => p[0])
  const lats = candidate.ring.map((p) => p[1])
  const minLon = Math.min(...lons)
  const maxLon = Math.max(...lons)
  const minLat = Math.min(...lats)
  const maxLat = Math.max(...lats)

  const insideSamples: AnalysisCell[] = []
  for (let i = 0; i <= 6; i++) {
    for (let j = 0; j <= 6; j++) {
      const lon = minLon + ((maxLon - minLon) * i) / 6
      const lat = minLat + ((maxLat - minLat) * j) / 6
      if (pointInRing(lon, lat, candidate.ring)) {
        const c = queryMockAnalysisCell(lon, lat, candidate.pair)
        if (c?.nightLight) insideSamples.push(c)
      }
    }
  }
  if (!insideSamples.length) {
    const centerCell = queryMockAnalysisCell(candidate.center[0], candidate.center[1], candidate.pair)
    if (centerCell?.nightLight) insideSamples.push(centerCell)
  }

  const avg = (fn: (c: AnalysisCell) => number) =>
    Number((insideSamples.reduce((sum, item) => sum + fn(item), 0) / Math.max(1, insideSamples.length)).toFixed(2))

  const fromRadiance = avg((c) => c.nightLight!.fromRadiance ?? 0)
  const toRadiance = avg((c) => c.nightLight!.toRadiance ?? 0)
  const radianceChange = Number((toRadiance - fromRadiance).toFixed(2))
  const ecologicalCoverRatio = avg((c) => c.ecologicalCoverRatio ?? 0)

  // 外围 4.5km–7.5km 环形缓冲带邻接增亮胁迫（取正增亮分位数均值，过滤市中心极值异常）
  const ringChanges: number[] = []
  for (let deg = 0; deg < 360; deg += 24) {
    const rad = (deg * Math.PI) / 180
    for (const r of [0.046, 0.064]) {
      const sampleLon = candidate.center[0] + Math.cos(rad) * r * 1.12
      const sampleLat = candidate.center[1] + Math.sin(rad) * r
      const cell = queryMockAnalysisCell(sampleLon, sampleLat, candidate.pair)
      if (cell?.nightLight?.radianceChange != null) {
        ringChanges.push(Math.min(3.4, cell.nightLight.radianceChange))
      }
    }
  }
  ringChanges.sort((a, b) => b - a)
  const topHalf = ringChanges.slice(0, Math.max(1, Math.ceil(ringChanges.length * 0.45)))
  const surroundingRadianceChange = topHalf.length
    ? Number((topHalf.reduce((a, b) => a + b, 0) / topHalf.length).toFixed(2))
    : null

  candidate.metrics = {
    fromRadiance,
    toRadiance,
    radianceChange,
    ecologicalCoverRatio,
    surroundingRadianceChange,
  }

  candidate.radianceSeries = demoCatalog.years.map((yr) => ({
    year: yr,
    radiance: Number(
      (
        insideSamples.reduce(
          (sum, c) => sum + (c.radianceSeries?.find((s) => s.year === yr)?.radiance ?? 0),
          0,
        ) / Math.max(1, insideSamples.length)
      ).toFixed(2),
    ),
  }))

  candidate.selectionCriteria = [
    {
      metric: 'toRadiance',
      operator: 'lte',
      threshold: 2.0,
      label: `区内维持暗夜低辐亮度基底（当前均值 ${toRadiance.toFixed(2)} ≤ 2.0 ${unit}）`,
    },
    {
      metric: 'ecologicalCoverRatio',
      operator: 'gte',
      threshold: 0.6,
      label: `林地/水体/湿地复合生态占比达 ${(ecologicalCoverRatio * 100).toFixed(0)}%（阈值 ≥ 60%）`,
    },
    {
      metric: 'surroundingRadianceChange',
      operator: 'gte',
      threshold: 0.45,
      label: `外围邻接走廊存在增亮胁迫（缓冲上沿均值 ${surroundingRadianceChange != null ? (surroundingRadianceChange >= 0 ? '+' : '') + surroundingRadianceChange.toFixed(2) : '—'} ${unit}）`,
    },
  ]
}

const statsCache = new Map<string, RegionalStatistics>()

/** 对杭州市域确定性分析网格做真实空间积分汇总（按对比期与分区缓存） */
export function getMockStatistics(pair: string, regionId: string): RegionalStatistics {
  const cacheKey = `${pair}:${regionId}`
  const hit = statsCache.get(cacheKey)
  if (hit) return hit

  const [west, south, east, north] = demoCatalog.extent
  const dLon = 0.025
  const dLat = 0.022
  // 单个采样格在北纬 30° 处的近似球面面积（km²）
  const cellAreaKm2 = (dLon * 111.32 * Math.cos((29.9 * Math.PI) / 180)) * (dLat * 110.85)

  let validCells = 0
  let sumChange = 0
  let ecoBrightCells = 0

  for (let lat = south + dLat / 2; lat < north; lat += dLat) {
    for (let lon = west + dLon / 2; lon < east; lon += dLon) {
      if (!pointInRing(lon, lat, hangzhouBoundaryLonLat)) continue
      if (regionId !== '330100' && classifyMockRegion(lon, lat) !== regionId) continue
      const cell = queryMockAnalysisCell(lon, lat, pair)
      if (!cell?.nightLight || cell.nightLight.radianceChange == null) continue
      validCells++
      sumChange += cell.nightLight.radianceChange
      if ((cell.ecologicalCoverRatio ?? 0) >= 0.6 && cell.nightLight.radianceChange >= 0.5) {
        ecoBrightCells++
      }
    }
  }

  const matchingCandidates = demoCandidates.filter(
    (c) => c.pair === pair && (regionId === '330100' || c.regionId === regionId),
  )

  const result: RegionalStatistics = {
    version: 'demo',
    pair,
    regionId,
    validAreaKm2: Number((validCells * cellAreaKm2).toFixed(1)),
    meanRadianceChange: validCells > 0 ? Number((sumChange / validCells).toFixed(2)) : null,
    brightenedEcologicalAreaKm2: Number((ecoBrightCells * cellAreaKm2).toFixed(1)),
    candidateCount: matchingCandidates.length,
  }
  statsCache.set(cacheKey, result)
  return result
}
