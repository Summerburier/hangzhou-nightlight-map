<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { Button, IconButton } from '../ui'
import { Close } from './icons'
import Input from '../ui/controls/Input.vue'
import SelectSeparator from '../ui/controls/SelectSeparator.vue'
import Tag from '../ui/display/Tag.vue'
import type { Candidate, RegionOption } from '../../types/map'

const props = withDefaults(defineProps<{
  candidates: Candidate[]
  regions: RegionOption[]
  candidateVisible: boolean
  enableShortcut?: boolean
}>(), { enableShortcut: false })

const emit = defineEmits<{
  selectCandidate: [candidate: Candidate]
  selectRegion: [region: RegionOption]
  hoverCandidate: [id: string | null]
  enableCandidates: []
}>()

const root = ref<HTMLElement>()
const query = ref('')
const focused = ref(false)

const normalized = computed(() => query.value.trim().toLowerCase())

const matchedCandidates = computed(() => {
  if (!normalized.value) return []
  return props.candidates.filter(
    (c) =>
      c.name.toLowerCase().includes(normalized.value) ||
      c.id.toLowerCase().includes(normalized.value) ||
      (c.regionName?.toLowerCase().includes(normalized.value) ?? false) ||
      (c.summary?.toLowerCase().includes(normalized.value) ?? false),
  )
})

const matchedRegions = computed(() => {
  if (!normalized.value) return []
  return props.regions.filter((r) => r.name.toLowerCase().includes(normalized.value))
})

const hasResults = computed(() => matchedCandidates.value.length > 0 || matchedRegions.value.length > 0)
const showDropdown = computed(() => focused.value && normalized.value.length > 0)

function clear() {
  query.value = ''
  emit('hoverCandidate', null)
}

function chooseCandidate(candidate: Candidate) {
  emit('selectCandidate', candidate)
  focused.value = false
}

function chooseRegion(region: RegionOption) {
  emit('selectRegion', region)
  focused.value = false
}

function onGlobalKeydown(event: KeyboardEvent) {
  if (!props.enableShortcut || event.key !== '/' || event.ctrlKey || event.metaKey || event.altKey) return
  const active = document.activeElement
  if (
    active instanceof HTMLInputElement ||
    active instanceof HTMLTextAreaElement ||
    active instanceof HTMLSelectElement ||
    (active instanceof HTMLElement && active.isContentEditable)
  ) {
    return
  }
  const input = root.value?.querySelector<HTMLInputElement>('input')
  if (input && input.offsetParent !== null) {
    event.preventDefault()
    input.focus()
  }
}

onMounted(() => {
  if (props.enableShortcut) window.addEventListener('keydown', onGlobalKeydown)
})

onBeforeUnmount(() => {
  if (props.enableShortcut) window.removeEventListener('keydown', onGlobalKeydown)
})
</script>

<template>
  <div
    ref="root"
    class="relative"
    @focusin="focused = true"
    @focusout="(e) => { if (!(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node)) focused = false }"
  >
    <Input
      v-model="query"
      variant="sunken"
      placeholder="搜索区域或候选区"
      aria-label="搜索杭州市区县或重点核查候选区"
      @keydown.esc="focused = false"
    >
      <template #start>
        <span aria-hidden="true" class="pl-2.5 text-ink-tertiary">
          <svg class="size-4" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8">
            <circle cx="9" cy="9" r="5.5" />
            <path d="m13.5 13.5 3.5 3.5" stroke-linecap="square" />
          </svg>
        </span>
      </template>
      <template #end>
        <kbd
          v-if="!query && enableShortcut && !focused"
          aria-hidden="true"
          class="mr-2 hidden desktop:inline-grid h-5 min-w-5 place-items-center border border-line bg-surface-raised px-1 font-tech text-[11px] font-medium text-ink-tertiary"
        >/</kbd>
        <IconButton v-if="query" size="sm" label="清除搜索" class="mr-1" @click="clear"><Close class="size-4" /></IconButton>
      </template>
    </Input>

    <Transition
      enter-active-class="animate-menu-in before:animate-wipe"
      leave-active-class="animate-fade-out"
    >
      <div
        v-if="showDropdown"
        role="listbox"
        aria-label="搜索结果"
        class="atlas-scroll absolute right-0 left-0 z-(--z-overlay) mt-1.5 max-h-80 overflow-x-hidden overflow-y-auto border border-line-strong bg-surface-raised py-1.5 text-ink shadow-md before:pointer-events-none before:absolute before:-top-px before:-left-px before:z-1 before:h-[7px] before:w-1/2 before:origin-left before:bg-action before:[clip-path:polygon(0_0,100%_0,100%_3px,36px_3px,32px_100%,28px_3px,0_3px)] before:content-['']"
      >
        <div v-if="hasResults" class="grid">
          <div v-if="matchedRegions.length" role="group" aria-labelledby="search-group-regions" class="py-0.5">
            <p
              id="search-group-regions"
              class="flex items-center justify-between px-3 py-1 text-xs font-semibold text-ink-tertiary"
            >
              <span>行政区与地理定位</span>
              <span class="font-tech text-[11px] tabular-nums">{{ matchedRegions.length }}</span>
            </p>
            <Button size="md"
              v-for="region in matchedRegions"
              :key="region.id"
              type="button"
              role="option"
              class="w-full justify-between bg-transparent! text-left text-ink! shadow-none! hover:bg-ink/5! focus-visible:-outline-offset-2 focus-visible:outline-2 focus-visible:outline-focus"
              @mousedown.prevent="chooseRegion(region)"
            >
              <span class="min-w-0 flex-1 truncate font-medium">{{ region.name }}</span>
              <Tag variant="outline" size="sm" class="shrink-0">定位</Tag>
            </Button>
          </div>

          <SelectSeparator
            v-if="matchedRegions.length && matchedCandidates.length"
            class="my-1 border-0 border-t border-line"
          />

          <div v-if="matchedCandidates.length" role="group" aria-labelledby="search-group-candidates" class="py-0.5">
            <div
              id="search-group-candidates"
              class="flex items-center justify-between px-3 py-1 text-xs font-semibold text-ink-tertiary"
            >
              <span>重点核查候选区</span>
              <span class="font-tech text-[11px] text-accent-ink tabular-nums">{{ matchedCandidates.length }} / {{ candidates.length }}</span>
            </div>
            <Button size="md"
              v-for="item in matchedCandidates"
              :key="item.id"
              type="button"
              role="option"
              class="w-full justify-between bg-transparent! text-left text-ink! shadow-none! hover:bg-ink/5! focus-visible:-outline-offset-2 focus-visible:outline-2 focus-visible:outline-focus"
              @mouseenter="emit('hoverCandidate', item.id)"
              @mouseleave="emit('hoverCandidate', null)"
              @mousedown.prevent="chooseCandidate(item)"
            >
              <span class="min-w-0 flex-1">
                <span class="block truncate font-medium">{{ item.name }}</span>
                <span v-if="item.regionName" class="block truncate text-xs text-ink-secondary">{{ item.regionName }} · {{ item.pair }}</span>
              </span>
              <Tag variant="accent" size="sm" class="shrink-0">证据</Tag>
            </Button>
          </div>
        </div>

        <div v-else class="grid gap-2 px-3 py-2.5 text-xs text-ink-secondary">
          <p class="font-medium text-ink">未找到“{{ query }}”对应要素或区县。</p>
          <p v-if="!candidateVisible" class="flex items-center justify-between gap-2">
            <span>当前未开启「重点核查候选区」图层</span>
            <Button variant="text" size="sm" class="text-accent-ink underline" @mousedown.prevent="emit('enableCandidates')">开启图层</Button>
          </p>
          <p v-else>试试输入：西湖、良渚、湘湖、青山湖、富春江、千岛湖。</p>
        </div>
      </div>
    </Transition>
  </div>
</template>
