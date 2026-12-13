<script setup lang="ts">
import { inject } from 'vue'
import Button from '../controls/Button.vue'
import { dialogCloseKey } from '../context'
const close = inject(dialogCloseKey, undefined)
</script>

<template>
  <Button variant="light" @click="close?.()"><slot>关闭</slot></Button>
</template>
