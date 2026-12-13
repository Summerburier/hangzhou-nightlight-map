<script setup lang="ts">
withDefaults(defineProps<{ visible?: boolean; size?: 'sm' | 'md'; animate?: boolean }>(), {
  visible: true,
  size: 'sm',
  animate: true,
})
</script>

<template>
  <div
    :data-visible="visible ? '' : undefined"
    class="relative"
    :class="[
      visible && 'corner-brackets',
      visible && animate && 'after:animate-bracket-in',
      size === 'md' ? '[--bracket-arm:16px]' : '[--bracket-arm:12px]',
    ]"
  >
    <slot />
  </div>
</template>
