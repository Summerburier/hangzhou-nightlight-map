<script setup lang="ts">
import type { RegionOption, RegionalStatistics } from '../../types/map'
import Select from '../ui/controls/Select.vue'
import RollingNumber from '../ui/display/RollingNumber.vue'
import Stat from '../ui/display/Stat.vue'
import Spinner from '../ui/feedback/Spinner.vue'

defineProps<{
  regions: RegionOption[]
  regionId: string
  stats?: RegionalStatistics
  loading: boolean
  compact?: boolean
  failed?: boolean
  periodLabel?: string
}>()

const emit = defineEmits<{ changeRegion: [regionId: string] }>()
</script>

<template>
  <section
    aria-label="统计指标"
    :class="compact
      ? 'grid gap-3'
      : 'grid gap-2 border border-line-strong bg-surface/95 p-2.5 shadow-md backdrop-blur-xs'"
  >
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex min-w-0 items-center gap-2">
        <Spinner v-if="loading" class="size-4" />
        <p class="text-sm text-ink-secondary" role="status">
          {{ failed ? '统计读取失败，请稍后重试' : periodLabel }}
        </p>
      </div>
      <div :class="compact ? 'w-full' : 'min-w-44'">
        <Select
          size="sm"
          variant="outline"
          :model-value="regionId"
          :items="regions.map((r) => ({ value: r.id, label: r.name }))"
          label="选择行政区统计范围"
          @update:model-value="(v) => typeof v === 'string' && emit('changeRegion', v)"
        />
      </div>
    </div>

    <div
      class="grid gap-1.5"
      :class="compact ? 'grid-cols-2' : 'grid-cols-2 desktop:grid-cols-4'"
    >
      <Stat label="有效分析面积" unit="km²" size="sm">
        <RollingNumber
          v-if="stats"
          :value="Math.round(stats.validAreaKm2)"
          :format="(v) => Math.round(v).toLocaleString('zh-CN')"
        />
        <template v-else>—</template>
      </Stat>
      <Stat label="平均夜光变化" unit="nW·cm⁻²·sr⁻¹" size="sm">
        <RollingNumber
          v-if="stats?.meanRadianceChange != null"
          :value="stats.meanRadianceChange"
          :format="(v) => `${v > 0 ? '+' : ''}${v.toFixed(2)}`"
        />
        <template v-else>—</template>
      </Stat>
      <Stat label="生态增亮面积" unit="km²" size="sm">
        <RollingNumber
          v-if="stats"
          :value="stats.brightenedEcologicalAreaKm2"
          :format="(v) => v.toFixed(1)"
        />
        <template v-else>—</template>
      </Stat>
      <Stat label="重点候选区" unit="处" size="sm">
        <RollingNumber
          v-if="stats"
          :value="stats.candidateCount"
          :format="(v) => String(Math.round(v))"
        />
        <template v-else>—</template>
      </Stat>
    </div>
  </section>
</template>
