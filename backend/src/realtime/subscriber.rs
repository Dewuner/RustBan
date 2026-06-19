use std::sync::Arc;

use futures_util::StreamExt;
use uuid::Uuid;

use crate::realtime::hub::RealtimeHub;
use crate::repository::outbox::OutboxEvent;

/// 订阅 Redis 的 `org:*:events` 频道，收到事件后按组织广播给所有在线 WebSocket 连接。
pub async fn run_subscriber(redis_url: String, hub: RealtimeHub) -> anyhow::Result<()> {
    let client = redis::Client::open(redis_url.as_str())?;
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
