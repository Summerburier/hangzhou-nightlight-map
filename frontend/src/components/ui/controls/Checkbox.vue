<script setup lang="ts">
withDefaults(defineProps<{
  indeterminate?: boolean
  invalid?: boolean
  disabled?: boolean
  ariaLabel?: string
}>(), { indeterminate: false, invalid: false, disabled: false })

const checked = defineModel<boolean>({ default: false })
</script>

<template>
  <label
    class="group inline-flex min-h-8 items-center gap-2.5 text-[15px] text-ink select-none"
    :class="disabled ? 'cursor-not-allowed text-ink-disabled' : 'cursor-pointer'"
  >
    <span class="relative inline-flex size-5 shrink-0 items-center justify-center">
      <input
        v-model="checked"
        type="checkbox"
        :disabled="disabled"
        :indeterminate.prop="indeterminate"
        :aria-label="ariaLabel"
        :aria-invalid="invalid || undefined"
        class="peer size-5 shrink-0 cursor-[inherit] appearance-none border-2 border-line-strong bg-surface-sunken transition-colors duration-(--duration-fast) ease-standard group-hover:not-disabled:border-ink-secondary checked:border-accent-ink checked:bg-action indeterminate:border-accent-ink indeterminate:bg-action focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus disabled:cursor-not-allowed disabled:border-ink-disabled disabled:bg-surface-sunken"
        :class="invalid && 'border-danger!'"
      />
      <svg
        viewBox="0 0 16 16"
        class="pointer-events-none absolute inset-0 m-auto size-3.5 text-on-action opacity-0 transition-opacity duration-(--duration-fast) ease-standard peer-checked:opacity-100 peer-indeterminate:opacity-0"
        fill="none"
        stroke="currentColor"
        stroke-width="2.6"
        stroke-linecap="square"
        stroke-linejoin="miter"
        aria-hidden="true"
      >
        <path d="M3 8.5 6.5 12 13 4.5" />
      </svg>
      <svg
        viewBox="0 0 16 16"
        class="pointer-events-none absolute inset-0 m-auto size-3.5 text-on-action opacity-0 transition-opacity duration-(--duration-fast) ease-standard peer-indeterminate:opacity-100"
        fill="none"
        stroke="currentColor"
        stroke-width="2.6"
        aria-hidden="true"
      >
        <path d="M3.5 8h9" />
      </svg>
    </span>
    <span v-if="$slots.default" class="min-w-0 flex-1"><slot /></span>
  </label>
</template>
