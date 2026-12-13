<script setup lang="ts">
import { ecologicalClassLabels } from '../../config/map'
import type { AnalysisCell } from '../../types/map'
import Button from '../ui/controls/Button.vue'
import Panel from '../ui/display/Panel.vue'
import PanelBody from '../ui/display/PanelBody.vue'
import PanelHeader from '../ui/display/PanelHeader.vue'
import PanelRow from '../ui/display/PanelRow.vue'
import PanelRows from '../ui/display/PanelRows.vue'
import {computed, ref, watch} from 'vue'
import LightEvidence from './LightEvidence.vue'
import {cellMonths, formatReading, type Observation} from '../../api/observations'
import Stat from '../ui/display/Stat.vue'
import Alert from '../ui/feedback/Alert.vue'
import EmptyState from '../ui/feedback/EmptyState.vue'
import Spinner from '../ui/feedback/Spinner.vue'

const props = defineProps<{
  version: string
  coord: [number, number] | null
  cell: AnalysisCell | null
  loading: boolean
  failed: boolean
}>()

const emit = defineEmits<{ retry: []; clear: [] }>()

const covers = computed(() => props.cell?.coverRatios.filter(item => item.ratio > 0).sort((first,second) => second.ratio-first.ratio) ?? [])
const months = ref<Observation[]>([])
const monthError = ref(false)
watch(() => props.coord, async (coord, _, cleanup) => {
  months.value = []
  monthError.value = false
  if (!coord) return
  const controller = new AbortController()
  cleanup(() => controller.abort())
  try {
    const result = await cellMonths(props.version,coord,controller.signal)
    if (!controller.signal.aborted) months.value = result
  } catch { if (!controller.signal.aborted) monthError.value = true }
}, {immediate:true})
</script>

<template>
  <div class="grid gap-3">
    <EmptyState
      v-if="!coord"
      title="点击地图进行空间点查"
      description="在杭州研究区内任意位置点按，可即时读取所在分析单元的生态地类构成与多期夜光读数。"
    />

    <template v-else>
      <div class="flex items-center justify-between gap-2 border-l-3 border-signal bg-surface px-3 py-2">
        <div class="min-w-0">
          <p class="font-tech text-[13px] text-ink-tertiary uppercase">单元点查</p>
          <p class="font-tech text-xs font-medium text-ink tabular-nums">
            {{ coord[0].toFixed(4) }}° E · {{ coord[1].toFixed(4) }}° N
          </p>
        </div>
        <Button variant="text" size="sm" @click="emit('clear')">清除</Button>
      </div>

      <div v-if="loading" class="flex items-center gap-2 border border-line bg-surface-raised p-4 text-sm text-ink-secondary" role="status">
        <Spinner /> <span>正在查询所在分析单元…</span>
      </div>

      <Alert v-else-if="failed" tone="danger" title="点查请求失败">
        <div class="mt-1 flex items-center gap-2">
          <span>无法读取该位置的空间单元数据</span>
          <Button variant="light" size="sm" @click="emit('retry')">重试</Button>
        </div>
      </Alert>

      <EmptyState
        v-else-if="!cell"
        title="当前范围无有效分析单元"
        description="点击位置位于杭州市研究区范围之外或无有效观测像元，请点按杭州市域内部位置。"
      />

      <template v-else>
        <div class="grid grid-cols-2 gap-2">
          <Stat
            v-if="cell.ecologicalCoverRatio != null"
            label="生态总占比"
            :value="formatReading(cell.ecologicalCoverRatio * 100)"
            unit="%"
            size="sm"
            :description="`网格 ${cell.id}`"
          />
          <Stat
            v-if="cell.nightLight?.radianceChange != null && (cell.nightLight.fromRadiance || cell.nightLight.toRadiance)"
            label="夜光净变化"
            :value="(cell.nightLight.radianceChange != null && cell.nightLight.radianceChange > 0 ? '+' : '') + formatReading(cell.nightLight.radianceChange)"
            unit="nW"
            size="sm"
            :description="cell.nightLight.pair"
          />
        </div>

        <Panel v-if="covers.length">
          <PanelHeader variant="line" :level="4">
            所在分析单元生态构成（{{ cell.landCoverYear }}）
          </PanelHeader>
          <PanelBody class="grid gap-2.5">
            <div v-if="covers.length" class="flex h-3 w-full overflow-hidden bg-surface-sunken">
              <span
                v-for="item in covers"
                :key="item.code"
                class="transition-[width] duration-(--duration-slow) ease-exit"
                :style="{
                  width: `${item.ratio * 100}%`,
                  backgroundColor: ecologicalClassLabels[item.code]?.color ?? '#8a8a8a',
                }"
                :title="`${ecologicalClassLabels[item.code]?.name ?? item.code}: ${formatReading(item.ratio * 100)}%`"
              />
            </div>
            <ul v-if="covers.length" class="grid list-none gap-1.5 p-0">
              <li v-for="item in covers" :key="item.code" class="flex items-center justify-between text-xs">
                <span class="flex items-center gap-2 text-ink">
                  <span class="size-2.5 shrink-0" :style="{ backgroundColor: ecologicalClassLabels[item.code]?.color ?? '#8a8a8a' }" />
                  {{ ecologicalClassLabels[item.code]?.name ?? `地类 ${item.code}` }}
                </span>
                <span class="font-tech font-bold text-ink tabular-nums">{{ formatReading(item.ratio * 100) }}%</span>
              </li>
            </ul>
          </PanelBody>
        </Panel>

        <PanelRows v-if="cell.nightLight && (cell.nightLight.fromRadiance || cell.nightLight.toRadiance)">
          <PanelRow v-if="cell.nightLight.fromRadiance != null" :label="cell.nightLight.pair.slice(0,4) + ' 年'">{{ formatReading(cell.nightLight.fromRadiance) }}</PanelRow>
          <PanelRow v-if="cell.nightLight.toRadiance != null" :label="cell.nightLight.pair.slice(-4) + ' 年'">{{ formatReading(cell.nightLight.toRadiance) }}</PanelRow>
        </PanelRows>
        <LightEvidence :annual="cell.radianceSeries" :monthly="months" :failed="monthError" />
      </template>
    </template>
  </div>
</template>
