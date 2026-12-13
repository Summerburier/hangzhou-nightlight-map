# 杭州夜间灯光地图

**Hangzhou Nightlight Map** 是一张交互式专题地图，用于查看 2013—2024 年杭州夜间灯光的空间变化。你可以拖动卷帘对比两个年份，叠加土地覆盖图，再点选网格查看当地的夜光曲线和观测质量。

> **运行前请注意**　仓库提供前后端源码和数据库迁移脚本。完整地图需要已发布杭州专题数据的 MySQL 数据库。仓库不包含数据快照、天地图密钥或数据库凭据。启动空库只会创建表结构。

## 从全市变化到单个网格

1. **看变化**　在「夜光变化」中选择起止年份，结合图例查找增亮和变暗区域。切换到「双期卷帘」，拖动分隔线对照两期影像。
2. **看时间序列**　在「夜光分布」中逐期播放年度或月度数据，判断变化是持续出现，还是集中在个别月份。
3. **核查位置**　叠加生态空间图层，打开「空间核查」。从候选区列表进入详情，或使用「单元点查」查看年度辐亮度、月度原始值、质控值、重建值和观测次数。
4. **比较区域**　在「区域统计」中切换杭州市全域和区县，查看有效分析面积、平均夜光变化和生态增亮面积。

## 数据与解读

| 数据 | 时间范围 | 用途 |
| --- | --- | --- |
| VIIRS 年度夜间灯光 | 2013—2024，共 12 期 | 年度分布、差值与卷帘对比 |
| 月度夜光重建 | 2022—2024，共 36 期 | 月度趋势与质量核查 |
| ESA WorldCover v200 | 2021 | 作为固定地类参照，查看网格内的土地覆盖构成 |
| 生态空间核查候选区 | 2013—2024 对比期，共 14 处 | 定位重点区域，查看筛选依据与观测记录 |

夜光辐亮度单位为 nW·cm⁻²·sr⁻¹。跨 VIIRS 产品版本的差值仅供探索。固定年份的土地覆盖图无法反映逐年地类变化，夜光增亮本身也不足以证明生态损害。

地图以 WGS84 经纬度定位，在 OpenLayers 中使用 Web Mercator 显示。DataV 市界和区县界在加载时从 GCJ-02 转换为 WGS84，仅供空间参考。

## 技术架构

| 模块 | 技术 | 职责 |
| --- | --- | --- |
| [前端](frontend/) | Vue 3、TypeScript、OpenLayers、Tailwind CSS 4、Vite | 地图交互、时间播放、统计面板与移动端布局 |
| [后端](backend/) | Rust、Axum、Tokio、SQLx | 提供地图目录、专题资源、统计和管理接口 |
| [数据库](backend/migrations/) | MySQL 8.4 | 保存版本信息、网格、候选区、月度记录和地图资源 |

浏览器通过 HTTP 请求后端，数据库凭据只保留在后端。开发时 Vite 将 `/api`、`/data` 和 `/tiles` 转发至 Axum。

## 本地运行

准备 Node.js 22.12+、npm、稳定版 Rust 和可访问的 MySQL 8.4 实例。以下命令使用 PowerShell。

### 1. 获取源码

```powershell
git clone https://github.com/Summerburier/hangzhou-nightlight-map.git
cd hangzhou-nightlight-map
Copy-Item backend/.env.example backend/.env.local
Copy-Item frontend/.env.example frontend/.env.local
```

### 2. 选择数据库

编辑 `backend/.env.local`，根据实际环境填写连接信息。

| 设置 | 读取的连接串 | 准备工作 |
| --- | --- | --- |
| `DB_TARGET=local` | `LOCAL_DATABASE_URL` | 启动本机 MySQL，准备好 `atlas` 库和应用账号 |
| `DB_TARGET=remote` | `DATABASE_URL` | 填写服务器地址和账号，按模板配置 TLS 并将对应的 CA 证书放在后端目录 |

首次使用请向数据维护者获取已发布的数据库快照或授权连接。切换模式后重启后端。两个库独立保存数据，切换不会同步或覆盖数据。

### 3. 启动后端

在仓库根目录打开第一个终端。

```powershell
cd backend
cargo run
```

访问 [健康检查](http://127.0.0.1:3000/api/health) 确认服务可用，再访问 [地图目录](http://127.0.0.1:3000/api/v1/catalog) 确认已有发布版本。

### 4. 启动前端

在 `frontend/.env.local` 中填写 [天地图](https://console.tianditu.gov.cn/) 浏览器端密钥 `VITE_TIANDITU_TK`。没有密钥时可设置 `VITE_DEFAULT_BASEMAP=offline` 使用离线底图，专题数据仍由后端提供。

在仓库根目录打开第二个终端。

```powershell
cd frontend
npm ci
npm run dev
```

打开 [地图工作台](http://localhost:5173/)。如需生成生产静态文件，在前端目录运行 `npm run build`，输出位于 `frontend/dist/`。

## 数据管理

[管理页](http://localhost:5173/manage) 可查看归档文件和编辑候选区信息。启用写入前，在后端配置至少 24 个字符的随机 `IMPORT_TOKEN`。不要把密钥写入前端配置或提交到 Git。

当前仓库缺少 ZIP 导入接口调用的 `backend/import_data.py`，整包上传暂不可用。已有数据库的浏览、查询和候选区编辑不依赖此脚本。

## 致谢

界面组件参考 [Endfield UI](https://icaruszezen.github.io/endfield-ui/)，移植部分保留[原始 MIT 许可](frontend/ENDFIELD-UI-LICENSE)。字体许可见 [霞鹜新晰黑](frontend/public/LXGW-LICENSE.md)。第三方地图服务和数据的使用与再分发须遵守各自的授权条款。
