# 地图自动更新

服务器的 `map-update.timer` 每次检查结束两分钟后再次检查 GitHub 的 `main`。只有推送到远端的提交才会发布。连续推送时部署最新版本，文档改动跳过构建。

## 运行环境

脚本针对已有的 Ubuntu 部署。Nginx 静态目录为 `/var/www/map/frontend`，`map-backend.service` 从 `/var/www/map/backend/target/release/backend` 启动，工作目录为 `/var/www/map/backend`，服务监听本机 3000 端口。

以 ecs-user 运行，需具备重启 map-backend.service 的非交互式 sudo 权限。需要 Git、curl、flock、GNU tar、Rust 和 Node.js。使用 nvm 时需设置默认 Node 版本。

部署状态保存在 `~/.local/share/map-deploy`。其中 `frontend.env` 存放浏览器端天地图配置，文件权限设为 600。不要在其中放入后端密钥。运行时继续使用服务器后端目录原有的 .env.local 和 CA 证书。

## 安装和维护

在脚本所在目录运行以下命令。首次部署前先准备上述目录和配置，并确认服务可用。

```bash
sudo install -m 755 update.sh /usr/local/bin/map-update
sudo install -m 644 map-update.service map-update.timer /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now map-update.timer
sudo systemctl start map-update.service
```

查看计划、构建日志与已部署提交。

```bash
systemctl list-timers map-update.timer
sudo journalctl -u map-update.service -n 50 --no-pager
cat ~/.local/share/map-deploy/deployed
```

手动检查使用 `sudo systemctl start map-update.service`。暂停后续检查使用 `sudo systemctl disable --now map-update.timer`。更新脚本本身需要手动重新安装。

## 发布边界

前端先复制带哈希的静态资源，再替换入口页面。后端编译成功后才替换二进制并重启。脚本通过地图目录接口检查服务，检查失败时尝试恢复上一版入口和二进制。数据库迁移不会自动撤销，涉及数据库结构的提交请提前备份并保持向后兼容。

主分支提交会在服务器执行构建，请限制主分支写入权限。常规回退使用 git revert 并推送，脚本默认拒绝非快进历史。
