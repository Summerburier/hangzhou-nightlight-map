<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import IconButton from '../controls/IconButton.vue'

const props = withDefaults(defineProps<{ threshold?: number; label?: string }>(), { threshold: 420, label: '回到顶部' })
const visible = ref(false)
function trackScroll() { visible.value = window.scrollY > props.threshold }
function goTop() {
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  window.scrollTo({ top: 0, behavior: reduced ? 'instant' : 'smooth' })
}
onMounted(() => {
  trackScroll()
  window.addEventListener('scroll', trackScroll, { passive: true })
})
onUnmounted(() => window.removeEventListener('scroll', trackScroll))
</script>

<template>
  <IconButton v-if="visible" class="fixed right-4 bottom-4 z-20" :label="label" variant="inverse" @click="goTop">↑</IconButton>
</template>
