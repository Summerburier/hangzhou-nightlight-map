<script setup lang="ts">
withDefaults(defineProps<{ density?: 'fine' | 'mid' | 'bold' }>(), { density: 'mid' })
const sizes = { fine: '4px', mid: '7px', bold: '11px' }
</script>

<template>
  <div class="pointer-events-none bg-[repeating-linear-gradient(135deg,currentColor_0_1px,transparent_1px_var(--hatch-gap))]" :style="{ '--hatch-gap': sizes[density] }" aria-hidden="true"></div>
</template>
