<script setup lang="ts">
import { DropdownMenuRadioGroup } from 'reka-ui'
const selected = defineModel<string>()
</script>

<template>
  <DropdownMenuRadioGroup v-model="selected"><slot /></DropdownMenuRadioGroup>
</template>
