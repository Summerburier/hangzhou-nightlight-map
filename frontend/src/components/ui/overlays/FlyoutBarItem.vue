<script setup lang="ts">
import Button from '../controls/Button.vue'
defineProps<{ href?: string; disabled?: boolean }>()
</script>

<template>
  <Button :href="href" :disabled="disabled" variant="light" size="sm"><slot /></Button>
</template>
