<script setup lang="ts">
import { Button, EndfieldSplashScreen } from './components/ui'
import DataManager from './views/DataManager.vue'
import MapWorkbench from './views/MapWorkbench.vue'
import { resolveAssetUrl } from './config/env'
import { computed, shallowRef, ref } from 'vue'
import { getCatalog } from './api/map'
import type { MapCatalog } from './types/map'

const managing = location.pathname === '/manage'
const catalog = shallowRef<MapCatalog>()
const failed = ref(false)
const animated = !managing && !matchMedia('(prefers-reduced-motion: reduce)').matches
const opening = ref(animated)
if (animated) window.setTimeout(() => { opening.value = false }, 650)
const nightImage = computed(() => {
  const layer = catalog.value?.layers.find(item => item.id === 'night-lights')
  return layer && catalog.value ? resolveAssetUrl(layer.url.replace('{year}',String(catalog.value.years.at(-1)))) : ''
})
async function load() {
  failed.value = false
  try {
    const data = await getCatalog(AbortSignal.timeout(10000))
    if (!data.pairs.some(pair => pair.id === data.defaultPair)) throw Error('Invalid catalog')
    catalog.value = data
  } catch {
    failed.value = true
  }
}
if (!managing) void load()
</script>

<template>
  <EndfieldSplashScreen v-if="animated && !failed" :open="opening || !catalog" label="正在加载专题地图" :status="catalog ? '地图就绪' : '读取图层'">
    <template #backdrop>
      <div class="atlas-splash-background">
        <img v-if="nightImage" :src="nightImage" alt="" />
      </div>
    </template>
    <template #logo>
      <h1 class="atlas-splash-mark">寻找城市<br />最后的黑夜</h1>
    </template>
    <template #tagline>杭州市夜间灯光时空演变与生态空间关注区识别</template>
    <template #decor><span class="font-tech text-signal">2013 — 2024</span></template>
  </EndfieldSplashScreen>
  <DataManager v-if="managing" />
  <MapWorkbench v-else-if="catalog" :published="catalog" />
  <main v-else class="grid min-h-screen place-items-center">
    <Button v-if="failed" variant="action" @click="load">地图目录不可用，请检查后端和 MySQL。点击重试</Button>
    <span v-else-if="!animated">正在读取地图目录…</span>
  </main>
</template>
