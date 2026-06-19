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
