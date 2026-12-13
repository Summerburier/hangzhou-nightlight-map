<script setup lang="ts">
withDefaults(defineProps<{ align?: 'start' | 'center' | 'end'; sort?: 'ascending' | 'descending' | 'none'; sortable?: boolean }>(), { align: 'start' })
const emit = defineEmits<{ sort: [] }>()
</script>

<template>
  <th scope="col" :aria-sort="sort" class="px-3 py-2" :class="{ start: 'text-start', center: 'text-center', end: 'text-end' }[align]">
    <button v-if="sortable" type="button" class="border-0 bg-transparent p-0 font-bold text-inherit hover:underline" @click="emit('sort')">
      <slot />
      <span v-if="sort && sort !== 'none'" class="ml-1" aria-hidden="true">{{ sort === 'ascending' ? '↑' : '↓' }}</span>
    </button>
    <slot v-else />
  </th>
</template>
