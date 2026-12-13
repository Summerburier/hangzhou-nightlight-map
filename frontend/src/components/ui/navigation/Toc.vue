<script setup lang="ts">
withDefaults(defineProps<{ items: readonly { id: string; label: string; level?: number }[]; current?: string; label?: string }>(), { label: '目录' })
</script>

<template>
  <nav :aria-label="label">
    <ul class="list-none border-l border-rule p-0">
      <li v-for="item in items" :key="item.id">
        <a
          :href="`#${encodeURIComponent(item.id)}`"
          class="block border-l-2 border-transparent py-1 text-sm text-ink-muted hover:text-ink aria-[current=location]:border-signal aria-[current=location]:font-bold aria-[current=location]:text-ink"
          :aria-current="current === item.id ? 'location' : undefined"
          :style="{ paddingInlineStart: `${0.5 + Math.max(0, (item.level ?? 1) - 1) * 0.6}rem` }"
        >{{ item.label }}</a>
      </li>
    </ul>
  </nav>
</template>
