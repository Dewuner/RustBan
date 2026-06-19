# P0 并发与健壮性修复 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 修复 RustBan 后端 4 个 P0 级并发/健壮性缺陷：WebSocket 无背压、Hub 死连接泄漏、拖拽并发 position 碰撞、Redis subscriber 断开后实时同步永久失效。

**Architecture:** 三个互相独立的改动单元（WebSocket 生命周期重写、拖拽 advisory lock 串行化、subscriber 自动重连），每个单元独立编译、独立提交、独立验证。Task 1（WS+Hub）因 EventSender 类型变更会波及 realtime 模块三个文件，必须在同一 task 内一次改完。

**Tech Stack:** Rust + Axum 0.8 + SQLx 0.9 + tokio mpsc + DashMap + PostgreSQL advisory lock

## Global Constraints

- Rust edition 2024，工具链严格遵循：`cargo add`（不手编 Cargo.toml）、`cargo fmt`、`cargo clippy`
- SQLx 0.9：必须用 inline SQL 字符串字面量 `r#"..."#`，禁止 `format!()` 拼接
- Axum 0.8：路径参数 `{id}`；`Message::Text/ Ping/ Pong` 接受 `Utf8Bytes`/`Bytes`，用 `.into()` 转换
- 每个改动单元结束必须 `cargo check` 通过 + `cargo clippy` 无新告警 + `cargo test` 通过
- 不改 API 契约、不改前端，纯后端内部加固

---

## File Structure

| 文件 | 改动 | 职责 |
|---|---|---|
| `backend/src/realtime/hub.rs` | 重写 | bounded sender + 连接级清理 + 背压踢出 |
| `backend/src/realtime/ws.rs` | 重写 handle_connection | bounded channel + Ping 心跳 + 接收错误处理 + 显式 remove |
| `backend/src/realtime/subscriber.rs` | 重写 | 自动重连循环 + 广播 Arc<OutboxEvent> |
| `backend/src/main.rs` | 微调 | subscriber spawn 适配新签名 |
| `backend/src/repository/mod.rs` | 新增函数 | `advisory_xact_lock` 通用 helper |
| `backend/src/service/cards.rs` | 改 move_card | 读移入事务 + 加锁 + 去冗余查询 |
| `backend/src/service/lists.rs` | 改 move_list | 同上 |
| `backend/migrations/20260619000001_add_position_indexes.sql` | 新建 | `(list_id,position)` / `(board_id,position)` 部分索引 |

---

## Task 1: WebSocket 生命周期与背压重写（修复 P0-1 无背压 / P0-2 死连接泄漏 / P1-3 接收错误 / P1-4 无心跳）

**Files:**
- Modify: `backend/src/realtime/hub.rs`（全文件重写）
- Modify: `backend/src/realtime/ws.rs`（全文件重写）
- Modify: `backend/src/realtime/subscriber.rs`（broadcast 改 Arc，详见 Task 3 完整重写，本 task 仅改 broadcast 参数类型）
- Test: `backend/src/realtime/hub.rs`（内联 #[cfg(test)] 模块）

**Interfaces:**
- Produces: `EventSender = mpsc::Sender<Arc<OutboxEvent>>`（bounded）；`RealtimeHub::add(org_id, conn_id, tx)`、`RealtimeHub::remove(org_id, conn_id)`、`RealtimeHub::broadcast(org_id, Arc<OutboxEvent>)`

- [ ] **Step 1: 重写 `hub.rs`**

```rust
use std::sync::Arc;

use dashmap::DashMap;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::repository::outbox::OutboxEvent;

/// 每条 WebSocket 连接的事件发送端（bounded，带背压）。
pub type EventSender = mpsc::Sender<Arc<OutboxEvent>>;

/// 全局实时连接表：organization_id → 该 org 当前所有连接（conn_id + 发送端）。
/// 由 Redis 订阅 task 收到事件后广播。
#[derive(Clone, Default)]
pub struct RealtimeHub {
    map: Arc<DashMap<Uuid, Vec<(Uuid, EventSender)>>>,
}

impl RealtimeHub {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册一条连接到某组织。conn_id 由调用方生成（连接级唯一，跨 org 共享）。
    pub fn add(&self, org_id: Uuid, conn_id: Uuid, tx: EventSender) {
        self.map.entry(org_id).or_default().push((conn_id, tx));
    }

    /// 移除某组织下指定连接（连接关闭时调用，立即回收资源）。
    pub fn remove(&self, org_id: Uuid, conn_id: Uuid) {
        if let Some(mut senders) = self.map.get_mut(&org_id) {
            senders.retain(|(cid, _)| *cid != conn_id);
        }
    }

    /// 将事件广播给某组织的全部连接：
    /// - channel 满（慢客户端）→ 踢出该连接，保护其他连接与进程内存；
    /// - channel 已关闭（连接已断）→ 清理。
    pub fn broadcast(&self, org_id: Uuid, event: Arc<OutboxEvent>) {
        if let Some(mut senders) = self.map.get_mut(&org_id) {
            senders.retain(|(_, tx)| match tx.try_send(event.clone()) {
                Ok(()) => true,
                Err(mpsc::error::TrySendError::Full(_)) => {
                    tracing::warn!("WS 连接背压已满，踢出慢客户端 org={org_id}");
                    false
                }
                Err(mpsc::error::TrySendError::Closed(_)) => false,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn make_event() -> OutboxEvent {
        OutboxEvent {
            id: 1,
            organization_id: Uuid::now_v7(),
            aggregate_type: "card".into(),
            aggregate_id: Uuid::now_v7(),
            event_type: "card.created".into(),
            payload: serde_json::Value::Null,
            created_at: Utc::now(),
        }
    }

    #[tokio::test]
    async fn broadcast_removes_closed_connection() {
        let hub = RealtimeHub::new();
        let org = Uuid::now_v7();
        let conn = Uuid::now_v7();
        let (tx, rx) = mpsc::channel::<Arc<OutboxEvent>>(8);
        drop(rx); // 模拟接收端关闭（连接断开）
        hub.add(org, conn, tx);
        hub.broadcast(org, Arc::new(make_event()));
        let remaining = hub.map.get(&org).map_or(0, |v| v.len());
        assert_eq!(remaining, 0, "已关闭的连接应在广播时被清理");
    }

    #[tokio::test]
    async fn broadcast_removes_full_connection() {
        let hub = RealtimeHub::new();
        let org = Uuid::now_v7();
        let conn = Uuid::now_v7();
        let (tx, _rx) = mpsc::channel::<Arc<OutboxEvent>>(2);
        let ev = Arc::new(make_event());
        tx.try_send(ev.clone()).unwrap();
        tx.try_send(ev.clone()).unwrap(); // channel 已满
        hub.add(org, conn, tx);
        hub.broadcast(org, ev); // 再投递 → Full → 踢出
        let remaining = hub.map.get(&org).map_or(0, |v| v.len());
        assert_eq!(remaining, 0, "背压满的连接应被踢出");
    }

    #[tokio::test]
    async fn remove_drops_only_target_connection() {
        let hub = RealtimeHub::new();
        let org = Uuid::now_v7();
        let conn1 = Uuid::now_v7();
        let conn2 = Uuid::now_v7();
        let (tx1, _rx1) = mpsc::channel::<Arc<OutboxEvent>>(8);
        let (tx2, _rx2) = mpsc::channel::<Arc<OutboxEvent>>(8);
        hub.add(org, conn1, tx1);
        hub.add(org, conn2, tx2);
        hub.remove(org, conn1);
        let senders = hub.map.get(&org).unwrap();
        assert_eq!(senders.len(), 1);
        assert_eq!(senders[0].0, conn2);
    }
}
```

- [ ] **Step 2: 重写 `ws.rs`**

```rust
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::jwt;
use crate::error::AppError;
use crate::repository::organizations;
use crate::state::AppState;

/// 每条连接的事件缓冲上限：超过即视为慢客户端，广播时踢出，避免 OOM。
const WS_CHANNEL_CAP: usize = 256;
/// 心跳间隔：短于常见 LB/代理的空闲超时（通常 60s），防止连接被静默掐断。
const WS_HEARTBEAT_SECS: u64 = 25;

#[derive(Deserialize)]
pub struct WsParams {
    pub token: String,
}

/// WebSocket 升级端点：通过 query 参数 `?token=<access_token>` 鉴权。
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(params): Query<WsParams>,
) -> Result<Response, AppError> {
    let claims = jwt::verify(&params.token, &state.config.jwt_secret)
        .map_err(|_| AppError::Unauthorized)?;
    if claims.typ != jwt::TYPE_ACCESS {
        return Err(AppError::Unauthorized);
    }
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    let orgs = organizations::list_for_user(&state.pg, user_id).await?;
    let org_ids: Vec<Uuid> = orgs.iter().map(|o| o.id).collect();

    Ok(ws.on_upgrade(move |socket| handle_connection(socket, state, org_ids)))
}

async fn handle_connection(socket: WebSocket, state: AppState, org_ids: Vec<Uuid>) {
    let (tx, mut rx) = tokio::sync::mpsc::channel(WS_CHANNEL_CAP);
    let conn_id = Uuid::now_v7();
    for org_id in &org_ids {
        state.hub.add(*org_id, conn_id, tx.clone());
    }
    tracing::info!("WebSocket 连接建立，订阅 {} 个组织", org_ids.len());

    let (mut sender, mut receiver) = socket.split();
    let mut heartbeat = tokio::time::interval(Duration::from_secs(WS_HEARTBEAT_SECS));
    // 首次 tick 立即触发，跳过以免连接刚建立就发 Ping。
    heartbeat.tick().await;

    loop {
        tokio::select! {
            // 事件到达 → 推送给客户端
            Some(event) = rx.recv() => {
                match serde_json::to_string(event.as_ref()) {
                    Ok(json) => {
                        if sender.send(Message::Text(json.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => tracing::error!("WS 事件序列化失败: {e}"),
                }
            }
            // 客户端消息（心跳 / 关闭）
            msg = receiver.next() => {
                match msg {
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    Some(Ok(Message::Ping(p))) => {
                        if sender.send(Message::Pong(p)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(_)) => {}
                }
            }
            // 周期心跳，保持连接活跃
            _ = heartbeat.tick() => {
                if sender.send(Message::Ping(Vec::<u8>::new().into())).await.is_err() {
                    break;
                }
            }
        }
    }

    // 连接结束：从所有订阅的 org 移除本连接的 sender，立即回收
    for org_id in &org_ids {
        state.hub.remove(*org_id, conn_id);
    }
    tracing::info!("WebSocket 连接关闭");
}
```

- [ ] **Step 3: 临时适配 `subscriber.rs` 的 broadcast 调用（Task 3 会完整重写此文件）**

将 `realtime/subscriber.rs:31` 的 `hub.broadcast(org_id, event);` 改为 `hub.broadcast(org_id, Arc::new(event));`，并在文件顶部加 `use std::sync::Arc;`。其余保持不变。

- [ ] **Step 4: 编译验证**

Run: `cd /home/dewuner/project/RustBan/backend && cargo check`
Expected: 编译通过（无错误）。如 `Message::Ping` / `Arc` 等导入报错，按编译器提示修正。

- [ ] **Step 5: 跑 hub 单元测试**

Run: `cd /home/dewuner/project/RustBan/backend && cargo test --lib realtime::hub`
Expected: 3 个测试全部 PASS。

- [ ] **Step 6: clippy 检查**

Run: `cd /home/dewuner/project/RustBan/backend && cargo clippy -- -D warnings`
Expected: 无新告警（已有告警若存在则不引入新的）。

- [ ] **Step 7: 格式化并提交**

```bash
cd /home/dewuner/project/RustBan/backend && cargo fmt
cd /home/dewuner/project/RustBan && git add backend/src/realtime/ && git commit -m "fix(realtime): bounded WS channel + connection cleanup + heartbeat

- 改 unbounded → bounded mpsc(256)，背压满踢慢客户端，防 OOM
- 连接关闭显式 hub.remove，修复死连接 sender 泄漏
- 处理接收端 Err、周期 Ping 心跳防 LB 掐断
- hub 单元测试覆盖 closed/full/remove 清理"
```

---

## Task 2: 拖拽 advisory lock 串行化（修复 P0-4 并发 position 碰撞 + P1-10 冗余查询 + P2-5 缺索引）

**Files:**
- Modify: `backend/src/repository/mod.rs`（新增 `advisory_xact_lock`）
- Modify: `backend/src/service/cards.rs:116-167`（move_card）
- Modify: `backend/src/service/lists.rs:99-136`（move_list）
- Create: `backend/migrations/20260619000001_add_position_indexes.sql`

**Interfaces:**
- Consumes: `cards::list_by_list(executor, list_id)`、`lists::list_by_board(executor, board_id)`（已存在，泛型 Executor 支持事务内调用）
- Produces: `repository::advisory_xact_lock(executor, key: &str)` —— 事务内对 text key 取 pg_advisory_xact_lock

**核心原理**：把「读目标列快照」从 `&state.pg`（事务外）移到 `&mut *tx`（事务内），并在读之前对列 id 取事务级 advisory lock。同一目标列的并发移动会被锁串行化，后到的事务读到的是前者 commit 后的最新快照 → 不可能算出相同 midpoint。advisory lock 不锁数据行，开销远小于 `FOR UPDATE`，也不阻塞普通读。

- [ ] **Step 1: 在 `repository/mod.rs` 末尾新增 advisory lock helper**

打开 `backend/src/repository/mod.rs`，确认顶部有 `use sqlx::{Executor, Postgres};` 与 `use uuid::Uuid;`（若无则补）。在文件末尾追加：

```rust
/// 事务级 advisory lock：对任意 text key 取 pg_advisory_xact_lock。
/// 用于串行化同一目标列/看板的并发排序操作，避免浮点 position 碰撞。
/// 锁随事务结束自动释放。
pub async fn advisory_xact_lock<'e, E>(executor: E, key: &str) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(key)
        .execute(executor)
        .await?;
    Ok(())
}
```

- [ ] **Step 2: 重写 `service/cards.rs` 的 `move_card`（替换原 116-167 行）**

```rust
/// 移动卡片（可跨列，相对定位 after_id；禁止跨看板）+ 事件。
/// 事务内对目标列取 advisory lock 串行化并发，杜绝 position 碰撞。
pub async fn move_card(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
    req: MoveRequest,
) -> AppResult<CardResponse> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;

    let target_list_id = req.list_id.unwrap_or(card.list_id);
    let target_list = lists::find_by_id(&state.pg, target_list_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if target_list.board_id != card.board_id {
        return Err(AppError::BadRequest("不能跨看板移动卡片".into()));
    }

    let mut tx = state.pg.begin().await?;
    // 串行化同列并发移动：后到事务读到前者 commit 后的最新快照
    let lock_key = format!("card:list:{}", target_list_id);
    crate::repository::advisory_xact_lock(&mut *tx, &lock_key).await?;
    let mut target_cards = cards::list_by_list(&mut *tx, target_list_id).await?;
    target_cards.retain(|c| c.id != card_id);

    let after_id = req.after_id.filter(|id| *id != card_id);
    let (prev, next) = position_bounds(&target_cards, after_id)?;

    let moved = if needs_rebalance(prev, next) {
        let order = compute_order(&target_cards, card_id, after_id)?;
        let positions = rebalanced_positions(order.len());
        let mut result = None;
        for (cid, pos) in order.iter().zip(positions.iter()) {
            if *cid == card_id {
                result = Some(cards::move_to(&mut *tx, card_id, target_list_id, *pos).await?);
            } else {
                cards::set_position(&mut *tx, *cid, *pos).await?;
            }
        }
        result.ok_or(AppError::NotFound)?
    } else {
        cards::move_to(&mut *tx, card_id, target_list_id, midpoint(prev, next)).await?
    };

    let resp = CardResponse::from(moved);
    outbox::insert(
        &mut *tx,
        event(card.organization_id, "card", resp.id, "card.moved", &resp),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}
```

- [ ] **Step 3: 重写 `service/lists.rs` 的 `move_list`（替换原 99-136 行）**

```rust
/// 在看板内移动列（相对定位 after_id）+ 事件。
/// 事务内对看板取 advisory lock 串行化并发，杜绝 position 碰撞。
pub async fn move_list(
    state: &AppState,
    user_id: Uuid,
    list_id: Uuid,
    req: MoveRequest,
) -> AppResult<ListResponse> {
    let list = lists::find_by_id(&state.pg, list_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, list.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    let lock_key = format!("list:board:{}", list.board_id);
    crate::repository::advisory_xact_lock(&mut *tx, &lock_key).await?;
    let mut board_lists = lists::list_by_board(&mut *tx, list.board_id).await?;
    board_lists.retain(|l| l.id != list_id);

    let (prev, next) = position_bounds(&board_lists, req.after_id)?;

    let moved = if needs_rebalance(prev, next) {
        let order = compute_order(&board_lists, list_id, req.after_id)?;
        let positions = rebalanced_positions(order.len());
        let mut result = None;
        for (lid, pos) in order.iter().zip(positions.iter()) {
            if *lid == list_id {
                result = Some(lists::move_to(&mut *tx, *lid, *pos).await?);
            } else {
                lists::set_position(&mut *tx, *lid, *pos).await?;
            }
        }
        result.ok_or(AppError::NotFound)?
    } else {
        lists::move_to(&mut *tx, list_id, midpoint(prev, next)).await?
    };

    let resp = list_into_response(moved);
    outbox::insert(
        &mut *tx,
        event(list.organization_id, "list", resp.id, "list.moved", &resp),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}
```

- [ ] **Step 4: 创建索引迁移文件**

创建 `backend/migrations/20260619000001_add_position_indexes.sql`：

```sql
-- 拖拽排序读路径加速：ORDER BY position WHERE list_id/board_id =
-- 部分索引排除软删除行，与 list_by_list/list_by_board 查询完全匹配
CREATE INDEX IF NOT EXISTS idx_cards_list_position
    ON cards(list_id, position)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_lists_board_position
    ON lists(board_id, position)
    WHERE deleted_at IS NULL;
```

- [ ] **Step 5: 应用迁移**

Run: `cd /home/dewuner/project/RustBan/backend && sqlx migrate run`
Expected: 输出 `Applied 20260619000001 ...`，无错误（需 docker compose postgres 已运行）。

- [ ] **Step 6: 编译 + clippy + 测试**

Run: `cd /home/dewuner/project/RustBan/backend && cargo check && cargo clippy -- -D warnings && cargo test`
Expected: 编译通过、无新 clippy 告警、现有测试全 PASS。

- [ ] **Step 7: 格式化并提交**

```bash
cd /home/dewuner/project/RustBan/backend && cargo fmt
cd /home/dewuner/project/RustBan && git add backend/src/repository/mod.rs backend/src/service/cards.rs backend/src/service/lists.rs backend/migrations/ && git commit -m "fix(cards): advisory lock serializes concurrent card/list moves

- move_card/move_list 读快照移入事务 + pg_advisory_xact_lock 串行化
- 杜绝并发拖拽产生相同浮点 position（Lost Update）
- 去掉 move 后冗余 find_by_id，复用 RETURNING *
- 补 (list_id,position) / (board_id,position) 部分索引"
```

---

## Task 3: Redis subscriber 自动重连（修复 P0-6 断开后实时同步永久失效）

**Files:**
- Modify: `backend/src/realtime/subscriber.rs`（全文件重写）
- Modify: `backend/src/main.rs:57-66`（spawn 适配新签名）

**Interfaces:**
- Produces: `run_subscriber(redis_url: String, hub: RealtimeHub)` —— 返回 `()`，永续运行（内部重连循环），不再返回 `anyhow::Result`

- [ ] **Step 1: 重写 `subscriber.rs`**

```rust
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use uuid::Uuid;

use crate::realtime::hub::RealtimeHub;
use crate::repository::outbox::OutboxEvent;

/// 订阅 Redis 的 `org:*:events` 频道并广播。
/// 连接断开/出错后自动重连，永续运行 —— 防止实时同步静默失效。
pub async fn run_subscriber(redis_url: String, hub: RealtimeHub) {
    loop {
        match run_subscriber_once(&redis_url, &hub).await {
            Ok(()) => tracing::warn!("realtime subscriber 流结束，{RECONNECT_SECS}s 后重连"),
            Err(e) => tracing::error!("realtime subscriber 异常（{e}），{RECONNECT_SECS}s 后重连"),
        }
        tokio::time::sleep(Duration::from_secs(RECONNECT_SECS)).await;
    }
}

const RECONNECT_SECS: u64 = 2;

/// 单次订阅循环：建立连接 → 订阅 → 持续消费，直到连接断开。
async fn run_subscriber_once(redis_url: &str, hub: &RealtimeHub) -> anyhow::Result<()> {
    let client = redis::Client::open(redis_url)?;
    let mut pubsub = client.get_async_pubsub().await?;
    pubsub.psubscribe("org:*:events").await?;
    tracing::info!("realtime subscriber 已订阅 org:*:events");

    let mut stream = pubsub.on_message();
    while let Some(msg) = stream.next().await {
        let channel = msg.get_channel_name();
        let Some(org_id) = parse_org_id(channel) else {
            continue;
        };
        let payload = match msg.get_payload::<String>() {
            Ok(p) => p,
            Err(_) => continue,
        };
        let event: OutboxEvent = match serde_json::from_str(&payload) {
            Ok(e) => e,
            Err(e) => {
                tracing::warn!("无法解析 outbox 事件: {e}");
                continue;
            }
        };
        hub.broadcast(org_id, Arc::new(event));
    }
    Ok(())
}

/// 从 "org:{uuid}:events" 中解析出 organization_id。
fn parse_org_id(channel: &str) -> Option<Uuid> {
    let mut parts = channel.split(':');
    let _ = parts.next()?; // "org"
    let id = parts.next()?;
    let _ = parts.next()?; // "events"
    Uuid::parse_str(id).ok()
}
```

- [ ] **Step 2: 适配 `main.rs` 的 subscriber spawn**

将 `backend/src/main.rs:57-66` 的 subscriber spawn 块替换为：

```rust
    // 启动 Redis 订阅 → WebSocket 广播（内部自动重连，永续运行）
    {
        let redis_url = config.redis_url.clone();
        let hub_clone = hub.clone();
        tokio::spawn(async move {
            realtime::subscriber::run_subscriber(redis_url, hub_clone).await;
        });
    }
```

（原 `if let Err(e) = ... { tracing::error!(...) }` 移除，重连日志已在 run_subscriber 内处理）

- [ ] **Step 3: 编译 + clippy + 全量测试**

Run: `cd /home/dewuner/project/RustBan/backend && cargo check && cargo clippy -- -D warnings && cargo test`
Expected: 全部通过。

- [ ] **Step 4: 格式化并提交**

```bash
cd /home/dewuner/project/RustBan/backend && cargo fmt
cd /home/dewuner/project/RustBan && git add backend/src/realtime/subscriber.rs backend/src/main.rs && git commit -m "fix(realtime): subscriber auto-reconnect on Redis disconnect

- run_subscriber 改为永续重连循环，2s 退避
- 防止 Redis 抖动后实时同步永久失效
- broadcast 改 Arc<OutboxEvent> 配合 bounded hub"
```

---

## Self-Review 记录

- **Spec coverage**：P0-1（Task 1 bounded）/ P0-2（Task 1 remove+retain）/ P0-4（Task 2 advisory lock）/ P0-6（Task 3 重连）均覆盖。P1-3/P1-4/P1-10/P2-5 作为 Task 1/2 的附带修复一并完成。
- **Placeholder 扫描**：无 TODO/TBD，每个代码块均为完整可编译片段。
- **类型一致性**：`EventSender` 全链路统一为 `mpsc::Sender<Arc<OutboxEvent>>`；`RealtimeHub::{add,remove,broadcast}` 签名在 ws.rs / subscriber.rs 调用点一致；`advisory_xact_lock(executor, &str)` 在 cards/lists service 调用一致。
- **跨文件编译耦合**：Task 1 改 `EventSender` 类型会同时影响 hub.rs / ws.rs / subscriber.rs 三处，故三处必须在同一 task 内一次改完（Step 1-3），中途无法单独编译——这是有意的，Task 边界按「功能单元」而非「单文件」划分。
