# 杭州夜间灯光地图前端

在本目录运行 `npm install` 和 `npm run dev`。如需启动 Axum，在 `../backend` 运行 `cargo run`。开发服务器将 `/api` 转发到本地 3000 端口。生产构建使用 `npm run build`。

| 目录 | 职责 |
| --- | --- |
| `src/views` | 页面入口、地图状态与组件编排 |
| `src/layouts` | 地图工作区、侧栏及移动布局 |
| `src/components/map` | 地图渲染、图层控件、图例、卷帘与证据卡 |
| `src/components/ui` | endfield-ui 通用组件的 Vue 实现 |
| `src/api`、`src/types` | RESTful 请求与类型契约 |
| `src/config`、`src/mock` | 地图界面配置与本地示意数据 |
| `src/assets/styles` | Tailwind 主题令牌、基础样式和地图控件样式 |

组件使用 Tailwind CSS 4。全站配色、字体和地图布局断点集中在 `src/assets/styles/tokens.css`。比例尺、卷帘滑块和图例纹理使用 `global.css` 中的专用规则。

启动时从 `/api/v1/catalog` 读取专题地图目录。接口定义见 [后端路由](../backend/src/routes.rs)。界面参考 [endfield-ui 非官方设计规范](https://icaruszezen.github.io/endfield-ui/design/)。

## 通用组件

[组件入口](./src/components/ui/index.ts) 导出 146 个 Vue 单文件组件，覆盖上游主入口 85 个组件组，按控件、导航、浮层、反馈、展示和图形分目录。地图页使用其中的分段选择、下拉、复选和证据面板。复杂交互使用 Reka UI 的 Vue 原语，包括菜单、浮层、标签页、日期网格、滑块和通知。移植组件的原始许可见 [MIT License](./ENDFIELD-UI-LICENSE)。

在 `src/views` 的页面可以从 `../components/ui` 按名称导入。Vue 版通过 `v-model`、插槽和事件组合。例如 `Select` 接收 `items`，每项包含 `value`、`label` 和可选的 `disabled`，浮层内容放入默认插槽，工具提示需置于 `TooltipProvider` 内。

名称覆盖按上游公开组件核对。Vue 版采用项目现有 Tailwind 主题与中文提示，接口、主题变体和动效按 Vue 实现独立维护。当前 `Calendar` 支持单日选择，起止日期用 `DateRangePicker`，`Combobox` 用原生建议列表提供单值输入。上游 React Hooks、类型和独立的实机复刻入口不在 Vue 组件入口内。
