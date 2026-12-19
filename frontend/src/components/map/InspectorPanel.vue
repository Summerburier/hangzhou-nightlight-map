<script setup lang="ts">
import { computed } from 'vue'
import type { AnalysisCell, Candidate, CandidateDetail } from '../../types/map'
import Button from '../ui/controls/Button.vue'
import Tag from '../ui/display/Tag.vue'
import Alert from '../ui/feedback/Alert.vue'
import EmptyState from '../ui/feedback/EmptyState.vue'
import Spinner from '../ui/feedback/Spinner.vue'
import CornerBrackets from '../ui/graphics/CornerBrackets.vue'
import Tab from '../ui/navigation/Tab.vue'
import TabList from '../ui/navigation/TabList.vue'
import TabPanel from '../ui/navigation/TabPanel.vue'
import Tabs from '../ui/navigation/Tabs.vue'
import CandidateCard from './CandidateCard.vue'
import CellInspector from './CellInspector.vue'

const props = defineProps<{
  version: string
  tab: 'candidates' | 'cell'
  candidates: Candidate[]
  candidateStatus: 'idle' | 'loading' | 'ready' | 'error'
  candidateVisible: boolean
  periodAvailable: boolean
  selected?: Candidate
  hoveredId: string | null
  detail?: CandidateDetail
  detailLoading: boolean
  detailFailed: boolean
  cellCoord: [number, number] | null
  cellData: AnalysisCell | null
  cellLoading: boolean
  cellFailed: boolean
}>()

const emit = defineEmits<{
  'update:tab': [value: 'candidates' | 'cell']
  selectCandidate: [candidate: Candidate, locate: boolean]
  hoverCandidate: [id: string | null]
  clearCandidate: []
  locateCandidate: [id: string]
  retryCandidates: []
  retryDetail: []
  enableCandidates: []
  retryCell: []
  clearCell: []
}>()

const activeTab = computed({
  get: () => props.tab,
  set: (v: string | number) => {
    if (v === 'candidates' || v === 'cell') emit('update:tab', v)
  },
})
</script>

<template>
  <Tabs v-model="activeTab" variant="block" size="sm" label="空间数据查询" class="w-full min-w-0">
    <TabList label="空间数据查询" class="grid! w-full grid-cols-2 overflow-x-hidden!">
      <Tab value="candidates" class="w-full min-w-0">
        候选区 <span class="ml-1 font-tech text-xs tabular-nums">({{ candidates.length }})</span>
      </Tab>
      <Tab value="cell" class="w-full min-w-0">单元点查</Tab>
    </TabList>

    <TabPanel value="candidates" class="min-w-0">
      <!-- 选中候选区后直接展示数据详情卡，无需额外 Tab 切换 -->
      <CandidateCard :version="version"
        v-if="selected"
        :candidate="selected"
        :detail="detail"
        :loading="detailLoading"
        :failed="detailFailed"
        @close="emit('clearCandidate')"
        @retry="emit('retryDetail')"
        @locate="emit('locateCandidate', $event)"
      />

      <div v-else-if="!candidateVisible" class="grid gap-3">
        <EmptyState
          title="候选区图层未开启"
          :description="periodAvailable ? '开启「重点候选区」后，可在地图和列表中查看候选区范围与数据详情。' : '当前对比期尚未发布候选区数据。'"
        >
          <Button v-if="periodAvailable" variant="action" size="sm" class="mt-2" @click="emit('enableCandidates')">
            开启候选区图层
          </Button>
        </EmptyState>
      </div>

      <div v-else-if="candidateStatus === 'loading'" class="flex items-center gap-2 p-4 text-sm text-ink-secondary" role="status">
        <Spinner /> <span>正在读取候选区 GeoJSON…</span>
      </div>

      <Alert v-else-if="candidateStatus === 'error'" tone="danger" title="候选区列表加载失败">
        <Button variant="light" size="sm" class="mt-1.5" @click="emit('retryCandidates')">重试</Button>
      </Alert>

      <EmptyState
        v-else-if="!candidates.length"
        title="当前对比期无候选区"
        description="尝试切换对比期（如 2013 年与 2024 年）查看已筛选的重点生态关注区。"
      />

      <div v-else class="grid min-w-0 gap-2.5">
        <div class="flex min-w-0 items-center justify-between gap-2 text-xs text-ink-secondary">
          <span class="truncate">点按条目查看数据详情</span>
          <span class="shrink-0 font-tech tabular-nums">{{ candidates.length }} 处</span>
        </div>

        <ul class="grid min-w-0 list-none gap-2 p-0">
          <li v-for="item in candidates" :key="item.id" class="min-w-0">
            <CornerBrackets :visible="hoveredId === item.id" size="sm" class="min-w-0 [--bracket-color:var(--ef-action)] [--bracket-offset:0px]">
              <Button size="sm" multiline
                class="grid! w-full min-w-0 grid-cols-1 border border-line bg-surface-raised! text-left hover:bg-surface-muted!"
                :class="{ 'border-line-strong': hoveredId === item.id }"
                @mouseenter="emit('hoverCandidate', item.id)"
                @mouseleave="emit('hoverCandidate', null)"
                @click="emit('selectCandidate', item, true)"
              >
                <div class="flex min-w-0 flex-wrap items-start justify-between gap-2">
                  <strong class="min-w-0 flex-1 basis-32 break-words text-base font-semibold leading-snug text-ink">{{ item.name }}</strong>
                  <Tag v-if="item.regionName" variant="outline" size="sm" class="shrink-0">{{ item.regionName }}</Tag>
                </div>
                <p v-if="item.summary" class="line-clamp-2 min-w-0 text-xs leading-relaxed text-ink-secondary break-words">
                  {{ item.summary }}
                </p>
                <div class="flex min-w-0 items-center justify-between gap-2 pt-0.5 font-tech text-xs text-ink-tertiary">
                  <span class="min-w-0 truncate">{{ item.id }}</span>
                  <span class="shrink-0 text-accent-ink group-hover:underline">查看数据详情 →</span>
                </div>
              </Button>
            </CornerBrackets>
          </li>
        </ul>
      </div>
    </TabPanel>

    <TabPanel value="cell" class="min-w-0">
      <CellInspector :version="version"
        :coord="cellCoord"
        :cell="cellData"
        :loading="cellLoading"
        :failed="cellFailed"
        @retry="emit('retryCell')"
        @clear="emit('clearCell')"
      />
    </TabPanel>
  </Tabs>
</template>
