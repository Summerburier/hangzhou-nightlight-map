<script setup lang="ts">
import NavAction from './NavAction.vue'
defineProps<{ href: string; current?: boolean }>()
</script>

<template>
  <NavAction :href="href" :current="current"><slot /></NavAction>
</template>
