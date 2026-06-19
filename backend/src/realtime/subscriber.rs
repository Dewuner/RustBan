use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use uuid::Uuid;

use crate::realtime::hub::RealtimeHub;
use crate::repository::outbox::OutboxEvent;

/// 重连退避间隔（秒）。
const RECONNECT_SECS: u64 = 2;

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
