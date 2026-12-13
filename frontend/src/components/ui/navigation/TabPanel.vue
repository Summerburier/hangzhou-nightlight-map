<script setup lang="ts">
import { TabsContent } from 'reka-ui'
defineProps<{ value: string | number }>()
</script>

<template>
  <TabsContent :value="value" class="pt-3 data-[state=active]:animate-fade-in motion-reduce:data-[state=active]:animate-none">
    <slot />
  </TabsContent>
</template>
