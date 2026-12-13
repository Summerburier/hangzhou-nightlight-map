<script setup lang="ts">
import NavAction from './NavAction.vue'
defineProps<{ label: string; items: readonly { label: string; href: string; current?: boolean }[] }>()
</script>

<template>
  <nav :aria-label="label" class="flex flex-wrap items-center gap-1">
    <NavAction v-for="item in items" :key="item.href" :href="item.href" :current="item.current">{{ item.label }}</NavAction>
  </nav>
</template>
