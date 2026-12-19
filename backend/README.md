# 杭州夜光本地部署

复制 [.env.example](.env.example) 为 .env.local 后配置数据库。远程连接需提供与服务器匹配的 CA 证书。仓库不包含生产数据库、原始资料和部署凭据。

在项目根目录的 PowerShell 中运行。仓库不包含 MySQL 安装程序或数据库文件。

在 `backend/.env.local` 只需修改 `DB_TARGET`，保存后重启后端。两个数据库相互独立，切换不会同步数据，连接失败也不会自动切换。PowerShell 中设置的同名环境变量优先。

| DB_TARGET | 连接配置 | 用途 |
|---|---|---|
| remote | DATABASE_URL | 服务器 MySQL，保留 atlas-ca.pem |
| local | LOCAL_DATABASE_URL | 模板默认，本机 MySQL |

1. local 模式需要先启动本机 MySQL。仅在已准备好脚本指定的 Windows 便携版 MySQL 和数据目录时，才可使用 `./backend/start-mysql.ps1`。
2. 终端一：`cd backend; cargo run`（监听 127.0.0.1:3000，自动迁移）。
3. 终端二：`cd frontend; npm run dev -- --host 127.0.0.1 --port 5173`，访问 http://127.0.0.1:5173 。
4. 详细配置与数据要求见[项目说明](../README.md)。`/manage` 支持查看归档和编辑候选区。写入需要至少 24 个字符的随机 `IMPORT_TOKEN`。当前仓库缺少 `import_data.py`，暂不支持 ZIP 整包导入。

不要提交或分享 .env.local、data/mysql-db（含管理员凭据 admin.cnf）或完整运行目录。新机器需另装 MySQL 8.4，建 utf8mb4 数据库 atlas，给本机应用账号该库迁移和读写权限，按 .env.example 配置 .env.local，再执行迁移和首次导入。集成测试使用 sqlx::test，须另提供有创建测试数据库权限的 DATABASE_URL。

地图 API 从 MySQL 读取。map_assets 保存原件及发布的 PNG、GeoJSON、统计表，candidate_months 保存 504 条月度观测。/manage 可查看交接表、下载原件、编辑候选区名称与说明。编辑不改变归档原件。管理接口仅用于本机同源代理，不要公开服务或密钥。土地覆盖图是降采样预览，年度网格与月度网格分别按各自范围定位，月度点查读取 MySQL 中的 grid.json 与 grid-行号.json。月度使用重建值；候选区及生态关系仅对应 2013–2024。跨版本差值仅供探索，区县参考界已转换至 WGS84，仅供参考。

## 杭州区县统计

在仓库根目录运行以下命令。脚本读取 backend/.env.local 或同名环境变量，直接从 MySQL 的 map_assets 读取栅格与区县界。remote 使用证书校验，local 使用本机 MySQL。

```shell
python -m pip install numpy rasterio pymysql
python backend/scripts/regional_stats.py remote
python backend/scripts/regional_stats.py remote --apply
```

适用版本为 hz-20261211。脚本使用与年度裁切相同的原始 DataV 边界，按像元中心分区。面积按半径 6371.0088 千米的球面逐行计算，平均变化为有效像元差值的算术平均。五类生态占比之和至少为 50% 且夜光增量至少为 0.5 的像元计入生态增亮面积。候选区按所属时段和登记主区县计数，跨区点仅计一次。

默认仅核算。加 --apply 后，在 12 期的区县汇总均与既有全市指标吻合时，事务更新 regional_stats 和 dataset_releases.regions_json，保留全市行。可重复运行。候选区仅在 2013—2024 对比期有发布记录。
