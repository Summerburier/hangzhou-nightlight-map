<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { AnimatedDialog, Button, BracketTitle, FileUpload, Input, Panel, PanelHeader, PanelBody, Select, Table, TableHead, TableBody, TableRow, TableCell, TableHeaderCell, Textarea, Tag } from '../components/ui'
import { resolveAssetUrl } from '../config/env'

type Zone = { id: string; name: string; summary: string }
const token = ref('')
const version = ref('')
const zones = ref<Zone[]>([])
const current = ref(0)
const active = computed(() => zones.value[current.value])
const files = ref<[string,string,number][]>([])
const tables = ref<Record<string,Record<string,string>[]>>({})
const selectedTable = ref("生态统计")
const records = computed(() => tables.value[selectedTable.value] ?? [])
const filter = ref('')
const matches = computed(() => files.value.filter(([,path]) => path.toLowerCase().includes(filter.value.toLowerCase())))
const uploads = ref<File[]>([])
const file = computed(() => uploads.value[0])
const confirming = ref(false)
const busy = ref(false)
const message = ref('')
const url = (name: string) => resolveAssetUrl('/data/' + version.value + '/' + encodeURIComponent(name))

async function load() {
  const catalog = await fetch(resolveAssetUrl('/api/v1/catalog'))
  if (!catalog.ok) return
  version.value = (await catalog.json()).version
  const collection = await (await fetch(url('zones.geojson'))).json()
  zones.value = collection.features.map((entry: {properties: Zone}) => entry.properties)
  files.value = await (await fetch(resolveAssetUrl('/api/v1/files'))).json()
  const [ecology,attributes,frames] = await Promise.all(['ecology.json','attributes.json','frames.json'].map(async name => (await fetch(url(name))).json()))
  const stats = (group:string) => frames.filter((entry:{group:string}) => entry.group === group).map((entry:{stats:Record<string,string>}) => entry.stats)
  tables.value = {'生态统计':ecology,'候选区原始属性':attributes,'月度统计':stats('monthly'),'同月差值统计':stats('difference')}
}
onMounted(() => load().catch(() => {message.value = '读取失败，请检查后端和 MySQL'}))

async function save(upload: boolean) {
  if (busy.value || !token.value) return
  confirming.value = false
  if (upload && !file.value) return
  if (upload && file.value!.size > 100000000) {message.value = '文件超过 100 MB'; return}
  busy.value = true
  message.value = upload ? '校验与发布中，请勿关闭…' : '正在保存…'
  try {
    const path = upload ? 'import' : 'candidates/' + encodeURIComponent(active.value!.id)
    const response = await fetch(resolveAssetUrl('/api/v1/manage/' + path), {
      method: upload ? 'POST' : 'PUT',
      headers: {Authorization: 'Bearer ' + token.value.trim(), 'Content-Type': upload ? 'application/zip' : 'application/json'},
      body: upload ? file.value : JSON.stringify({...active.value, version:version.value}),
    })
    if (!response.ok) {
      message.value = response.status === 403 ? '管理密钥不正确' : response.status === 409 ? '已有导入任务' : '提交失败，请核对格式和后端日志 · ' + response.status
      return
    }
    if (upload) await load()
    message.value = upload ? '发布成功，返回地图查看' : '已更新候选区名称与说明'
  } catch {message.value = '连接中断，请刷新核实提交结果'}
  finally {busy.value = false}
}
</script>

<template>
  <main class="atlas-scroll h-dvh overflow-auto bg-surface text-ink">
    <div class="mx-auto grid max-w-6xl gap-5 px-4 py-8">
      <div class="flex items-center justify-between">
        <Button href="/" variant="back" size="sm">返回地图</Button>
        <Tag numeric>{{ version || '尚未发布' }}</Tag>
      </div>
      <BracketTitle :level="1" class="text-2xl">地图数据管理</BracketTitle>
      <label class="grid gap-2 text-sm">管理密钥 · 仅写入时需要<Input v-model="token" type="password" placeholder="后端 IMPORT_TOKEN" /></label>
      <p v-if="message" role="status" class="text-sm text-accent-ink">{{ message }}</p>
      <div class="grid min-w-0 gap-4 md:grid-cols-2">
        <Panel>
          <PanelHeader>01　导入完整数据包</PanelHeader>
          <PanelBody class="grid gap-4 text-sm">
            <p>选择 12 月 11 日交接格式的 ZIP（221 份文件，最大 100 MB）。仅使用可信数据包。</p>
            <FileUpload v-model="uploads" accept=".zip" :max-size="100000000" :disabled="busy" label="选择交接包" @reject="uploads = []" />
            <Button variant="action" :disabled="busy || !file || !token" @click="confirming = true">校验并发布</Button>
          </PanelBody>
        </Panel>
        <Panel v-if="active" class="min-w-0">
          <PanelHeader>02　修改候选区</PanelHeader>
          <PanelBody class="grid min-w-0 gap-3 text-sm">
            <Select label="候选区" :items="zones.map((zone,index) => ({value:index,label:zone.id+' · '+zone.name}))"
              :model-value="current" @update:model-value="value => typeof value === 'number' && (current = value)" />
            <label>展示名称<Input v-model="active.name" /></label>
            <label>核查依据<Textarea v-model="active.summary" :rows="4" maxlength="2400" /></label>
            <Button variant="action" :disabled="busy || !active.name.trim() || !token" @click="save(false)">保存当前候选区</Button>
          </PanelBody>
        </Panel>
      </div>
      <Panel class="min-w-0 overflow-hidden">
        <PanelHeader>03　交接统计</PanelHeader>
        <PanelBody class="grid min-w-0 gap-3">
          <Select label="交接统计" :model-value="selectedTable" :items="Object.keys(tables).map(key => ({value:key,label:key}))"
            @update:model-value="value => typeof value === 'string' && (selectedTable = value)" />
          <Table :label="selectedTable" class="max-h-96 whitespace-nowrap tabular-nums">
            <TableHead sticky><TableRow><TableHeaderCell v-for="key in Object.keys(records[0] ?? {})" :key="key">{{ key }}</TableHeaderCell></TableRow></TableHead>
            <TableBody><TableRow v-for="(row,index) in records" :key="index"><TableCell v-for="(value,key) in row" :key="key">{{ value }}</TableCell></TableRow></TableBody>
          </Table>
        </PanelBody>
      </Panel>
      <Panel class="min-w-0">
        <PanelHeader>04　原始资料 · {{ matches.length }} / {{ files.length }}</PanelHeader>
        <PanelBody class="grid min-w-0 gap-3">
          <Input v-model="filter" type="search" placeholder="搜索年份、文件名或目录" />
          <a v-for="[name,path,size] in matches" :key="name" class="flex items-center justify-between gap-2 border-b border-line py-2 text-sm hover:text-accent-ink" :href="url(name)" :download="name.slice(4)">
            <span class="break-all">{{ path }}</span><Tag numeric>{{ (size / 1024).toFixed(1) }} KB</Tag>
          </a>
        </PanelBody>
      </Panel>
    </div>
    <AnimatedDialog v-model:open="confirming" title="替换当前发布？" description="整包发布会覆盖当前候选区修改。请先确认备份。">
      <div class="flex justify-end gap-3 p-4"><Button @click="confirming = false">取消</Button><Button variant="danger" @click="save(true)">确认替换</Button></div>
    </AnimatedDialog>
  </main>
</template>
