use std::sync::Arc;

use dashmap::DashMap;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::repository::outbox::OutboxEvent;

/// 每条 WebSocket 连接的事件发送端。
pub type EventSender = mpsc::UnboundedSender<OutboxEvent>;

/// 全局实时连接表：organization_id → 该 org 当前所有连接的发送端。
/// 由 Redis 订阅 task 收到事件后广播。
#[derive(Clone, Default)]
pub struct RealtimeHub {
    map: Arc<DashMap<Uuid, Vec<EventSender>>>,
}

impl RealtimeHub {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册一条连接到某组织（连接建立时调用，为每个 org 注册一份发送端克隆）。
    pub fn add(&self, org_id: Uuid, tx: EventSender) {
        self.map.entry(org_id).or_default().push(tx);
    }

    /// 将事件广播给某组织的全部连接；发送失败的连接（已关闭）会被清理。
    pub fn broadcast(&self, org_id: Uuid, event: OutboxEvent) {
        if let Some(mut senders) = self.map.get_mut(&org_id) {
            senders.retain(|tx| tx.send(event.clone()).is_ok());
        }
    }
}
