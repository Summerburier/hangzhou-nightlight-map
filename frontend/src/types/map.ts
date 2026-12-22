export type MapMode = 'change' | 'compare' | 'annual'
export type BasemapId = 'tianditu' | 'tianditu-img' | 'offline'
export type ThematicStackId = `ref:${string}` | 'candidate-zones' | 'primary-light' | 'light-ecology-overlap' | 'land-cover'
export type LayerId =
  | 'night-lights'
  | 'night-light-change'
  | 'land-cover'
  | 'light-ecology-overlap'
  | 'candidate-zones'

export interface YearPair {
  id: string
  fromYear: number
  toYear: number
}

export interface LegendItem {
  label: string
  color: string | null
  min?: number | null
  max?: number | null
  code?: number
}

export interface Legend {
  unit: string | null
  items: LegendItem[]
}

export interface AnalysisConfig {
  radianceUnit: string
  ecologicalClassCodes: number[]
  brighteningThreshold: number
  methodSummary: string
}

export interface RegionOption {
  id: string
  name: string
  center?: [number, number]
  zoom?: number
}

export interface MapLayer {
  id: LayerId
  name: string
  kind: 'xyz' | 'geojson' | 'image'
  assetKey: 'year' | 'pair' | null
  url: string
  minZoom?: number
  maxZoom?: number
  legendId: string
  sourceIds: string[]
}

export interface MonthlyFrame {
  group: 'monthly' | 'difference'
  filename: string
  label: string
  extent: [number, number, number, number]
  stats: Record<string, string>
}

export interface MapCatalog {
  frames?: MonthlyFrame[]
  version: string
  updatedAt?: string
  extent: [number, number, number, number]
  years: number[]
  pairs: YearPair[]
  defaultPair: string
  landCoverYear: number
  analysis?: AnalysisConfig
  regions?: RegionOption[]
  legends: Record<string, Legend>
  layers: MapLayer[]
  sources: Record<string, { name: string; product: string; url: string }>
}

export interface Candidate {
  id: string
  name: string
  pair: string
  regionId?: string
  regionName?: string
  summary?: string
}

export interface CandidateDetail extends Candidate {
  areaKm2: number
  landCoverYear: number
  metrics: {
    fromRadiance: number | null
    toRadiance: number | null
    radianceChange: number | null
    ecologicalCoverRatio: number | null
    surroundingRadianceChange: number | null
  }
  selectionCriteria: { metric: string; operator: string; threshold: number; label: string }[]
  sourceIds: string[]
  radianceSeries?: { year: number; radiance: number }[]
}

export interface RegionalStatistics {
  version: string
  pair: string
  regionId: string
  validAreaKm2: number
  meanRadianceChange: number | null
  brightenedEcologicalAreaKm2: number
  candidateCount: number
}

export interface AnalysisCell {
  id: string
  landCoverYear: number
  coverRatios: { code: number; ratio: number }[]
  ecologicalCoverRatio: number | null
  nightLight: {
    pair: string
    fromRadiance: number | null
    toRadiance: number | null
    radianceChange: number | null
  } | null
  radianceSeries?: { year: number; radiance: number }[]
}

export interface AnalysisCellResponse {
  item: AnalysisCell | null
}
