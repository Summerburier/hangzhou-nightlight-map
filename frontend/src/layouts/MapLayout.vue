<script setup lang="ts">
import Tag from '../components/ui/display/Tag.vue'
import RegistrationStrip from '../components/ui/graphics/RegistrationStrip.vue'

defineProps<{ demo: boolean; loading: boolean; settingsOpen: boolean; intelOpen: boolean }>()
</script>

<template>
  <div class="atlas-shell">
    <header class="atlas-header">
      <div class="atlas-brand">
        <RegistrationStrip orientation="vertical" class="atlas-registration" />
        <div>
          <p class="atlas-eyebrow">HANGZHOU · NIGHT LIGHT &amp; ECOLOGY</p>
          <h1>杭州夜间灯光与生态空间专题地图</h1>
        </div>
      </div>
      <div class="atlas-header-actions">
        <Tag :tone="demo ? 'signal' : 'success'" role="status">
          {{ loading ? '正在连接数据目录' : demo ? '演示数据' : '已发布数据' }}
        </Tag>
        <slot name="actions" />
      </div>
    </header>
    <main class="atlas-layout" :data-settings-open="settingsOpen" :data-intel-open="intelOpen">
      <section class="atlas-map" aria-label="专题地图"><slot /></section>
      <aside v-show="settingsOpen" id="atlas-settings" class="atlas-controls" aria-label="地图设置"><slot v-if="settingsOpen" name="toolbar" /></aside>
      <aside v-show="intelOpen" id="atlas-reading" class="atlas-intel" aria-label="图例与候选区"><slot v-if="intelOpen" name="sidebar" /></aside>
    </main>
    <footer class="atlas-footer"><slot name="footer" /></footer>
  </div>
</template>
