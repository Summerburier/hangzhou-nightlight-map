<script setup lang="ts">
import type { DateValue } from '@internationalized/date'
import { parseDate } from '@internationalized/date'
import { computed, type Component } from 'vue'
import * as reka from 'reka-ui'
import {
  CalendarCell, CalendarCellTrigger, CalendarGrid, CalendarGridBody, CalendarGridHead,
  CalendarGridRow, CalendarHeadCell, CalendarHeader, CalendarHeading, CalendarNext, CalendarPrev, CalendarRoot,
} from 'reka-ui'

const props = withDefaults(defineProps<{ min?: string; max?: string; locale?: string; disabled?: boolean; weekStartsOn?: 0 | 1; range?: boolean; isDateDisabled?: (date: string) => boolean; previousLabel?: string; nextLabel?: string }>(), { locale: 'zh-CN', weekStartsOn: 1 })
const value = defineModel<string | [string, string] | null>()
const date = computed<DateValue | undefined>({
  get: () => typeof value.value === 'string' && value.value ? parseDate(value.value) : undefined,
  set: (next) => { value.value = next?.toString() ?? null },
})
const rangeDate = computed<reka.DateRange | undefined>({
  get: () => Array.isArray(value.value) ? { start: parseDate(value.value[0]), end: parseDate(value.value[1]) } : undefined,
  set: (next) => { if (next?.start && next.end) value.value = [next.start.toString(), next.end.toString()] },
})
const model = computed({
  get: () => props.range ? rangeDate.value : date.value,
  set: (next) => {
    if (props.range) rangeDate.value = next as reka.DateRange | undefined
    else date.value = next as DateValue | undefined
  },
})
const part = computed(() => props.range ? {
  Root: reka.RangeCalendarRoot, Header: reka.RangeCalendarHeader, Prev: reka.RangeCalendarPrev, Heading: reka.RangeCalendarHeading,
  Next: reka.RangeCalendarNext, Grid: reka.RangeCalendarGrid, GridHead: reka.RangeCalendarGridHead, GridRow: reka.RangeCalendarGridRow,
  HeadCell: reka.RangeCalendarHeadCell, GridBody: reka.RangeCalendarGridBody, Cell: reka.RangeCalendarCell, CellTrigger: reka.RangeCalendarCellTrigger,
} : {
  Root: CalendarRoot, Header: CalendarHeader, Prev: CalendarPrev, Heading: CalendarHeading, Next: CalendarNext,
  Grid: CalendarGrid, GridHead: CalendarGridHead, GridRow: CalendarGridRow, HeadCell: CalendarHeadCell, GridBody: CalendarGridBody,
  Cell: CalendarCell, CellTrigger: CalendarCellTrigger,
})
</script>

<template>
  <component :is="part.Root as Component" v-slot="{ grid, weekDays }" v-model="model" :is-date-disabled="(day: DateValue) => isDateDisabled?.(day.toString()) ?? false" :min-value="min ? parseDate(min) : undefined" :max-value="max ? parseDate(max) : undefined" :locale="locale" :week-starts-on="weekStartsOn" :disabled="disabled" class="inline-grid gap-2 border border-rule bg-surface-raised p-3 text-ink">
    <component :is="part.Header" class="flex items-center justify-between gap-2">
      <component :is="part.Prev" class="size-8 border border-rule bg-surface" :aria-label="previousLabel ?? '上个月'">‹</component>
      <component :is="part.Heading" class="text-sm font-bold" />
      <component :is="part.Next" class="size-8 border border-rule bg-surface" :aria-label="nextLabel ?? '下个月'">›</component>
    </component>
    <component :is="part.Grid" v-for="month in grid" :key="month.value.toString()" class="border-collapse font-mono text-sm">
      <component :is="part.GridHead">
        <component :is="part.GridRow"><component :is="part.HeadCell" v-for="(day, i) in weekDays" :key="i" class="p-1 text-xs text-ink-muted">{{ day }}</component></component>
      </component>
      <component :is="part.GridBody">
        <component :is="part.GridRow" v-for="(week, i) in month.rows" :key="i">
          <component :is="part.Cell" v-for="day in week" :key="day.toString()" :date="day">
            <component :is="part.CellTrigger" :day="day" :month="month.value" class="grid size-8 place-items-center border-0 bg-transparent text-center data-outside-view:opacity-45 data-selected:bg-signal data-selected:text-black data-today:font-bold data-disabled:opacity-40" />
          </component>
        </component>
      </component>
    </component>
  </component>
</template>
