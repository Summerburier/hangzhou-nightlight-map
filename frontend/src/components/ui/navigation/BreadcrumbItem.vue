<script setup lang="ts">
defineProps<{ href?: string; current?: boolean }>()
</script>

<template>
  <li class="flex items-center gap-2">
    <a v-if="href && !current" :href="href" class="text-ink-muted hover:text-ink"><slot /></a>
    <span v-else :aria-current="current ? 'page' : undefined" class="font-semibold"><slot /></span>
  </li>
</template>
