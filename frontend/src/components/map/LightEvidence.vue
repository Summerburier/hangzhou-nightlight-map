<script setup lang="ts">
import { computed } from 'vue'
import { AccordionItem, Panel, PanelBody, PanelHeader, Sparkline, PanelRows, PanelRow } from '../ui'
import { formatReading, type Observation } from '../../api/observations'

const props = defineProps<{
  annual?: {year:number; radiance:number}[]
  monthly?: Observation[]
  failed: boolean
}>()
const years = computed(() => props.annual?.filter(point => Number.isFinite(point.radiance)) ?? [])
const months = computed(() => props.monthly?.filter(point => Number.isFinite(point.smooth)) ?? [])
const means = computed(() => {
  const groups = new Map<string,number[]>()
  for (const item of months.value) {
    const year = item.month.slice(0,4)
    const values = groups.get(year) ?? []
    values.push(item.smooth!)
    groups.set(year,values)
  }
  return Array.from(groups, ([year, values]) => ({year, mean: values.reduce((sum,value) => sum+value,0)/values.length}))
})
</script>

<template>
  <Panel v-if="years.length" class="min-w-0">
    <PanelHeader variant="line">年度夜光 · {{ years[0]?.year }}—{{ years.at(-1)?.year }}</PanelHeader>
    <PanelBody class="grid gap-2">
      <p v-if="years.some(point => point.radiance !== 0)" class="text-xs text-ink-secondary">辐亮度 · nW·cm⁻²·sr⁻¹</p>
      <template v-if="years.some(point => point.radiance !== 0)">
        <Sparkline :data="years.map(point => point.radiance)" tone="info" class="h-14" label="年度辐亮度" />
        <PanelRows class="readings">
          <PanelRow v-for="point in years" :key="point.year" :label="String(point.year)">
            {{ formatReading(point.radiance) }}
          </PanelRow>
        </PanelRows>
      </template>
      <p v-else class="text-sm text-ink-secondary">年度产品各期均为 0，可能来自背景掩膜，不代表没有灯光。</p>
    </PanelBody>
  </Panel>
  <Panel v-if="months.length" class="min-w-0 overflow-hidden">
    <PanelHeader variant="line">月度重建 · {{ months.length }} 期</PanelHeader>
    <PanelBody class="grid min-w-0 gap-3">
      <Sparkline :data="months.map(item => item.smooth!)" class="h-14" label="月度重建辐亮度" />
      <p class="text-xs text-ink-secondary">各年重建月均值 · nW·cm⁻²·sr⁻¹</p>
      <PanelRows class="px-0!">
        <PanelRow v-for="item in means" :key="item.year" :label="item.year">
          {{ formatReading(item.mean) }}
        </PanelRow>
      </PanelRows>
      <AccordionItem title="逐月观测与质量控制" class="min-w-0">
        <div class="atlas-scroll max-h-80 min-w-0 overflow-x-hidden overflow-y-auto tabular-nums"
          role="region" aria-label="逐月辐亮度" tabindex="0">
          <section v-for="item in months" :key="item.month" class="border-b border-line py-3 first:pt-0 last:border-0">
            <div class="flex flex-wrap items-baseline justify-between gap-x-2 gap-y-1">
              <h4 class="font-tech text-base font-bold text-ink">{{ item.month }}</h4>
              <span class="text-xs text-ink-secondary">观测次数 {{ item.observations ?? '—' }}</span>
            </div>
            <PanelRows class="monthly-readings">
              <PanelRow label="原始">{{ formatReading(item.raw) }}</PanelRow>
              <PanelRow label="质控">{{ formatReading(item.qc) }}</PanelRow>
              <PanelRow label="重建">{{ formatReading(item.smooth) }}</PanelRow>
            </PanelRows>
          </section>
        </div>
      </AccordionItem>
    </PanelBody>
  </Panel>
  <p v-if="failed" class="text-xs text-ink-secondary">月度资料读取失败，请重新选择位置。</p>
</template>

<style scoped>
.monthly-readings {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.5rem;
  padding: 0;
  margin-top: 0.5rem;
}
.monthly-readings :deep(> div) {
  flex-direction: column;
  gap: 0.125rem;
  padding: 0;
  border: 0;
}
.monthly-readings :deep(dt),
.monthly-readings :deep(dd) {
  font-size: 13px;
  white-space: nowrap;
  text-align: left;
}
.readings {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 8rem), 1fr));
  column-gap: 1.25rem;
  padding-inline: 0;
}
.readings :deep(dd) {
  overflow-wrap: anywhere;
}
</style>
