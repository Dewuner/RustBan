use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Executor, FromRow, Postgres};
use uuid::Uuid;

/// 已落库的事件（dispatcher 读取、subscriber 反序列化、客户端接收均用）。
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct OutboxEvent {
    pub id: i64,
    pub organization_id: Uuid,
    pub aggregate_type: String,
    pub aggregate_id: Uuid,
    pub event_type: String,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

/// 待写入的事件（service 在事务内构造）。
pub struct NewEvent {
    pub organization_id: Uuid,
    pub aggregate_type: &'static str,
    pub aggregate_id: Uuid,
    pub event_type: &'static str,
    pub payload: serde_json::Value,
}

/// 在事务内写入一条事件，与业务变更原子提交。
pub async fn insert<'e, E>(executor: E, event: NewEvent) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"INSERT INTO outbox_events (organization_id, aggregate_type, aggregate_id, event_type, payload)
           VALUES ($1, $2, $3, $4, $5)"#,
    )
    .bind(event.organization_id)
    .bind(event.aggregate_type)
    .bind(event.aggregate_id)
    .bind(event.event_type)
    .bind(event.payload)
    .execute(executor)
    .await?;
    Ok(())
}

/// 取一批 pending 事件并加行锁（FOR UPDATE SKIP LOCKED，支持多 worker 并发）。
pub async fn fetch_pending_for_update<'e, E>(
    executor: E,
    limit: i64,
) -> sqlx::Result<Vec<OutboxEvent>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, OutboxEvent>(
        r#"SELECT id, organization_id, aggregate_type, aggregate_id, event_type, payload, created_at
           FROM outbox_events
           WHERE status = 'pending'
           ORDER BY id
           LIMIT $1
           FOR UPDATE SKIP LOCKED"#,
    )
    .bind(limit)
    .fetch_all(executor)
    .await
}

/// 标记事件已投递。
pub async fn mark_delivered<'e, E>(executor: E, ids: &[i64]) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        "UPDATE outbox_events SET status = 'delivered', dispatched_at = now() WHERE id = ANY($1)",
    )
    .bind(ids)
    .execute(executor)
    .await?;
    Ok(())
}
