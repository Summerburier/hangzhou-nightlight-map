<script setup lang="ts">
withDefaults(defineProps<{ type?: 'button' | 'submit' | 'reset'; disabled?: boolean }>(), { type: 'button', disabled: false })
defineOptions({ inheritAttrs: false })
</script>

<template>
  <button v-bind="$attrs" :type="type" :disabled="disabled" class="ef-rounded-icon-button">
    <span aria-hidden="true" class="ef-rounded-icon-button-texture"></span>
    <span aria-hidden="true" class="ef-rounded-icon-button-border"></span>
    <span aria-hidden="true" class="ef-rounded-icon-button-content"><slot /></span>
  </button>
</template>
