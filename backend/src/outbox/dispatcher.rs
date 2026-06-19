use std::time::Duration;

use crate::repository::outbox::{fetch_pending_for_update, mark_delivered};
use crate::state::AppState;

/// Outbox 投递 worker：轮询 pending 事件 → PUBLISH 到 Redis → 标记 delivered。
pub async fn run_dispatcher(state: AppState) {
    loop {
        match dispatch_batch(&state).await {
            Ok(0) => {
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            Ok(n) => {
                tracing::debug!("已投递 {n} 条 outbox 事件");
            }
            Err(e) => {
                tracing::error!("outbox 投递失败: {e}");
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

async fn dispatch_batch(state: &AppState) -> anyhow::Result<usize> {
    let mut tx = state.pg.begin().await?;
    let events = fetch_pending_for_update(&mut *tx, 100).await?;
    if events.is_empty() {
        tx.commit().await?;
        return Ok(0);
    }

    // 逐条 PUBLISH 到对应 org 的频道
    let mut conn = state.redis.clone();
    for ev in &events {
        let channel = format!("org:{}:events", ev.organization_id);
        let payload = serde_json::to_string(ev)?;
        let _: () = redis::cmd("PUBLISH")
            .arg(channel)
            .arg(payload)
            .query_async(&mut conn)
            .await?;
    }

    let ids: Vec<i64> = events.iter().map(|e| e.id).collect();
    mark_delivered(&mut *tx, &ids).await?;
    tx.commit().await?;
    Ok(events.len())
}
