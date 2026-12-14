下面是一份完整的 `README.md`，直接复制到项目根目录即可。内容涵盖项目简介、功能特性、架构、部署方式、配置说明、GitHub Actions 构建、故障排查和许可证建议。

---

```markdown
# iptv-proxy

一个专为 **家庭 NAS（NanoPC T4 / RK3399 / Debian 11 arm64）** 设计的轻量 IPTV 代理服务。

它把不稳定的 **公网 IPv6 电视直播源** 转换为稳定的 **内网 HTTP 流**，让 TVBox 通过本地地址即可流畅观看，附带 Web 管理界面、使用历史记录、运营商 QoS 对抗和 RK3399 温控优化。

---

## 目录

- [背景与解决的问题](#背景与解决的问题)
- [核心功能](#核心功能)
- [架构](#架构)
- [快速开始](#快速开始)
  - [方式一：GitHub Actions 构建镜像（推荐）](#方式一github-actions-构建镜像推荐)
  - [方式二：本地构建](#方式二本地构建)
- [使用说明](#使用说明)
  - [Web 管理界面](#web-管理界面)
  - [TVBox 配置](#tvbox-配置)
- [配置项](#配置项)
- [RK3399 优化说明](#rk3399-优化说明)
- [项目结构](#项目结构)
- [故障排查](#故障排查)
- [与类似项目的区别](#与类似项目的区别)
- [许可证](#许可证)

---

## 背景与解决的问题

2024 年中之后，部分地区的移动宽带（如西安移动）对公网 IPv6 视频流加强了 QoS 限制，导致 TVBox 直连 `http://[2409:...]` 的直播源出现：

- 大量频道无法播放
- 播放几分钟后卡死
- 即使能播也频繁缓冲

`iptv-proxy` 的思路是：

```
TVBox ──内网 HTTP──> NAS:8880 (iptv-proxy) ──公网 IPv6──> 移动直播源
```

TVBox 不再直接连公网 IPv6，而是连 NAS 的内网地址，由 NAS 的稳定 IPv6 出口去拉流再转回内网。代理层同时做了随机参数、大缓冲区、超时重连等对抗措施，尽量恢复流畅观看体验。

**它不转码、不转封装、不做多用户鉴权**，只做最轻的 HTTP 流透明转发，CPU 占用极低，适合 7×24 跑在 ARM NAS 上。

---

## 核心功能

- **IPv6 直播流转发**：TVBox 访问内网地址，代理用 IPv6 拉公网源并原样转发
- **多源管理与自动切换**：Web UI 添加多个源，失败自动尝试下一个
- **使用历史记录**：SQLite 记录每次连接的 URL、状态、时间，Web UI 可查
- **Web 管理界面**（端口 8765）：添加/删除源、查看历史，浏览器直接访问
- **运营商 QoS 对抗**：随机 URL 参数、256KB 大缓冲区、5 秒超时重连、浏览器 UA 模拟
- **RK3399 硬件适配**：默认绑小核、吞吐不足临时升大核、温度监控动态调频、内存日志批量写盘
- **Docker 化部署**：GitHub Actions 构建 arm64 镜像，`docker load` 即用，`network_mode: host` 无 NAT 开销

---

## 架构

```
┌─────────┐     内网 HTTP       ┌──────────────────┐     公网 IPv6      ┌──────────────┐
│  TVBox  │ ──────────────────> │  iptv-proxy      │ ─────────────────> │  移动直播源   │
│         │ <────────────────── │  NAS:8880        │ <───────────────── │  2409:8087:… │
└─────────┘     流式转发         └──────────────────┘     拉流           └──────────────┘
                                        │
                                        │ 8765
                                        ▼
                                 ┌──────────────┐
                                 │  Web 管理界面 │
                                 │  浏览器访问   │
                                 └──────────────┘
```

- 代理服务：`0.0.0.0:8880`，TVBox 填 `http://NAS内网IP:8880`
- Web UI：`0.0.0.0:8765`，浏览器访问 `http://NAS内网IP:8765`
- 数据目录：`/data`，存放 `sources.json`、`history.db`、`proxy.log`

---

## 快速开始

### 方式一：GitHub Actions 构建镜像（推荐）

1. 将本项目上传到你的 GitHub 仓库
2. 推送到 `main` 分支，GitHub Actions 自动构建 `linux/arm64` 镜像
3. 在 Actions 页面下载构建产物 `iptv-proxy-arm64.tar`
4. 把 tar 文件传到 NAS，加载镜像：

```bash
docker load -i iptv-proxy-arm64.tar
docker images | grep iptv-proxy
```

5. 在 NAS 上创建部署目录并启动：

```bash
mkdir -p /docker/iptv-proxy/data
cd /docker/iptv-proxy

# 把 docker-compose.yml 放到当前目录
docker compose up -d
```

6. 访问 `http://NAS内网IP:8765` 添加直播源，TVBox 填 `http://NAS内网IP:8880`

### 方式二：docker run

docker run -d \
  --name iptv-proxy \
  --restart unless-stopped \
  --network host \
  -v /docker/iptv-proxy/data:/data \
  -e TZ=Asia/Shanghai \
  -e PROXY_PORT=8880 \
  -e WEB_PORT=8765 \
  --cap-add SYS_NICE \
  --device /sys/class/thermal:/sys/class/thermal:ro \
  --device /sys/devices/system/cpu:/sys/devices/system/cpu:rwm \
  --tmpfs /tmp \
  ghcr.io/molodye/iptv-proxy:latest

---

## 使用说明

### Web 管理界面

浏览器访问 `http://NAS内网IP:8765`：

- **添加直播源**：输入 IPv6 直播源 URL，点击添加
- **当前直播源**：查看已添加的源，可删除
- **使用记录**：查看最近 200 条连接记录（URL、状态、时间）

状态说明：

| 状态 | 含义 |
|---|---|
| `started` | TVBox 开始连接 |
| `stopped` | 正常结束 |
| `failed: …` | 连接失败，附带原因 |

### TVBox 配置

在 TVBox 的直播源地址栏填写：

```
http://NAS内网IP:8880
```

例如 NAS 内网 IP 是 `192.168.1.100`：

```
http://192.168.1.100:8880
```

TVBox 会向代理发起请求，代理按 `sources.json` 中的顺序尝试拉流并转发。

> 注意：代理目前对每个连接取 `sources.json` 的第一个源。如需多频道分别对应不同源，可在 Web UI 中调整源顺序，或扩展代码按路径分流。

---

## 配置项

通过环境变量配置（`docker-compose.yml` 中已预设）：

| 变量 | 默认值 | 说明 |
|---|---|---|
| `PROXY_PORT` | `8880` | 代理服务监听端口 |
| `WEB_PORT` | `8765` | Web UI 监听端口 |
| `TZ` | `Asia/Shanghai` | 时区 |

数据文件：

| 路径 | 说明 |
|---|---|
| `/data/sources.json` | 直播源列表（JSON 数组） |
| `/data/history.db` | SQLite 使用历史 |
| `/data/proxy.log` | 代理日志（内存缓冲，5 分钟批量写盘） |

`sources.json` 示例：

```json
[
  "http://[2409:8087:5e09:24::4]:6610/PLTV/88888888/224/3221226150/index.m3u8",
  "http://[2409:8087:1e03:21::4]:6610/PLTV/88888888/224/3221225660/index.m3u8"
]
```

---

## RK3399 优化说明

本项目针对 NanoPC T4 / RK3399 做了以下优化：

1. **小核优先**：默认绑定 CPU0-3（A53 小核），降低温度与功耗
2. **按需升大核**：检测到吞吐不足时临时绑定 CPU4-5 运行 1 秒，随后自动回到小核
3. **温度监控**：每 5 秒读取 `/sys/class/thermal/thermal_zone0/temp`
   - >75°C：限制大核最大频率到 1.416GHz
   - <65°C：恢复 1.8GHz
4. **磁盘 I/O 优化**：日志先写内存缓冲，每 5 分钟批量追加到 `/data/proxy.log`，减少 eMMC/SD 卡写入
5. **大缓冲区**：256KB 读缓冲，抵抗 IPv6 链路抖动
6. **Host 网络**：`network_mode: host` 避免 Docker NAT 开销

> 容器需要访问 `/sys/class/thermal` 和 `/sys/devices/system/cpu` 才能做温度与频率控制，`docker-compose.yml` 中已通过 `devices` 挂载。若宿主机权限不足，温度控制会静默跳过，不影响代理核心功能。

---

## 项目结构

```
iptv-proxy/
├── .github/
│   └── workflows/
│       └── build-arm64.yml      # GitHub Actions 构建 arm64 镜像
├── Cargo.toml                   # Rust 依赖
├── Dockerfile                   # 多阶段构建 arm64 镜像
├── docker-compose.yml           # Host 网络部署
├── config/
│   └── sources.json             # 直播源示例
└── src/
    ├── main.rs                  # 入口：监听、并发控制、启动子任务
    ├── affinity.rs              # CPU 亲和性（小核/大核绑定）
    ├── thermal.rs               # 温度监控与动态调频
    ├── logger.rs                # 内存日志缓冲 + 批量写盘
    ├── db.rs                    # SQLite 历史记录
    ├── proxy.rs                 # HTTP 流代理核心
    └── web.rs                   # Axum Web 管理界面
```

---

## 故障排查

### 1. TVBox 连不上代理

- 确认代理容器运行：`docker ps | grep iptv-proxy`
- 确认端口监听：`ss -tlnp | grep 8880`
- 从同一内网另一台设备测试：`curl -v http://NAS内网IP:8880`

### 2. 代理连不上 IPv6 源

在 NAS 上测试 IPv6 出口：

```bash
curl -6 -I "http://[2409:8087:5e09:24::4]:6610/PLTV/88888888/224/3221226150/index.m3u8"
```

- 返回 `200` / `302`：NAS IPv6 正常
- 超时/拒绝：检查 NAS 是否有全局 IPv6 地址、路由器是否放行 IPv6

### 3. 播放卡顿

- 在 Web UI 查看使用记录，确认是否频繁 `failed: stream timeout`
- 尝试在 Web UI 中调整源顺序，把更稳定的源放前面
- 检查 NAS 温度：`cat /sys/class/thermal/thermal_zone0/temp`
- 查看日志：`tail -f /docker/iptv-proxy/data/proxy.log`

### 4. 容器无法控制 CPU 频率

- 确认 `docker-compose.yml` 中 `devices` 挂载了 `/sys/devices/system/cpu` 和 `/sys/class/thermal`
- 确认容器有 `SYS_NICE` capability
- 部分内核可能限制容器内写 `scaling_max_freq`，此时温度控制会静默跳过，代理转发不受影响

### 5. GitHub Actions 构建失败

- 确认 `.github/workflows/build-arm64.yml` 在仓库根目录的 `.github/workflows/` 下
- 确认仓库 Settings → Actions → General 中允许 Actions 运行
- 查看 Actions 日志，常见问题是 `Cargo.toml` 依赖版本或 `Dockerfile` 路径错误

---

## 与类似项目的区别

| 项目 | 定位 | 与 iptv-proxy 的差异 |
|---|---|---|
| **Tuliprox** | 多用户 IPTV 网关（Rust） | 功能重：Xtream 兼容、EPG、多用户权限、连接池；适合多用户共享，不是单 TVBox 轻量代理 |
| **iptv-api / iptv-wqs** | 直播源采集与测速平台 | 解决“源从哪来、源质量筛选”，不做本地 IPv6 流代理 |
| **MediaFlow Proxy** | 通用流媒体代理 | 支持 HLS/DASH/Xtream，功能泛，不针对 IPv6 直播 QoS 卡顿 |
| **TVGate** | OpenWrt IPTV 转发工具 | OpenWrt 生态，非 ARM NAS 专用 Rust 轻量代理 |
| **iptv-proxy** | 单用户家庭 IPv6 直播代理 | 极简、抗移动 QoS、RK3399 温控、Web 管理 + 历史记录 |

---

## 许可证

建议使用 **MIT License**。如果你计划开源到 GitHub，可在仓库根目录添加 `LICENSE` 文件，内容为 MIT 许可证文本。

---

## 致谢

- [Tokio](https://tokio.rs/) — 异步运行时
- [Axum](https://github.com/tokio-rs/axum) — Web 框架
- [Rusqlite](https://github.com/rusqlite/rusqlite) — SQLite 绑定
- 以及所有为家庭 IPTV 体验努力的开源项目
```

---

把这份 `README.md` 放到项目根目录即可。如果后续你调整了端口、源选择逻辑或增加了新功能，对应更新“配置项”和“使用说明”两节就行。
