<script setup lang="ts">
import { PinInputInput, PinInputRoot } from 'reka-ui'
withDefaults(defineProps<{ length?: number; label?: string; type?: 'text' | 'numeric'; mask?: boolean; disabled?: boolean; name?: string }>(), { length: 6, label: '验证码', type: 'numeric' })
const digits = defineModel<string[]>({ default: () => [] })
const emit = defineEmits<{ complete: [value: string] }>()
</script>

<template>
  <PinInputRoot
    v-model="digits" :type="type === 'numeric' ? 'number' : type" :mask="mask" :disabled="disabled" :name="name"
    class="flex flex-wrap gap-1.5" role="group" :aria-label="label" otp @complete="emit('complete', $event.join(''))"
  >
    <PinInputInput
      v-for="index in length" :key="index" :index="index - 1" :aria-label="`${label}第 ${index} 位`"
      class="h-10 w-9 border border-rule bg-surface-raised text-center font-mono disabled:opacity-50"
    />
  </PinInputRoot>
</template>
