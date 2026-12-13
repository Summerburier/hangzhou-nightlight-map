<script setup lang="ts">
import { ref } from 'vue'
import FileItem from './FileItem.vue'
const props = withDefaults(defineProps<{ accept?: string; multiple?: boolean; maxFiles?: number; maxSize?: number; disabled?: boolean; label?: string }>(), { label: '选择文件' })
const files = defineModel<File[]>({ default: () => [] })
const emit = defineEmits<{ reject: [file: File, reason: 'type' | 'size' | 'count'] }>()
const rejected = ref(0)

function accepts(file: File) {
  if (!props.accept) return true
  return props.accept.toLowerCase().split(',').map((item) => item.trim()).filter(Boolean).some((entry) => {
    if (entry.startsWith('.')) return file.name.toLowerCase().endsWith(entry)
    if (entry.endsWith('/*')) return file.type.startsWith(entry.slice(0, -1))
    return file.type === entry
  })
}

function add(incoming: FileList | null) {
  if (props.disabled || !incoming?.length) return
  const next = props.multiple ? [...files.value] : []
  const capacity = Math.min(props.maxFiles ?? Infinity, props.multiple ? Infinity : 1)
  rejected.value = 0
  for (const file of Array.from(incoming)) {
    const reason = !accepts(file) ? 'type' : file.size > (props.maxSize ?? Infinity) ? 'size' : next.length >= capacity ? 'count' : undefined
    if (reason) {
      rejected.value++
      emit('reject', file, reason)
    } else next.push(file)
  }
  if (next.length || props.multiple) files.value = next
}

function select(event: Event) {
  const input = event.currentTarget as HTMLInputElement
  add(input.files)
  input.value = ''
}
</script>

<template>
  <section class="grid gap-2">
    <label class="cursor-pointer border border-dashed border-rule bg-surface-raised p-3 text-sm has-focus-visible:outline-2 has-focus-visible:outline-focus" @dragover.prevent @drop.prevent="add($event.dataTransfer?.files ?? null)">
      <span class="block font-bold">{{ label }}</span>
      <span class="block text-xs text-ink-muted">也可以拖放文件到此处</span>
      <input type="file" class="sr-only" :aria-label="label" :accept="accept" :multiple="multiple" :disabled="disabled" @change="select" />
    </label>
    <p v-if="rejected" role="status" class="text-sm text-red-700">{{ rejected }} 个文件未添加，请检查类型、大小或数量。</p>
    <ul v-if="files.length" class="list-none p-0" aria-label="已选文件">
      <FileItem v-for="(file, index) in files" :key="index" :file="file" :disabled="disabled" removable @remove="files = files.filter((_, position) => position !== index)" />
    </ul>
  </section>
</template>
