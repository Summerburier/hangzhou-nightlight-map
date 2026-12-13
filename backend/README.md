# 杭州夜光本地部署

复制 [.env.example](.env.example) 为 .env.local 后配置数据库。远程连接需提供与服务器匹配的 CA 证书。仓库不包含生产数据库、原始资料和部署凭据。

在项目根目录的 PowerShell 中运行。当前机器已初始化 MySQL 8.4.11，未注册开机服务。

在 `backend/.env.local` 只需修改 `DB_TARGET`，保存后重启后端。两个数据库相互独立，切换不会同步数据，连接失败也不会自动切换。PowerShell 中设置的同名环境变量优先。

| DB_TARGET | 连接配置 | 用途 |
|---|---|---|
| remote | DATABASE_URL | 默认，服务器 MySQL，保留 atlas-ca.pem |
| local | LOCAL_DATABASE_URL | 本机 MySQL |

1. 仅在 local 模式且本机 3306 未启动时，运行 `./backend/start-mysql.ps1`，等待 MySQL 就绪。
2. 终端一：`cd backend; cargo run`（监听 127.0.0.1:3000，自动迁移）。
3. 终端二：`cd frontend; npm run dev -- --host 127.0.0.1 --port 5173`，访问 http://127.0.0.1:5173 。
4. 数据已发布。新部署或更新时，在 backend 目录执行 `python -m pip install numpy rasterio pillow "pymysql[rsa]"`，确保运行后端的 Python 支持 `python -I` 加载上述依赖。将随机密钥 IMPORT_TOKEN（至少 24 个字符）写入 backend/.env.local，配置 DATABASE_URL 为单行无引号连接串。打开 http://localhost:5173/manage 输入密钥，上传原始 12 月 11 日交接 ZIP（221 个文件，100 MB 以内）。服务端通过标准输入接收压缩包，不读取项目 data 文件夹。仅上传可信文件，先备份 atlas，整包会替换该版本及手动编辑。
5. 停止前后端后，在 backend 目录运行 `& ./data/mysql-8.4.11-winx64/bin/mysqladmin.exe "--defaults-file=$pwd/data/mysql-db/admin.cnf" shutdown`。

不要提交或分享 .env.local、data/mysql-db（含管理员凭据 admin.cnf）或完整运行目录。新机器需另装 MySQL 8.4，建 utf8mb4 数据库 atlas，给本机应用账号该库迁移和读写权限，按 .env.example 配置 .env.local，再执行迁移和首次导入。集成测试使用 sqlx::test，须另提供有创建测试数据库权限的 DATABASE_URL。

地图 API 从 MySQL 读取。map_assets 保存原件及发布的 PNG、GeoJSON、统计表，candidate_months 保存 504 条月度观测。/manage 可查看交接表、下载原件、编辑候选区名称与说明、上传完整交接包。编辑不改变归档原件。管理接口仅用于本机同源代理，不要公开服务或密钥。土地覆盖图是降采样预览，年度网格与月度网格分别按各自范围定位，月度点查读取 MySQL 中的 grid.json 与 grid-行号.json。月度使用重建值；候选区及生态关系仅对应 2013–2024。跨版本差值仅供探索，区县参考界未经正式纠偏。
