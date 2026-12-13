import { resolveAssetUrl } from '../config/env'

export type Reading = number | null
export interface Observation {
  month: string
  raw: Reading
  qc: Reading
  smooth: Reading
  observations: Reading
  quality_flag: Reading
}
export interface Evidence {
  id: string
  eco_type: string
  paradigm: string
  field_guide: string
  layer04_class_label: string
  layer04_patch_pixels: number
  worldcover_1km_composition: Record<string, number>
  monthly_series: Observation[]
}
interface Grid {
  dates: string[]
  bounds: [number,number,number,number]
  width: number
  height: number
}

async function read<T>(version: string, name: string, signal: AbortSignal): Promise<T> {
  const response = await fetch(resolveAssetUrl(`/data/${version}/${name}`), {signal})
  if (!response.ok) throw Error('读取观测资料失败')
  return response.json()
}

export async function candidateEvidence(version: string, id: string, signal: AbortSignal) {
  const collection = await read<{features:{properties: Evidence}[]}>(version, 'inspection_candidates_20261203.geojson', signal)
  return collection.features.find(feature => feature.properties.id === id)?.properties
}

export async function cellMonths(version: string, [lon,lat]: [number,number], signal: AbortSignal): Promise<Observation[]> {
  const grid = await read<Grid>(version, 'grid.json', signal)
  const [west,south,east,north] = grid.bounds
  const row = Math.floor((north-lat) * grid.height / (north-south))
  const col = Math.floor((lon-west) * grid.width / (east-west))
  if (row < 0 || row >= grid.height || col < 0 || col >= grid.width) return []
  const data = await read<Record<number,[Reading,Reading,Reading,Reading,Reading][]>>(version, `grid-${row}.json`, signal)
  return (data[col] ?? []).map(([raw,qc,smooth,observations,quality_flag],index) =>
    ({month:grid.dates[index]!,raw,qc,smooth,observations,quality_flag}))
}

export function formatReading(value: number | null | undefined) {
  if (value == null || !Number.isFinite(value)) return '—'
  if (value === 0) return '0'
  if (Math.abs(value) < 0.0001) return value.toExponential(1)
  return value.toFixed(Math.abs(value) < 0.1 ? 4 : 2)
}
