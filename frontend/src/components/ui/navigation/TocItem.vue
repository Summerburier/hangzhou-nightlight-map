<script setup lang="ts">
withDefaults(defineProps<{ target: string; level?: number; current?: boolean }>(), { level: 1 })
</script>

<template>
  <li>
    <a
      :href="`#${encodeURIComponent(target)}`" :aria-current="current ? 'location' : undefined"
      class="block border-l-2 border-transparent py-1 text-sm text-ink-muted hover:text-ink aria-[current=location]:border-signal aria-[current=location]:font-bold aria-[current=location]:text-ink"
      :style="{ paddingInlineStart: `${0.5 + Math.max(0, level - 1) * 0.6}rem` }"
    ><slot /></a>
  </li>
</template>
