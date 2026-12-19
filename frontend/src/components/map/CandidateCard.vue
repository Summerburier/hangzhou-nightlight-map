<script setup lang="ts">
import {computed, ref, watch} from 'vue'
import {candidateEvidence, formatReading, type Evidence} from '../../api/observations'
import LightEvidence from './LightEvidence.vue'
import {Close, Crosshair} from './icons'
import {AccordionItem} from '../ui'
import type { Candidate, CandidateDetail } from '../../types/map'
import Button from '../ui/controls/Button.vue'
import IconButton from '../ui/controls/IconButton.vue'
import Panel from '../ui/display/Panel.vue'
import PanelHeader from '../ui/display/PanelHeader.vue'
import PanelRow from '../ui/display/PanelRow.vue'
import PanelRows from '../ui/display/PanelRows.vue'
import Stat from '../ui/display/Stat.vue'
import Tag from '../ui/display/Tag.vue'
import Alert from '../ui/feedback/Alert.vue'
import Spinner from '../ui/feedback/Spinner.vue'
import BracketTitle from '../ui/graphics/BracketTitle.vue'
import Tooltip from '../ui/overlays/Tooltip.vue'

const props = defineProps<{ version:string; candidate: Candidate; detail?: CandidateDetail; loading: boolean; failed: boolean }>()
const emit = defineEmits<{ close: []; retry: []; locate: [id: string] }>()

const evidence = ref<Evidence>()
const monthError = ref(false)
const landNames: Record<string,string> = {tree:'林地', shrub:'灌木', grass:'草地', cropland:'农田', built_up:'建成区',bare:'裸地',water:'水体',wetland:'湿地'}
const composition = computed(() => Object.entries(evidence.value?.worldcover_1km_composition ?? {})
  .filter(([key,value]) => landNames[key] && value > 0).sort((first,second) => second[1]-first[1]))
watch(() => props.candidate.id, async (id, _, cleanup) => {
  evidence.value = undefined
  monthError.value = false
  const controller = new AbortController()
  cleanup(() => controller.abort())
  try {
    const result = await candidateEvidence(props.version,id,controller.signal)
    if (!controller.signal.aborted) evidence.value = result
  } catch { if (!controller.signal.aborted) monthError.value = true }
}, {immediate:true})
</script>

<template>
  <article class="grid min-w-0 gap-3 animate-fade-in" aria-labelledby="candidate-evidence-title">
    <div class="flex min-w-0 items-start justify-between gap-2">
      <div class="min-w-0 flex-1">
        <p class="truncate font-tech text-[13px] tracking-label text-accent-ink uppercase">
          观测记录　{{ candidate.pair }}
        </p>
        <BracketTitle id="candidate-evidence-title" :level="3" tabindex="-1" class="mt-1 block text-[19px] leading-snug break-words">
          {{ candidate.name }}
        </BracketTitle>
      </div>

      <!-- 右上角紧凑图标操作组：定位与返回均以小尺寸 SVG 图标呈现，悬浮展示功能说明 -->
      <div class="flex shrink-0 items-center gap-1.5 pt-0.5">
        <Tooltip label="定位至候选区范围" side="bottom">
          <IconButton variant="control" size="sm" label="定位至候选区范围" @click="emit('locate', candidate.id)">
            <Crosshair class="size-5" />
          </IconButton>
        </Tooltip>
        <Tooltip label="返回候选区列表" side="bottom">
          <IconButton variant="control" size="sm" label="返回候选区列表" @click="emit('close')">
            <Close class="size-5" />
          </IconButton>
        </Tooltip>
      </div>
    </div>

    <div class="flex min-w-0 flex-wrap items-center gap-1.5">
      <Tag v-if="candidate.regionName" variant="outline" size="sm">{{ candidate.regionName }}</Tag>
      <Tag variant="muted" size="sm" numeric>{{ candidate.id }}</Tag>
    </div>

    <p v-if="evidence" class="text-sm text-ink">{{ evidence.eco_type }} · {{ evidence.paradigm }}</p>
    <AccordionItem v-if="candidate.summary" title="候选区说明">{{ candidate.summary }}</AccordionItem>

    <div v-if="loading" class="flex items-center gap-2 border border-line bg-surface-raised p-4 text-sm text-ink-secondary" role="status">
      <Spinner /> <span>正在读取候选区数据详情…</span>
    </div>

    <Alert v-else-if="failed" tone="danger" title="数据详情读取失败">
      <div class="mt-1 flex items-center gap-2">
        <span>无法从服务端读取该候选区指标</span>
        <Button variant="light" size="sm" @click="emit('retry')">重试</Button>
      </div>
    </Alert>

    <template v-else-if="detail">
      <div class="grid min-w-0 grid-cols-2 gap-2">
        <Stat v-if="detail.metrics.ecologicalCoverRatio != null" label="1 km 生态占比" :value="formatReading(detail.metrics.ecologicalCoverRatio * 100)" unit="%" size="sm" />
        <Stat v-if="detail.areaKm2 > 0" label="缓冲区面积" :value="detail.areaKm2" unit="km²" size="sm" />
        <Stat v-if="detail.metrics.radianceChange != null && (detail.metrics.fromRadiance || detail.metrics.toRadiance)" label="中心像元净变化" :value="formatReading(detail.metrics.radianceChange)" size="sm" :description="candidate.pair" />
        <Stat v-if="detail.metrics.surroundingRadianceChange != null && (detail.metrics.surroundingRadianceChange !== 0 || detail.metrics.fromRadiance || detail.metrics.toRadiance)" label="3×3 邻域均值变化" :value="formatReading(detail.metrics.surroundingRadianceChange)" size="sm" :description="candidate.pair" />
      </div>
      <LightEvidence :annual="detail.radianceSeries" :monthly="evidence?.monthly_series" :failed="monthError" />
      <Panel v-if="composition.length">
        <PanelHeader variant="line">1 km 地类构成 · {{ detail.landCoverYear }}</PanelHeader>
        <PanelRows>
          <PanelRow v-for="[key,value] in composition" :key="key" :label="landNames[key]!">{{ formatReading(value) }}%</PanelRow>
        </PanelRows>
      </Panel>
      <PanelRows v-if="evidence?.layer04_class_label">
        <PanelRow label="生态分区">{{ evidence.layer04_class_label }}</PanelRow>
        <PanelRow v-if="evidence.layer04_patch_pixels" label="连通斑块">{{ evidence.layer04_patch_pixels.toLocaleString() }} 像元</PanelRow>
      </PanelRows>
      <AccordionItem v-if="evidence?.field_guide" title="现场核查建议">{{ evidence.field_guide }}</AccordionItem>
    </template>
  </article>
</template>
