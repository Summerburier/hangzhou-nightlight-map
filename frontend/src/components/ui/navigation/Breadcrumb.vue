<script setup lang="ts">
withDefaults(defineProps<{ items: readonly { label: string; href?: string }[]; label?: string }>(), { label: '面包屑导航' })
</script>

<template>
  <nav :aria-label="label">
    <ol class="m-0 flex list-none flex-wrap items-center gap-2 p-0 text-sm text-ink-muted">
      <li v-for="(item, index) in items" :key="index" class="flex items-center gap-2">
        <span v-if="index > 0" class="text-ink-muted" aria-hidden="true">/</span>
        <a v-if="item.href && index !== items.length - 1" :href="item.href" class="text-inherit hover:text-ink">{{ item.label }}</a>
        <span v-else :aria-current="index === items.length - 1 ? 'page' : undefined" :class="{ 'font-semibold text-ink': index === items.length - 1 }">{{ item.label }}</span>
      </li>
    </ol>
  </nav>
</template>
