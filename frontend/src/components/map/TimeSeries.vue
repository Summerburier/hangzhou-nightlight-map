<script setup lang="ts">
import { computed, ref, watch, onBeforeUnmount } from 'vue'
import { Button, IconButton, SegmentedControl, Select, Slider, Tag } from '../ui'
import { ChevronLeft, ChevronRight } from './icons'
import type { MapCatalog, MonthlyFrame } from '../../types/map'

const props = defineProps<{ catalog: MapCatalog; change: boolean; year: number; pair: string; frame?: MonthlyFrame }>()
const emit = defineEmits<{ year: [number]; pair: [string]; frame: [MonthlyFrame | undefined] }>()
const months = computed(() => props.catalog.frames?.filter(item => item.group === (props.change ? 'difference' : 'monthly')) ?? [])
function periodOf(item: MonthlyFrame) {
  const { current_year, base_year, month } = item.stats
  return current_year && base_year ? `${current_year} − ${base_year}` : (month || item.label).slice(0, 4)
}
function monthOf(item: MonthlyFrame) {
  return (item.stats.month || item.label).replace(/月$/, '').slice(-2).padStart(2, '0')
}
const periods = computed(() => [...new Set(months.value.map(periodOf))].map(value => ({ value, label: value })))
const activePeriod = computed(() => props.frame && periodOf(props.frame))
const visibleMonths = computed(() => months.value.map((item, position) => ({ item, position }))
  .filter(({ item }) => periodOf(item) === activePeriod.value))
function switchYear(period: string) {
  if (!props.frame) return
  const month = monthOf(props.frame)
  const group = months.value.filter(item => periodOf(item) === period)
  const next = group.find(item => monthOf(item) === month) ?? group[0]
  if (next) switchPeriod(next)
}
const pairs = computed(() => [...props.catalog.pairs].sort((a, b) => a.toYear - b.toYear || b.fromYear - a.fromYear))
const summaries = computed(() => props.change && !props.frame
  ? pairs.value.filter(p => p.toYear - p.fromYear > 1) : [])
const annual = computed(() => props.change
  ? pairs.value.filter(p => p.toYear - p.fromYear === 1).map(p => p.id)
  : props.catalog.years.map(String))
const labels = computed(() => props.frame ? months.value.map(item => item.label) : annual.value)
const index = computed(() => labels.value.indexOf(props.frame?.label ?? (props.change ? props.pair : String(props.year))))
const speed = ref('1500')
const speeds = [{id:'2400',name:'慢速'},{id:'1500',name:'标准'},{id:'900',name:'快速'}]
const playing = ref(false)
const dateList = ref<HTMLElement>()
watch(index, position => {
  const list = dateList.value
  const button = list?.children[position] as HTMLElement | undefined
  if (!list || !button) return
  if (button.offsetTop < list.scrollTop || button.offsetTop + button.offsetHeight > list.scrollTop + list.clientHeight)
    list.scrollTop = button.offsetTop
}, {flush:'post', immediate:true})
let timer: number | undefined

function select(position: number) {
  if (!labels.value.length) return
  const next = (position + labels.value.length) % labels.value.length
  if (props.frame) emit('frame', months.value[next])
  else if (props.change) emit('pair', labels.value[next]!)
  else emit('year', Number(labels.value[next]))
}
function selectSummary(id: string) {
  playing.value = false
  emit('pair', id)
}
function togglePlayback() {
  if (!playing.value && index.value < 0) select(0)
  playing.value = !playing.value
}
function seek(position: number) {
  playing.value = false
  select(position)
}
function switchPeriod(frame?: MonthlyFrame) {
  playing.value = false
  emit('frame', frame)
}
watch([playing, speed], () => {
  window.clearInterval(timer)
  if (playing.value) timer = window.setInterval(() => select(index.value + 1), Number(speed.value))
})
onBeforeUnmount(() => window.clearInterval(timer))
</script>

<template>
  <div class="grid min-w-0 gap-3 tabular-nums">
    <SegmentedControl v-if="months.length" label="时间尺度" size="sm"
      :items="[{id:'year',name:'年度 · ' + annual.length},{id:'month',name:(change ? '同月差值' : '月度') + ' · ' + months.length}]"
      :model-value="frame ? 'month' : 'year'" @update:model-value="value => switchPeriod(value === 'month' ? months[0] : undefined)" />
    <div class="flex items-center justify-between">
      <Tag variant="accent" numeric>{{ labels[index] ?? pair }}</Tag>
      <span v-if="index < 0" class="text-xs text-ink-secondary">跨年对比</span>
      <span v-else class="text-xs text-ink-secondary">{{ index + 1 }} / {{ labels.length }}</span>
    </div>
    <Slider v-if="labels.length > 1" label="观测时间" :min="0" :max="labels.length - 1" :model-value="Math.max(index, 0)"
      @update:model-value="value => typeof value === 'number' && seek(value)" />
    <div v-if="labels.length" class="flex items-center gap-2">
      <IconButton label="上一期" variant="control" @click="seek(Math.max(index, 0) - 1)"><ChevronLeft class="size-5" /></IconButton>
      <Button class="min-w-0 flex-1" :variant="playing ? 'control' : 'action'" @click="togglePlayback">{{ playing ? '暂停' : change && !frame ? '逐年播放' : '播放全部' }}</Button>
      <IconButton label="下一期" variant="control" @click="seek(index + 1)"><ChevronRight class="size-5" /></IconButton>
    </div>
    <SegmentedControl v-model="speed" label="播放速度" :items="speeds" size="sm" />
    <div v-for="summary in summaries" :key="summary.id" class="grid gap-1">
      <Button size="sm" block :variant="pair === summary.id ? 'action' : 'control'"
        :aria-pressed="pair === summary.id" @click="selectSummary(summary.id)">{{ summary.id }} · 跨年对比</Button>
      <small v-if="summary.id === catalog.defaultPair" class="text-xs text-ink-secondary">此时段可叠加夜光—生态关系与候选区</small>
    </div>
    <template v-if="frame">
      <div class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-3">
        <span class="text-sm text-ink-secondary">{{ change ? '对比年份' : '观测年份' }}</span>
        <Select size="sm" variant="outline" :label="change ? '对比年份' : '观测年份'" :items="periods"
          :model-value="activePeriod" @update:model-value="value => switchYear(String(value))" />
      </div>
      <div class="grid grid-cols-4 gap-1.5" role="group" :aria-label="activePeriod">
        <Button v-for="{ item, position } in visibleMonths" :key="item.filename" size="sm" grid-cell
          :aria-label="item.label" :aria-pressed="index === position"
          :variant="index === position ? 'action' : 'control'" @click="seek(position)">{{ monthOf(item) }}月</Button>
      </div>
      <div class="border-t border-line pt-2 text-xs text-ink-secondary">
        <div class="flex flex-wrap items-baseline justify-between gap-x-2">
          <span>全市{{ change ? '平均差值' : '平均亮度' }}</span>
          <strong class="font-tech text-base text-ink">{{ Number(frame.stats.smooth_mean ?? frame.stats.mean_difference).toFixed(2) }}</strong>
        </div>
        <div class="flex flex-wrap justify-between gap-x-2">
          <span>月度重建估计值</span><span class="whitespace-nowrap">nW·cm⁻²·sr⁻¹</span>
        </div>
      </div>
    </template>
    <div v-else ref="dateList" class="atlas-scroll relative grid max-h-36 gap-1 overflow-y-auto" :class="change ? 'grid-cols-2' : 'grid-cols-4'">
      <Button v-for="(label,position) in labels" :key="label" size="sm" grid-cell
        :variant="index === position ? 'action' : 'control'" :aria-pressed="index === position" @click="seek(position)">{{ label }}</Button>
    </div>
  </div>
</template>
