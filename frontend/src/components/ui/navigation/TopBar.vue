<template>
  <header class="flex min-h-14 flex-wrap items-center justify-between gap-3 border-b border-rule bg-surface-inverse px-4 py-2 text-ink-inverse">
    <div class="flex min-w-0 items-center gap-3"><slot name="menu" /><slot name="brand"><slot /></slot></div>
    <div class="flex items-center gap-2"><slot name="tools" /><slot name="action" /></div>
  </header>
</template>
