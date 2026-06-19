# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

RustBan 是面向团队协同的轻量级 SaaS 看板系统（类似 Trello/Linear），强调高并发数据一致性与多端实时同步。

**技术栈**：Rust (Axum + SQLx + PostgreSQL + Redis) + Next.js + WebSocket

## 常用命令

### 后端 (Rust)

```bash
cd backend
cargo run              # 启动开发服务器 (localhost:8080)
cargo build            # 编译
cargo test             # 运行测试
cargo clippy           # Lint
cargo fmt              # 格式化
```

### 前端 (Next.js)

```bash
cd frontend
pnpm install           # 安装依赖
pnpm dev               # 启动开发服务器 (localhost:3000)
pnpm build             # 构建生产版本
pnpm lint              # ESLint 检查
```

### 数据库

```bash
cd backend
sqlx migrate run       # 运行迁移
sqlx migrate revert    # 回滚迁移
```

### Docker (PostgreSQL + Redis)

```bash
docker compose up -d   # 启动依赖服务
docker compose down    # 停止
```

## 架构设计

### 后端分层

```
routes/        → HTTP handlers (Axum)
service/       → 业务逻辑 (事务 + Outbox 事件)
repository/    → 数据库操作 (SQLx, 泛型 Executor)
domain/        → 领域模型 + 纯函数 (ordering)
```

**关键模式**：
- **泛型 Executor**：repository 函数接受 `impl Executor<'_, Database = Postgres>`，支持事务复用
- **Outbox 模式**：业务变更 + outbox_events 在同一 PostgreSQL 事务，保证原子性
- **乐观锁**：version 字段防止并发更新冲突
- **多租户**：organization_id 行级隔离，service 层校验成员权限

### 实时同步

```
PostgreSQL 事务提交
    ↓
outbox_events 表 (pending)
    ↓  (dispatcher worker 每 200ms 轮询)
Redis PUBLISH "org:{org_id}:events"
    ↓  (subscriber PSUBSCRIBE org:*:events)
WebSocket 广播给该 org 所有在线连接
```

### 前端状态管理

- **zustand**：auth store (认证) + board store (看板数据)
- **乐观更新**：拖拽等操作先更新 UI，异步调 API，失败回滚
- **WebSocket**：useRealtimeSync hook 监听事件，applyEvent 更新 store

### 拖拽排序算法

使用**浮点取中值**避免批量重排：
- 每张卡片 position 是 f64，初始间距 GAP=65536.0
- 拖拽只更新 1 张卡：new_position = (prev + next) / 2.0
- 间距 < 1e-6 时触发 rebalance（极罕见）

## 关键依赖版本

- **Axum 0.8**：路径参数用 `{id}` 不是 `:id`
- **SQLx 0.9**：必须用 inline SQL 字符串（`r#"..."#`），不能 `format!()` 拼接
- **jsonwebtoken 10**：需要 `rust_crypto` feature
- **pnpm 11.1.0**：build 审批配置在 `frontend/pnpm-workspace.yaml`（`onlyBuiltDependencies` + `allowBuilds: true`），不在 package.json。若 `pnpm dev` 报 `ERR_PNPM_IGNORED_BUILDS`，跑 `pnpm rebuild sharp unrs-resolver` 清除 ignored 状态（`.npmrc` 的 `verify-deps-before-run=false` 在 11.1.0 已不足以绕过 deps check）

## 环境变量

后端 `.env`（从 `.env.example` 复制）：
```bash
DATABASE_URL=postgres://rustban:rustban@localhost:5432/rustban
REDIS_URL=redis://localhost:6379/0
JWT_SECRET=<足够长的随机字符串>
JWT_ACCESS_TTL_SECONDS=900
JWT_REFRESH_TTL_SECONDS=604800
RUST_LOG=rustban=debug,tower_http=debug,sqlx=warn
```

## 数据库 Schema

12 张表，UUID v7 主键，软删除 (deleted_at)：
- users, organizations, organization_members
- boards, lists, cards
- labels, card_labels, card_assignees, card_comments
- outbox_events (BIGSERIAL, 部分索引 WHERE status='pending')

## API 路由

```
/api/v1/auth/*         # 注册/登录/刷新/登出
/api/v1/organizations  # 组织 CRUD + 成员管理
/api/v1/boards/*       # 看板 CRUD
/api/v1/lists/*        # 列表 CRUD + 移动
/api/v1/cards/*        # 卡片 CRUD + 移动 + 标签/负责人/评论
/api/v1/ws             # WebSocket (query param ?token=xxx)
```
