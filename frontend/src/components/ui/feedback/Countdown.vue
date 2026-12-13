<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'

const props = withDefaults(defineProps<{ to: Date | number | string; urgentWithin?: number; expiredLabel?: string; deadlineLabel?: string }>(), { urgentWithin: 60000, expiredLabel: '已到期' })
const emit = defineEmits<{ expire: [] }>()
const now = ref(Date.now())
const deadline = computed(() => typeof props.to === 'number' ? props.to : new Date(props.to).getTime())
const distance = computed(() => Math.max(0, deadline.value - now.value))
const seconds = computed(() => Math.ceil(distance.value / 1000))
const formatted = computed(() => {
  const hours = Math.floor(seconds.value / 3600)
  return [hours, Math.floor(seconds.value / 60) % 60, seconds.value % 60].map((part) => String(part).padStart(2, '0')).join(':')
})
let timer: ReturnType<typeof setInterval> | undefined
watch(distance, (remaining, previous) => { if (remaining === 0 && previous > 0) emit('expire') })
onMounted(() => { timer = setInterval(() => { now.value = Date.now() }, 250) })
onUnmounted(() => clearInterval(timer))
</script>

<template>
  <span class="inline-flex border border-rule px-2 py-1 font-mono text-xs tabular-nums" :class="distance > 0 && distance <= urgentWithin ? 'bg-red-700 text-white' : 'bg-surface-raised text-ink'" role="timer" :aria-label="deadlineLabel">
    {{ !Number.isFinite(distance) ? '无有效日期' : distance ? formatted : expiredLabel }}
  </span>
</template>
