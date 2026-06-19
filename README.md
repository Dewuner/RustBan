# RustBan

面向团队协同的轻量级 SaaS 看板系统（类似 Trello / Linear），强调高并发下的数据一致性与多端实时同步。

## 技术栈

- **后端**：Rust（Axum + SQLx + PostgreSQL + Redis）
- **前端**：Next.js + WebSocket（阶段 5 引入）
- **架构**：Monorepo，后端单 crate 分层（routes → service → repository → domain）

## 目录结构

```
RustBan/
├── backend/        # Rust 后端
├── frontend/       # Next.js 前端（阶段 5）
└── docker-compose.yml
```

## 本地开发

### 1. 启动依赖（PostgreSQL + Redis）

```bash
docker compose up -d
```

### 2. 配置环境变量

```bash
cd backend
cp .env.example .env
```

### 3. 运行数据库迁移

```bash
sqlx migrate run
```

### 4. 启动后端

```bash
cargo run
```

访问健康检查：<http://localhost:8080/health>

## 开发进度

- [x] 阶段 0：项目脚手架
- [ ] 阶段 1：认证模块（用户 / 组织 / JWT）
- [ ] 阶段 2：看板核心（Board / List / Card）
- [ ] 阶段 3：卡片扩展（标签 / 负责人 / 评论）
- [ ] 阶段 4：实时同步（Outbox + Redis Pub/Sub + WebSocket）
- [ ] 阶段 5：前端（Next.js 看板界面）
