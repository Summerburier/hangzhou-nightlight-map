<script setup lang="ts">
import { provide, toRef } from 'vue'
import { TabsRoot } from 'reka-ui'
import { tabsContextKey } from '../context'
import Tab from './Tab.vue'
import TabList from './TabList.vue'
import TabPanel from './TabPanel.vue'

const props = withDefaults(defineProps<{
  items?: readonly { id: string; label: string; disabled?: boolean }[]
  label: string
  variant?: 'block' | 'capsule' | 'wedge'
  size?: 'sm' | 'md'
}>(), { variant: 'block', size: 'md' })

const selected = defineModel<string | number>()

provide(tabsContextKey, {
  variant: toRef(props, 'variant'),
  size: toRef(props, 'size'),
})
</script>

<template>
  <TabsRoot v-model="selected" :default-value="items?.find((item) => !item.disabled)?.id" :data-variant="variant">
    <slot>
      <TabList :label="label">
        <Tab v-for="item in items" :key="item.id" :value="item.id" :disabled="item.disabled">{{ item.label }}</Tab>
      </TabList>
      <TabPanel v-for="item in items" :key="item.id" :value="item.id"><slot name="panel" :item="item" /></TabPanel>
    </slot>
  </TabsRoot>
</template>
