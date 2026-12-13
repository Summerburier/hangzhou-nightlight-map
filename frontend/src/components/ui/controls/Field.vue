<script setup lang="ts">
import { computed, useId } from 'vue'

const props = defineProps<{ label: string; description?: string; error?: string; required?: boolean; id?: string }>()
const generatedId = useId()
const fieldId = computed(() => props.id ?? generatedId)
const describedBy = computed(() => props.error || props.description ? `${fieldId.value}-message` : undefined)
</script>

<template>
  <div class="grid gap-1.5">
    <label :for="fieldId" class="text-sm font-semibold">{{ label }}<span v-if="required" class="ml-1 text-red-700" aria-hidden="true">*</span></label>
    <slot :id="fieldId" :described-by="describedBy" :invalid="Boolean(error)" :required="required" />
    <p v-if="describedBy" :id="describedBy" class="text-xs" :class="error ? 'text-red-700' : 'text-ink-muted'">{{ error || description }}</p>
  </div>
</template>
