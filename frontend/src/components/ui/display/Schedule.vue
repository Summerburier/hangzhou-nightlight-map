<script setup lang="ts">
import { computed } from 'vue'
import ScheduleItem from './ScheduleItem.vue'
import ScheduleTrack from './ScheduleTrack.vue'

type ScheduleEntry = { id: string; title: string; start: string; end: string; variant?: 'banner' | 'system' }
const props = withDefaults(defineProps<{ label: string; start: string; end: string; tracks: readonly { id: string; label: string; items: readonly ScheduleEntry[] }[]; dayWidth?: number }>(), { dayWidth: 28 })
const dayMs = 86400000
const date = (value: string) => Date.parse(value + 'T00:00:00Z') / dayMs
const duration = computed(() => Math.max(0, (date(props.end) - date(props.start) + 1) || 0))

function position(item: ScheduleEntry) {
  const start = Math.max(0, date(item.start) - date(props.start))
  const end = Math.min(duration.value, date(item.end) - date(props.start) + 1)
  if (!Number.isFinite(end - start) || start >= end || duration.value === 0) return
  return { left: start * props.dayWidth + 'px', width: (end - start) * props.dayWidth + 'px' }
}
</script>

<template>
  <section :aria-label="label" class="overflow-auto border border-rule bg-surface-raised" tabindex="0">
    <div class="w-max min-w-full">
      <div class="flex border-b border-rule p-2 font-mono text-xs text-ink-muted">{{ start }} 至 {{ end }}</div>
      <ScheduleTrack v-for="track in tracks" :key="track.id" :label="track.label">
        <div class="relative shrink-0 [background-image:linear-gradient(to_right,var(--color-rule)_1px,transparent_1px)]" :style="{ width: duration * dayWidth + 'px', backgroundSize: dayWidth + 'px 100%' }">
          <template v-for="entry in track.items" :key="entry.id">
            <ScheduleItem v-if="position(entry)" class="absolute top-1 bottom-1" :style="position(entry)" :title="entry.title" :start="entry.start" :end="entry.end" :variant="entry.variant" />
          </template>
        </div>
      </ScheduleTrack>
    </div>
  </section>
</template>
