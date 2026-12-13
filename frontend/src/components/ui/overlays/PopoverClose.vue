<script setup lang="ts">
import { PopoverClose } from 'reka-ui'
import Button from '../controls/Button.vue'
</script>

<template>
  <PopoverClose as-child><Button variant="light" size="sm"><slot>关闭</slot></Button></PopoverClose>
</template>
