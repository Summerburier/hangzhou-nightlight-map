<template>
  <li class="flex items-center gap-3 px-3 py-2 text-sm">
    <slot name="leading" /><div class="min-w-0 flex-1"><slot /></div><slot name="trailing" />
  </li>
</template>
