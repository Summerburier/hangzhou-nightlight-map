import type { BasemapId } from '../types/map'

const VALID_BASEMAPS: readonly BasemapId[] = ['tianditu', 'tianditu-img', 'offline']

const DEFAULT_TDT_VEC =
  'https://t{0-7}.tianditu.gov.cn/vec_w/wmts?SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER=vec&STYLE=default&TILEMATRIXSET=w&FORMAT=tiles&TILEMATRIX={z}&TILEROW={y}&TILECOL={x}&tk={tk}'
const DEFAULT_TDT_CVA =
  'https://t{0-7}.tianditu.gov.cn/cva_w/wmts?SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER=cva&STYLE=default&TILEMATRIXSET=w&FORMAT=tiles&TILEMATRIX={z}&TILEROW={y}&TILECOL={x}&tk={tk}'
const DEFAULT_TDT_IMG =
  'https://t{0-7}.tianditu.gov.cn/img_w/wmts?SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER=img&STYLE=default&TILEMATRIXSET=w&FORMAT=tiles&TILEMATRIX={z}&TILEROW={y}&TILECOL={x}&tk={tk}'
const DEFAULT_TDT_CIA =
  'https://t{0-7}.tianditu.gov.cn/cia_w/wmts?SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER=cia&STYLE=default&TILEMATRIXSET=w&FORMAT=tiles&TILEMATRIX={z}&TILEROW={y}&TILECOL={x}&tk={tk}'

function parseDefaultBasemap(raw: string | undefined): BasemapId {
  const normalized = (raw ?? '').trim() as BasemapId
  return VALID_BASEMAPS.includes(normalized) ? normalized : 'tianditu'
}

function buildTiandituUrl(envValue: string | undefined, fallback: string, token: string): string {
  const raw = (envValue ?? '').trim() || fallback
  return raw.includes('{tk}') ? raw.replace(/\{tk\}/g, encodeURIComponent(token)) : raw
}

const tiandituToken = (import.meta.env.VITE_TIANDITU_TK ?? '').trim()
const apiBaseUrl = (import.meta.env.VITE_API_BASE_URL ?? '').trim().replace(/\/+$/, '')

export const appEnv = {
  tiandituToken,
  hasTiandituToken: Boolean(tiandituToken),
  defaultBasemap: parseDefaultBasemap(import.meta.env.VITE_DEFAULT_BASEMAP),
  apiBaseUrl,
  tianditu: {
    vecUrl: buildTiandituUrl(import.meta.env.VITE_TIANDITU_VEC_URL, DEFAULT_TDT_VEC, tiandituToken),
    cvaUrl: buildTiandituUrl(import.meta.env.VITE_TIANDITU_CVA_URL, DEFAULT_TDT_CVA, tiandituToken),
    imgUrl: buildTiandituUrl(import.meta.env.VITE_TIANDITU_IMG_URL, DEFAULT_TDT_IMG, tiandituToken),
    ciaUrl: buildTiandituUrl(import.meta.env.VITE_TIANDITU_CIA_URL, DEFAULT_TDT_CIA, tiandituToken),
  },
} as const

export function resolveAssetUrl(path: string): string {
  if (/^(https?:|data:|blob:)/i.test(path)) return path
  if (appEnv.apiBaseUrl && path.startsWith('/')) {
    return `${appEnv.apiBaseUrl}${path}`
  }
  return path
}
