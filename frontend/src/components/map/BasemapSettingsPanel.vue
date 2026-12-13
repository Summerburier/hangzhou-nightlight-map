<script setup lang="ts">
import { computed } from 'vue'
import { basemaps, hasTiandituToken } from '../../config/map'
import type { BasemapId } from '../../types/map'
import Button from '../ui/controls/Button.vue'
import SegmentedControl from '../ui/controls/SegmentedControl.vue'
import Switch from '../ui/controls/Switch.vue'
import Tag from '../ui/display/Tag.vue'

const props = defineProps<{
  basemap: BasemapId
  savedDefaultBasemap: BasemapId | null
  envDefaultBasemap: BasemapId
  graticuleVisible: boolean
  theme: 'dark' | 'light'
}>()

const emit = defineEmits<{
  'update:basemap': [value: BasemapId]
  setDefault: [value: BasemapId]
  resetDefault: []
  toggleGraticule: []
  resetLayers: []
}>()

const basemapItems = basemaps.map(({ id, name }) => ({ id, name }))
const activeBasemap = computed(() => basemaps.find((entry) => entry.id === props.basemap) ?? basemaps[0]!)
const effectiveDefaultBasemap = computed(() => props.savedDefaultBasemap ?? props.envDefaultBasemap)
const effectiveDefaultName = computed(
  () => basemaps.find((entry) => entry.id === effectiveDefaultBasemap.value)?.name ?? '天地图矢量',
)
const isCurrentDefault = computed(() => props.basemap === effectiveDefaultBasemap.value)
const needsTiandituKey = computed(
  () => !hasTiandituToken && (props.basemap === 'tianditu' || props.basemap === 'tianditu-img'),
)
</script>

<template>
  <section class="grid gap-5" aria-label="底图与地图设置">
    <Button href="/manage" variant="control" block>数据导入与管理</Button>
    <div class="grid gap-3">
      <div class="flex items-center justify-between gap-2">
        <h3 class="flex items-center gap-2 text-lg font-bold tracking-tight text-ink">
          <span class="h-4 w-1 bg-signal" aria-hidden="true" />
          <span>底图服务</span>
        </h3>
        <Tag variant="outline" size="sm">{{ activeBasemap.name }}</Tag>
      </div>

      <div class="grid gap-3 border border-line bg-surface-raised p-3">
        <SegmentedControl
          size="sm"
          variant="outline"
          label="选择地图底图"
          :items="basemapItems"
          :model-value="basemap"
          @update:model-value="(val) => { const found = basemaps.find((b) => b.id === val); if (found) emit('update:basemap', found.id) }"
        />
        <p class="text-xs leading-relaxed text-ink-secondary">{{ activeBasemap.description }}</p>

        <!-- 默认底图持久化操作 -->
        <div class="grid gap-2 border-t border-line pt-2.5">
          <div class="flex items-center justify-between gap-2 text-xs text-ink-secondary">
            <span>{{ savedDefaultBasemap ? '本地默认底图' : '.env 默认底图' }}</span>
            <span class="font-semibold text-ink">{{ effectiveDefaultName }}</span>
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <Button
              size="sm"
              :variant="isCurrentDefault ? 'control' : 'action'"
              :disabled="isCurrentDefault"
              @click="emit('setDefault', basemap)"
            >
              {{ isCurrentDefault ? '已是默认底图' : '设为默认底图' }}
            </Button>
            <Button
              v-if="savedDefaultBasemap"
              size="sm"
              variant="text"
              @click="emit('resetDefault')"
            >
              恢复 .env 默认
            </Button>
          </div>
        </div>

        <!-- 天地图密钥状态 -->
        <div class="grid gap-1.5 border-t border-line pt-2.5 text-xs">
          <div class="flex items-center justify-between gap-2">
            <span class="text-ink-secondary">天地图接口密钥</span>
            <Tag :variant="hasTiandituToken ? 'gain' : 'outline'" size="sm">
              {{ hasTiandituToken ? '已配置密钥' : '未配置密钥 · 回退区县底图' }}
            </Tag>
          </div>
          <p v-if="needsTiandituKey" class="border border-line-strong bg-surface-muted/70 px-2.5 py-2 leading-relaxed text-ink-secondary">
            当前未配置 <code class="font-tech text-ink">VITE_TIANDITU_TK</code>，已自动展示杭州区县底图。可在
            <code class="font-tech text-ink">frontend/.env.local</code> 填入浏览器端密钥后重启服务（
            <a
              href="https://console.tianditu.gov.cn/api/key"
              target="_blank"
              rel="noopener noreferrer"
              class="text-accent-ink underline underline-offset-2"
            >前往控制台申请</a>
            ）。
          </p>
        </div>
      </div>
    </div>

    <!-- 2. 地图辅助显示 -->
    <div class="grid gap-3 border-t border-line pt-4">
      <h3 class="flex items-center gap-2 text-lg font-bold tracking-tight text-ink">
        <span class="h-4 w-1 bg-signal" aria-hidden="true" />
        <span>辅助参照</span>
      </h3>
      <div class="flex items-center justify-between gap-3 border border-line bg-surface-raised p-3">
        <div class="min-w-0">
          <p class="text-sm font-semibold text-ink">经纬网格（始终置顶）</p>
          <p class="mt-0.5 text-xs text-ink-secondary">
            叠加在在线瓦片、区县底图及专题图层上方，自动适配{{ theme === 'light' ? '白天' : '暗黑' }}主题配色。
          </p>
        </div>
        <Switch
          :model-value="graticuleVisible"
          label="切换经纬网格"
          class="shrink-0"
          @update:model-value="emit('toggleGraticule')"
        >
          <span class="sr-only">切换经纬网格</span>
        </Switch>
      </div>
    </div>

    <!-- 3. 专题图层默认层级与透明度重置 -->
    <div class="grid gap-3 border-t border-line pt-4">
      <h3 class="flex items-center gap-2 text-lg font-bold tracking-tight text-ink">
        <span class="h-4 w-1 bg-signal" aria-hidden="true" />
        <span>专题默认配置</span>
      </h3>
      <div class="grid gap-2.5 border border-line bg-surface-raised p-3">
        <p class="text-xs leading-relaxed text-ink-secondary">
          将左侧所有专题图层的上下叠放顺序与独立默认透明度恢复为出厂推荐值（主夜光 72% · 叠置关系 75% · 生态底类 55% · 候选区 100%）。
        </p>
        <div>
          <Button size="sm" variant="control" @click="emit('resetLayers')">
            重置专题层顺序与默认透明度
          </Button>
        </div>
      </div>
    </div>
  </section>
</template>
