# RustBan

面向团队协同的轻量级 SaaS 看板系统（类似 Trello / Linear），强调高并发下的数据一致性与多端实时同步。

## 核心特性

-   **团队协同** — 多组织、多成员，基于角色的权限控制
-   **看板管理** — Board / List / Card 三级结构，完整 CRUD
-   **拖拽排序** — 浮点取中值算法，拖拽只更新 1 行，无需批量重排
-   **实时同步** — Outbox + Redis Pub/Sub + WebSocket，同组织内所有在线用户即时看到变更
-   **JWT 认证** — Access Token + Refresh Token，支持 Silent Refresh 自动续期
-   **卡片扩展** — 标签、负责人分配、评论

## 技术栈

| 层级         | 技术                                                       |
| ------------ | ---------------------------------------------------------- |
| 后端         | Rust (Axum 0.8 + SQLx 0.9 + PostgreSQL 16 + Redis 7)      |
| 前端         | Next.js 16 + React 19 + TypeScript + Tailwind CSS 4        |
| 状态管理     | Zustand                                                    |
| 拖拽         | @dnd-kit                                                   |
| UI 组件      | Radix UI + lucide-react                                    |
| 实时通信     | WebSocket + Redis Pub/Sub + Outbox 模式                    |
| 基础设施     | Docker Compose (PostgreSQL + Redis)                        |

## 快速开始

### 前置要求

-   [Rust](https://www.rust-lang.org/tools/install) (stable)
-   [Node.js](https://nodejs.org/) 18+ + [pnpm](https://pnpm.io/installation)
-   [Docker](https://www.docker.com/) + Docker Compose
-   [sqlx-cli](https://crates.io/crates/sqlx-cli) (`cargo install sqlx-cli`)

### 1. 启动依赖服务

```bash
docker compose up -d
```

启动 PostgreSQL 16 和 Redis 7。

### 2. 配置环境变量

```bash
cd backend
cp .env.example .env
# 修改 JWT_SECRET 为足够长的随机字符串
```

### 3. 运行数据库迁移

```bash
cd backend
sqlx migrate run
```

### 4. 启动后端

```bash
cd backend
cargo run
# 访问 http://localhost:8080/health 确认启动成功
```

### 5. 启动前端

```bash
cd frontend
pnpm install
pnpm dev
# 访问 http://localhost:3000
```

## 目录结构

```
RustBan/
├── backend/                    # Rust 后端
│   ├── src/
│   │   ├── main.rs             # 入口：启动服务器、注册路由
│   │   ├── config.rs           # 环境变量配置
│   │   ├── state.rs            # 应用状态 (PgPool + Redis + RealtimeHub)
│   │   ├── error.rs            # 统一错误类型
│   │   ├── db.rs               # 数据库连接池
│   │   ├── routes/             # HTTP handlers (Axum)
│   │   │   ├── auth.rs         # 注册/登录/刷新/登出
│   │   │   ├── organizations.rs
│   │   │   ├── boards.rs
│   │   │   ├── lists.rs
│   │   │   ├── cards.rs
│   │   │   ├── comments.rs
│   │   │   └── labels.rs
│   │   ├── service/            # 业务逻辑 (事务 + Outbox 事件)
│   │   ├── repository/         # 数据库操作 (SQLx, 泛型 Executor)
│   │   ├── domain/             # 领域模型 + 排序算法
│   │   ├── auth/               # JWT 创建/验证 + 密码哈希 + Refresh 家族
│   │   ├── outbox/             # Outbox dispatcher (轮询 → Redis Pub/Sub)
│   │   ├── realtime/           # WebSocket hub + Redis subscriber
│   │   ├── middleware/         # 认证中间件
│   │   └── dto/                # 请求/响应数据结构
│   └── migrations/             # SQLx 迁移 (13 个)
├── frontend/                   # Next.js 前端
│   └── src/
│       ├── app/
│       │   ├── login/          # 登录页
│       │   ├── register/       # 注册页
│       │   └── (app)/          # 已认证路由组
│       │       ├── layout.tsx  # Sidebar + TopBar + 内容区
│       │       └── boards/
│       │           ├── page.tsx         # 看板列表
│       │           └── [id]/page.tsx    # 看板详情 (画布)
│       ├── components/
│       │   ├── board/          # 看板画布 / 列 / 卡片 / 侧边栏
│       │   ├── layout/         # 全局 TopBar
│       │   └── ui/             # 通用 UI 组件 (13 个)
│       ├── stores/             # Zustand stores (auth + board)
│       └── lib/                # API 客户端 / WebSocket / 类型 / 工具
├── docs/                       # 文档
└── docker-compose.yml          # PostgreSQL + Redis
```

## API 概览

| 端点                                | 说明                          |
| ----------------------------------- | ----------------------------- |
| `GET  /health`                      | 健康检查                      |
| `POST /api/v1/auth/register`        | 用户注册                      |
| `POST /api/v1/auth/login`           | 用户登录                      |
| `POST /api/v1/auth/refresh`         | 刷新 Access Token             |
| `POST /api/v1/auth/logout`          | 登出（令牌吊销）              |
| `GET  /api/v1/auth/me`              | 当前用户信息                  |
| `GET  /api/v1/organizations`        | 列出我的组织                  |
| `POST /api/v1/organizations`        | 创建组织                      |
| `POST /api/v1/organizations/join`   | 通过 slug 加入组织            |
| `GET  /api/v1/organizations/:id/members` | 组织成员列表              |
| `GET  /api/v1/organizations/:id/boards`  | 组织下看板列表            |
| `POST /api/v1/organizations/:id/boards`  | 创建看板                  |
| `GET  /api/v1/boards/:id`           | 看板详情                      |
| `PATCH /api/v1/boards/:id`          | 更新看板                      |
| `DELETE /api/v1/boards/:id`         | 删除看板                      |
| `POST /api/v1/boards/:id/lists`     | 创建列表                      |
| `GET  /api/v1/lists/:id`            | 列表详情                      |
| `PATCH /api/v1/lists/:id`           | 更新列表                      |
| `DELETE /api/v1/lists/:id`          | 删除列表                      |
| `POST /api/v1/lists/:id/move`       | 移动列表（排序）              |
| `POST /api/v1/lists/:id/cards`      | 创建卡片                      |
| `GET  /api/v1/cards/:id`            | 卡片详情                      |
| `PATCH /api/v1/cards/:id`           | 更新卡片                      |
| `DELETE /api/v1/cards/:id`          | 删除卡片                      |
| `POST /api/v1/cards/:id/move`       | 移动卡片（跨列/排序）         |
| `GET  /api/v1/ws?token=xxx`         | WebSocket 实时连接            |

## 架构设计

### 后端分层

```
routes/        → HTTP handlers (Axum)
service/       → 业务逻辑 (事务 + Outbox 事件写入)
repository/    → 数据库操作 (SQLx, 泛型 Executor 支持事务复用)
domain/        → 领域模型 + 纯函数 (排序算法)
```

**关键模式**：

-   **泛型 Executor** — repository 函数接受 `impl Executor<'_, Database = Postgres>`，同一套代码可用于连接或事务
-   **Outbox 模式** — 业务变更与 outbox_events 在同一 PostgreSQL 事务中提交，保证事件不丢失
-   **乐观锁** — 所有更新带 `WHERE version = $N`，防止并发覆盖
-   **多租户** — organization_id 行级隔离，service 层校验成员权限

### 实时同步

```
PostgreSQL 事务提交
    ↓
outbox_events 表 (status='pending')
    ↓  dispatcher worker 每 200ms 轮询
Redis PUBLISH "org:{org_id}:events"
    ↓  subscriber PSUBSCRIBE org:*:events
RealtimeHub (内存中 WebSocket 连接注册表)
    ↓  广播给该 org 所有在线 WebSocket 连接
前端 useRealtimeSync → applyEvent → Zustand store 就地更新
```

### 拖拽排序

使用**浮点取中值**避免批量重排：

-   每张卡片 `position` 为 `f64`，初始间距 `GAP = 65536.0`
-   拖拽只更新 1 行：`new_position = (prev + next) / 2.0`
-   间距 < 1e-6 时触发 rebalance（极罕见）
-   使用 PostgreSQL advisory lock 序列化并发的卡片/列表移动

## 数据库

12 张表，UUID v7 主键，统一软删除 (`deleted_at`)：

```
users                     # 用户
organizations             # 组织
organization_members      # 组织成员 (owner/member)
boards                    # 看板
lists                     # 列表
cards                     # 卡片
labels                    # 标签
card_labels               # 卡片-标签关联
card_assignees            # 卡片-负责人关联
card_comments             # 评论
outbox_events             # 实时事件 (BIGSERIAL, 部分索引 WHERE status='pending')
```

## 开发进度

-   [x] 阶段 0：项目脚手架 (Docker + 迁移 + 项目结构)
-   [x] 阶段 1：认证模块 (注册/登录/JWT/组织)
-   [x] 阶段 2：看板核心 (Board / List / Card CRUD + 排序)
-   [x] 阶段 3：卡片扩展 (标签 / 负责人 / 评论)
-   [x] 阶段 4：实时同步 (Outbox + Redis Pub/Sub + WebSocket)
-   [x] 阶段 5：前端 (Next.js 看板界面 + 拖拽 + 乐观更新)

## License

MIT
