import { addCoordinateTransforms, addProjection } from 'ol/proj'
import Projection from 'ol/proj/Projection'

const EARTH_RADIUS = 6378137.0
const HALF_CIRCUMFERENCE = Math.PI * EARTH_RADIUS
const MAX_MERCATOR_LAT = 85.05112877980659

const KRASOVSKY_A = 6378245.0
const KRASOVSKY_EE = 0.00669342162296594323

function outOfChina(lon: number, lat: number): boolean {
  return lon < 72.004 || lon > 137.8347 || lat < 0.8293 || lat > 55.8271
}

function transformLat(x: number, y: number): number {
  let ret =
    -100.0 +
    2.0 * x +
    3.0 * y +
    0.2 * y * y +
    0.1 * x * y +
    0.2 * Math.sqrt(Math.abs(x))
  ret += ((20.0 * Math.sin(6.0 * x * Math.PI) + 20.0 * Math.sin(2.0 * x * Math.PI)) * 2.0) / 3.0
  ret += ((20.0 * Math.sin(y * Math.PI) + 40.0 * Math.sin((y / 3.0) * Math.PI)) * 2.0) / 3.0
  ret += ((160.0 * Math.sin((y / 12.0) * Math.PI) + 320.0 * Math.sin((y * Math.PI) / 30.0)) * 2.0) / 3.0
  return ret
}

function transformLon(x: number, y: number): number {
  let ret =
    300.0 +
    x +
    2.0 * y +
    0.1 * x * x +
    0.1 * x * y +
    0.1 * Math.sqrt(Math.abs(x))
  ret += ((20.0 * Math.sin(6.0 * x * Math.PI) + 20.0 * Math.sin(2.0 * x * Math.PI)) * 2.0) / 3.0
  ret += ((20.0 * Math.sin(x * Math.PI) + 40.0 * Math.sin((x / 3.0) * Math.PI)) * 2.0) / 3.0
  ret += ((150.0 * Math.sin((x / 12.0) * Math.PI) + 300.0 * Math.sin((x / 30.0) * Math.PI)) * 2.0) / 3.0
  return ret
}

function gcjDelta(lon: number, lat: number): [number, number] {
  const radLat = (lat / 180.0) * Math.PI
  let magic = Math.sin(radLat)
  magic = 1 - KRASOVSKY_EE * magic * magic
  const sqrtMagic = Math.sqrt(magic)
  let dLat = transformLat(lon - 105.0, lat - 35.0)
  let dLon = transformLon(lon - 105.0, lat - 35.0)
  dLat = (dLat * 180.0) / (((KRASOVSKY_A * (1 - KRASOVSKY_EE)) / (magic * sqrtMagic)) * Math.PI)
  dLon = (dLon * 180.0) / ((KRASOVSKY_A / sqrtMagic) * Math.cos(radLat) * Math.PI)
  return [dLon, dLat]
}

/** WGS84 -> GCJ-02（火星坐标） */
export function wgs84ToGcj02(lon: number, lat: number): [number, number] {
  if (outOfChina(lon, lat)) return [lon, lat]
  const [dLon, dLat] = gcjDelta(lon, lat)
  return [lon + dLon, lat + dLat]
}

/** GCJ-02 -> WGS84 迭代反算（精度 < 1e-6° ≈ 0.1 m） */
export function gcj02ToWgs84(lon: number, lat: number): [number, number] {
  if (outOfChina(lon, lat)) return [lon, lat]
  let wgsLon = lon
  let wgsLat = lat
  for (let i = 0; i < 6; i++) {
    const [gLon, gLat] = wgs84ToGcj02(wgsLon, wgsLat)
    const dLon = gLon - lon
    const dLat = gLat - lat
    wgsLon -= dLon
    wgsLat -= dLat
    if (Math.abs(dLon) < 1e-7 && Math.abs(dLat) < 1e-7) break
  }
  return [wgsLon, wgsLat]
}

function mercatorToLonLat(x: number, y: number): [number, number] {
  const lon = (x / EARTH_RADIUS) * (180.0 / Math.PI)
  const lat = (2.0 * Math.atan(Math.exp(y / EARTH_RADIUS)) - Math.PI / 2.0) * (180.0 / Math.PI)
  return [lon, lat]
}

function lonLatToMercator(lon: number, lat: number): [number, number] {
  const clampedLat = Math.max(-MAX_MERCATOR_LAT, Math.min(MAX_MERCATOR_LAT, lat))
  const x = (lon * Math.PI * EARTH_RADIUS) / 180.0
  const radLat = (clampedLat * Math.PI) / 180.0
  const y = EARTH_RADIUS * Math.log(Math.tan(Math.PI / 4.0 + radLat / 2.0))
  return [x, y]
}

let registered = false

/**
 * 幂等向 OpenLayers 注册 GCJ02:3857 投影及与 EPSG:3857 的双向变换，
 * 使高德在线瓦片实时无偏重投影对齐到 WGS84 / EPSG:3857 专题图层。
 */
export function ensureGcj02Projection(): void {
  if (registered) return
  registered = true

  const gcjProj = new Projection({
    code: 'GCJ02:3857',
    units: 'm',
    extent: [-HALF_CIRCUMFERENCE, -HALF_CIRCUMFERENCE, HALF_CIRCUMFERENCE, HALF_CIRCUMFERENCE],
    global: true,
    axisOrientation: 'enu',
  })

  addProjection(gcjProj)
  addCoordinateTransforms(
    'EPSG:3857',
    gcjProj,
    ([x, y]) => {
      const [lon, lat] = mercatorToLonLat(x!, y!)
      const [gLon, gLat] = wgs84ToGcj02(lon, lat)
      return lonLatToMercator(gLon, gLat)
    },
    ([gx, gy]) => {
      const [gLon, gLat] = mercatorToLonLat(gx!, gy!)
      const [lon, lat] = gcj02ToWgs84(gLon, gLat)
      return lonLatToMercator(lon, lat)
    },
  )
}
