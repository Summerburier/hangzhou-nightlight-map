<script setup lang="ts">
import Button from '../controls/Button.vue'
defineProps<{ href?: string }>()
</script>

<template>
  <Button :href="href" variant="back" size="sm" class="w-fit"><slot>返回</slot></Button>
</template>
