<script setup lang="ts">
import IconButton from '../controls/IconButton.vue'
defineProps<{ controls: string }>()
const expanded = defineModel<boolean>({ default: false })
</script>

<template>
  <IconButton :label="expanded ? '收起行详情' : '展开行详情'" size="sm" :aria-expanded="expanded" :aria-controls="controls" @click="expanded = !expanded">{{ expanded ? '−' : '+' }}</IconButton>
</template>
