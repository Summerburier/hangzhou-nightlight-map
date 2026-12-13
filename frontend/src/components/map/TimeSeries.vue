<script setup lang="ts">
import { computed, ref, watch, onBeforeUnmount } from 'vue'
import { Button, IconButton, SegmentedControl, Slider, Tag } from '../ui'
import { ChevronLeft, ChevronRight } from './icons'
import type { MapCatalog, MonthlyFrame } from '../../types/map'

const props = defineProps<{ catalog: MapCatalog; change: boolean; year: number; pair: string; frame?: MonthlyFrame }>()
const emit = defineEmits<{ year: [number]; pair: [string]; frame: [MonthlyFrame | undefined] }>()
const months = computed(() => props.catalog.frames?.filter(item => item.group === (props.change ? 'difference' : 'monthly')) ?? [])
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
    <div ref="dateList" class="atlas-scroll relative grid max-h-36 gap-1 overflow-y-auto" :class="change ? 'grid-cols-2' : frame ? 'grid-cols-3' : 'grid-cols-4'">
      <Button v-for="(label,position) in labels" :key="label" size="sm" grid-cell
        :variant="index === position ? 'action' : 'control'" :aria-pressed="index === position" @click="seek(position)">{{ label }}</Button>
    </div>
    <small v-if="frame" class="text-xs text-ink-secondary">月度重建估计值 · 全市{{ change ? '平均差值' : '平均亮度' }} {{ Number(frame.stats.smooth_mean ?? frame.stats.mean_difference).toFixed(2) }} nW·cm⁻²·sr⁻¹</small>
  </div>
</template>
