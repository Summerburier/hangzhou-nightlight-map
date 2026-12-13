import { resolveAssetUrl } from '../config/env'
import type {
  AnalysisCellResponse,
  CandidateDetail,
  MapCatalog,
  RegionalStatistics,
} from '../types/map'

async function getJson<T>(url: string, signal: AbortSignal): Promise<T> {
  const response = await fetch(resolveAssetUrl(url), { signal, headers: { Accept: 'application/json' } })
  if (!response.ok || !response.headers.get('content-type')?.includes('application/json')) {
    throw new Error(`无法读取地图数据（HTTP ${response.status}）`)
  }
  return response.json() as Promise<T>
}

export async function getCatalog(signal: AbortSignal) {
  const data = await getJson<MapCatalog>('/api/v1/catalog', signal)
  data.frames = await getJson<MapCatalog['frames']>(`/data/${data.version}/frames.json`, signal)
  return data
}

export function getCandidate(id: string, version: string, signal: AbortSignal) {
  const query = new URLSearchParams({ version })
  return getJson<CandidateDetail>(`/api/v1/candidates/${encodeURIComponent(id)}?${query}`, signal)
}

export function getStatistics(version: string, pair: string, regionId: string, signal: AbortSignal) {
  const query = new URLSearchParams({ version, pair, regionId })
  return getJson<RegionalStatistics>(`/api/v1/statistics?${query}`, signal)
}

export function getAnalysisCell(
  version: string,
  lon: number,
  lat: number,
  pair: string | undefined,
  signal: AbortSignal,
) {
  const query = new URLSearchParams({
    version,
    lon: lon.toFixed(5),
    lat: lat.toFixed(5),
  })
  if (pair) query.set('pair', pair)
  return getJson<AnalysisCellResponse>(`/api/v1/analysis-cells?${query}`, signal)
}
