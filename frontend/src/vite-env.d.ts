/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_TIANDITU_TK?: string
  readonly VITE_DEFAULT_BASEMAP?: string
  readonly VITE_TIANDITU_VEC_URL?: string
  readonly VITE_TIANDITU_CVA_URL?: string
  readonly VITE_TIANDITU_IMG_URL?: string
  readonly VITE_TIANDITU_CIA_URL?: string
  readonly VITE_API_BASE_URL?: string
  readonly VITE_DEV_PROXY_TARGET?: string
}

interface ImportMeta {
  readonly env: ImportMetaEnv
}
