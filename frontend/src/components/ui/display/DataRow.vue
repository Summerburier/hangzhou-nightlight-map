<script setup lang="ts">
defineProps<{ name: string; value: string | number; reference?: string | number; categoryColor?: string; favoriteLabel?: string }>()
const favorite = defineModel<boolean>('favorite')
</script>

<template>
  <tr class="border-b border-rule text-ink">
    <th class="p-2 text-left font-semibold" scope="row">
      <span v-if="categoryColor" class="mr-1 inline-block size-2" :style="{ backgroundColor: categoryColor }" aria-hidden="true"></span>{{ name }}
      <button v-if="favorite !== undefined" type="button" class="ml-1 border-0 bg-transparent" :aria-label="favoriteLabel ?? `收藏 ${name}`" :aria-pressed="favorite" @click="favorite = !favorite">{{ favorite ? '★' : '☆' }}</button>
      <slot name="trend" />
    </th>
    <td class="p-2 text-right font-mono">{{ value }}</td>
    <td v-if="reference !== undefined" class="p-2 text-right font-mono text-ink-muted">{{ reference }}</td>
  </tr>
</template>
