import type { Extent } from 'ol/extent'
import { fromLonLat } from 'ol/proj'
import {
  demoCatalog,
  distanceToPolyline,
  hangzhouBoundaryLonLat,
  pointInRing,
  qiandaoLakeLonLat,
  qiantangRiverLonLat,
  queryMockAnalysisCell,
  spatialTexture,
  westLakeLonLat,
} from './catalog'
import type { LayerId } from '../types/map'

export {
  hangzhouBoundaryLonLat,
  qiandaoLakeLonLat,
  qiantangRiverLonLat,
  westLakeLonLat,
}

const width = 1280
const height = 854

/** Web Mercator Y 坐标映射，使演示栅格与 OpenLayers EPSG:3857 矢量严格对齐 */
function mercY(lat: number) {
  const rad = (lat * Math.PI) / 180
  return Math.log(Math.tan(Math.PI / 4 + rad / 2))
}

function pixelToLonLat(x: number, y: number, extent: Extent, southY: number, northY: number): [number, number] {
  const lon = extent[0]! + (x / width) * (extent[2]! - extent[0]!)
  const lat = ((2 * Math.atan(Math.exp(northY - (y / height) * (northY - southY))) - Math.PI / 2) * 180) / Math.PI
  return [lon, lat]
}

function hexToRgb(hex: string): [number, number, number] {
  const clean = hex.replace('#', '')
  const num = Number.parseInt(clean, 16)
  return [(num >> 16) & 255, (num >> 8) & 255, num & 255]
}

function makeCanvas() {
  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height
  return canvas.getContext('2d')!
}

export const hangzhouCities: { lon: number; lat: number; label: string; major?: boolean }[] = [
  { lon: 120.168, lat: 30.272, label: '杭州主城区', major: true },
  { lon: 120.268, lat: 30.182, label: '萧山' },
  { lon: 119.995, lat: 30.335, label: '余杭·良渚' },
  { lon: 120.305, lat: 30.422, label: '临平' },
  { lon: 120.468, lat: 30.295, label: '钱塘' },
  { lon: 119.952, lat: 30.055, label: '富阳' },
  { lon: 119.725, lat: 30.242, label: '临安' },
  { lon: 119.688, lat: 29.790, label: '桐庐' },
  { lon: 119.281, lat: 29.476, label: '建德' },
  { lon: 119.042, lat: 29.612, label: '淳安' },
  { lon: 118.905, lat: 29.548, label: '千岛湖', major: false },
]

export function toMercatorRing(ring: [number, number][]) {
  return ring.map(([lon, lat]) => fromLonLat([lon, lat]))
}

/** 绘制暗夜地形晕渲底图（天目山—千里岗山脊阴影 + 杭嘉湖平原过渡 + 钱塘江/千岛湖暗色水体基底） */
export function drawTerrain(extent: Extent): string {
  const ctx = makeCanvas()
  const image = ctx.createImageData(width, height)
  const data = image.data
  const southY = mercY(extent[1]!)
  const northY = mercY(extent[3]!)

  // 按 2×2 采样地形阴影并插值填充，兼顾高分辨率山脊纹理与首屏毫秒级速度
  const step = 2
  for (let y = 0; y < height; y += step) {
    for (let x = 0; x < width; x += step) {
      const [lon, lat] = pixelToLonLat(x + 1, y + 1, extent, southY, northY)
      const inCity = pointInRing(lon, lat, hangzhouBoundaryLonLat)
      const h0 = spatialTexture(lon, lat)
      const hx = spatialTexture(lon + 0.008, lat + 0.006)
      const slope = (h0 - hx) * 26

      // 西部山区起伏显著，东北部平原开阔
      const westMountain = Math.min(1, Math.max(0.18, (120.28 - lon) / 1.45))
      const ridgeContour = Math.abs(Math.sin(h0 * 9.5 + lon * 14)) < 0.065 ? 3.5 : 0
      const shade = (slope + h0 * 5.5 + ridgeContour) * westMountain

      const baseR = inCity ? 18 : 12
      const baseG = inCity ? 23 : 15
      const baseB = inCity ? 29 : 19

      let r = Math.max(8, Math.min(46, Math.round(baseR + shade)))
      let g = Math.max(11, Math.min(54, Math.round(baseG + shade * 1.05)))
      let b = Math.max(15, Math.min(64, Math.round(baseB + shade * 1.12)))

      // 水域暗色冷调衬底
      if (inCity) {
        const dRiver = distanceToPolyline(lon, lat, qiantangRiverLonLat)
        if (dRiver < 0.012 || pointInRing(lon, lat, qiandaoLakeLonLat) || pointInRing(lon, lat, westLakeLonLat)) {
          r = 13
          g = 24
          b = 35
        }
      }

      for (let dy = 0; dy < step && y + dy < height; dy++) {
        for (let dx = 0; dx < step && x + dx < width; dx++) {
          const idx = ((y + dy) * width + (x + dx)) * 4
          data[idx] = r
          data[idx + 1] = g
          data[idx + 2] = b
          data[idx + 3] = 255
        }
      }
    }
  }

  ctx.putImageData(image, 0, 0)
  return ctx.canvas.toDataURL()
}

function tileCoordToLonLat(z: number, x: number, y: number, px: number, py: number): [number, number] {
  const n = 2 ** z
  const lon = ((x + px / 256) / n) * 360 - 180
  const lat = (Math.atan(Math.sinh(Math.PI * (1 - 2 * ((y + py / 256) / n)))) * 180) / Math.PI
  return [lon, lat]
}

/** 覆盖全中国及全球范围的无缝程序化暗夜地形瓦片生成器（256×256） */
export function drawOfflineTerrainTile(z: number, x: number, y: number): HTMLCanvasElement {
  const canvas = document.createElement('canvas')
  canvas.width = 256
  canvas.height = 256
  const ctx = canvas.getContext('2d')!
  const image = ctx.createImageData(256, 256)
  const data = image.data

  const [westLon, northLat] = tileCoordToLonLat(z, x, y, 0, 0)
  const [eastLon, southLat] = tileCoordToLonLat(z, x, y, 256, 256)
  const intersectsHangzhou =
    eastLon >= 118.2 && westLon <= 120.9 && northLat >= 29.1 && southLat <= 30.7
  const step = intersectsHangzhou && z >= 8 ? 2 : 4

  for (let py = 0; py < 256; py += step) {
    for (let px = 0; px < 256; px += step) {
      const [lon, lat] = tileCoordToLonLat(z, x, y, px + step / 2, py + step / 2)

      // 宏观中国及欧亚大陆地势起伏（青藏/西部山脉向东部沿海阶梯过渡），全经纬度连续无瓦片接缝
      const macro =
        Math.sin(lon * 0.14 + Math.cos(lat * 0.19)) * Math.cos(lat * 0.21 - Math.sin(lon * 0.11)) * 0.65 +
        Math.sin(lon * 0.45 - lat * 0.38) * 0.35
      const meso = spatialTexture(lon, lat)
      const dxSample = z >= 8 ? 0.008 : 0.08
      const slope = (spatialTexture(lon, lat) - spatialTexture(lon + dxSample, lat + dxSample * 0.75)) * (z >= 8 ? 22 : 10)

      // 中国大陆主体区域边界柔和权重与西部阶梯山势增强
      const inChinaBox = lon >= 73.0 && lon <= 135.5 && lat >= 18.0 && lat <= 54.0
      const westRelief = inChinaBox ? Math.min(1.15, Math.max(0.28, (122 - lon) / 36 + 0.28)) : 0.24
      const ridgeContour = Math.abs(Math.sin((macro * 2.2 + meso * 0.45) * Math.PI)) < 0.07 ? 2.8 : 0

      let baseR = inChinaBox ? 14 : 10
      let baseG = inChinaBox ? 18 : 13
      let baseB = inChinaBox ? 24 : 18
      let shade = (slope * 0.65 + macro * 5.2 + meso * 2.6 + ridgeContour) * westRelief

      if (intersectsHangzhou) {
        const inCity = pointInRing(lon, lat, hangzhouBoundaryLonLat)
        if (inCity) {
          baseR = 19
          baseG = 24
          baseB = 31
        }
      }

      const r = Math.max(8, Math.min(44, Math.round(baseR + shade)))
      const g = Math.max(11, Math.min(52, Math.round(baseG + shade * 1.05)))
      const b = Math.max(15, Math.min(62, Math.round(baseB + shade * 1.12)))

      for (let dy = 0; dy < step; dy++) {
        for (let dx = 0; dx < step; dx++) {
          const idx = ((py + dy) * 256 + (px + dx)) * 4
          data[idx] = r
          data[idx + 1] = g
          data[idx + 2] = b
          data[idx + 3] = 255
        }
      }
    }
  }

  ctx.putImageData(image, 0, 0)
  return canvas
}

/** 演示专题栅格：基于 ImageData 高分辨直接绘制（step=2 ≈ 500m VIIRS 分辨率），与点查和目录固定断点完全一致 */
export function drawTheme(layer: LayerId, value: string, extent: Extent): string {
  const ctx = makeCanvas()
  const legend = demoCatalog.legends[layer]
  if (!legend) return ctx.canvas.toDataURL()

  const pair = layer === 'night-lights' ? `2015-${value}` : value
  const southY = mercY(extent[1]!)
  const northY = mercY(extent[3]!)

  const palette = legend.items
    .filter((item): item is typeof item & { color: string } => Boolean(item.color))
    .map((item) => ({ ...item, rgb: hexToRgb(item.color) }))

  const overlapHigh = hexToRgb('#E78E46')
  const overlapLow = hexToRgb('#BCA3DA')

  const image = ctx.createImageData(width, height)
  const data = image.data
  const step = 2

  for (let y = 0; y < height; y += step) {
    const [, lat] = pixelToLonLat(0, y + step / 2, extent, southY, northY)
    for (let x = 0; x < width; x += step) {
      const lon = extent[0]! + ((x + step / 2) / width) * (extent[2]! - extent[0]!)
      const cell = queryMockAnalysisCell(lon, lat, pair)
      if (!cell) continue

      let rgb: [number, number, number] | undefined
      let alpha = 216

      if (layer === 'night-lights') {
        const amount = cell.nightLight?.toRadiance
        if (amount == null) continue
        const match = palette.find((item) => (item.min == null || amount >= item.min) && (item.max == null || amount < item.max))
        if (match) {
          rgb = match.rgb
          // 在同一图例分级色相内按辐射强度微调不透明度，既严格遵守分级色标又保留遥感层次感
          alpha = amount < 2 ? Math.round(115 + (amount / 2) * 55) : amount < 8 ? 205 : amount < 20 ? 228 : 244
        }
      } else if (layer === 'night-light-change') {
        const change = cell.nightLight?.radianceChange
        if (change == null) continue
        const match = palette.find((item) => (item.min == null || change >= item.min) && (item.max == null || change < item.max))
        if (match) {
          rgb = match.rgb
          alpha = Math.abs(change) < 0.5 ? 58 : Math.abs(change) < 1.5 ? 196 : 234
        }
      } else if (layer === 'land-cover') {
        const dominant = [...cell.coverRatios].sort((a, b) => b.ratio - a.ratio)[0]
        const match = palette.find((item) => item.code === dominant?.code)
        if (match && dominant && (cell.ecologicalCoverRatio ?? 0) >= 0.32) {
          rgb = match.rgb
          alpha = Math.round(130 + Math.min(1, dominant.ratio) * 95)
        }
      } else if (layer === 'light-ecology-overlap') {
        const change = cell.nightLight?.radianceChange ?? 0
        if ((cell.ecologicalCoverRatio ?? 0) >= 0.6 && change >= 0.5) {
          rgb = change >= 1.5 ? overlapHigh : overlapLow
          alpha = change >= 1.5 ? 236 : 206
        }
      }

      if (!rgb) continue

      for (let dy = 0; dy < step && y + dy < height; dy++) {
        for (let dx = 0; dx < step && x + dx < width; dx++) {
          const idx = ((y + dy) * width + (x + dx)) * 4
          data[idx] = rgb[0]
          data[idx + 1] = rgb[1]
          data[idx + 2] = rgb[2]
          data[idx + 3] = alpha
        }
      }
    }
  }

  ctx.putImageData(image, 0, 0)
  return ctx.canvas.toDataURL()
}
