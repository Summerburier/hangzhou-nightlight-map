<script setup lang="ts">
withDefaults(defineProps<{ invalid?: boolean; type?: string; variant?: 'sunken' | 'outline'; placeholder?: string; disabled?: boolean }>(), {
  type: 'text',
  variant: 'sunken',
})
const value = defineModel<string>()
</script>

<template>
  <span
    class="group relative inline-flex h-10 w-full min-w-0 items-center transition-colors duration-(--duration-fast) after:pointer-events-none after:absolute after:inset-x-0 after:bottom-0 after:h-[2px] after:origin-left after:scale-x-0 after:bg-accent-ink after:transition-transform after:duration-(--duration-base) after:ease-exit after:content-[''] focus-within:after:scale-x-100"
    :class="[
      variant === 'outline' ? 'border border-line-strong bg-surface' : 'border-b-2 border-line bg-surface-sunken',
      invalid ? 'border-danger after:bg-danger' : '',
    ]"
  >
    <slot name="start" />
    <input
      :value="value ?? ''"
      :type="type"
      :placeholder="placeholder"
      :disabled="disabled"
      :aria-invalid="invalid || undefined"
      @input="value = ($event.currentTarget as HTMLInputElement).value"
      class="h-full w-full min-w-0 border-0 bg-transparent px-3 text-base text-ink placeholder:text-ink-tertiary focus-visible:outline-none disabled:cursor-not-allowed disabled:text-ink-disabled"
    />
    <slot name="end" />
  </span>
</template>
