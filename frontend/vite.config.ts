import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { defineConfig, loadEnv } from 'vite'

export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, process.cwd(), '')
  const proxyTarget = (env.VITE_DEV_PROXY_TARGET || 'http://127.0.0.1:3000').trim()

  return {
    plugins: [vue(), tailwindcss()],
    server: {
      proxy: {
        // 保留前缀同源转发至 Axum 后端，支持通过 VITE_DEV_PROXY_TARGET 动态切换后端地址。
        '/api': proxyTarget,
        '/tiles': proxyTarget,
        '/data': proxyTarget,
      },
    },
    build: {
      rolldownOptions: {
        output: {
          codeSplitting: {
            groups: [
              { name: 'openlayers', test: /[\\/]node_modules[\\/]ol[\\/]/ },
              { name: 'ui-vendor', test: /[\\/]node_modules[\\/](vue|@vue|reka-ui)[\\/]/ },
            ],
          },
        },
      },
    },
  }
})
