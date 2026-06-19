use chrono::{DateTime, Utc};
use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::Card;

pub struct CreateCard {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub board_id: Uuid,
    pub list_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub position: f64,
    pub created_by: Uuid,
}

pub async fn create<'e, E>(executor: E, input: CreateCard) -> sqlx::Result<Card>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Card>(
        r#"INSERT INTO cards (id, organization_id, board_id, list_id, title, description, position, created_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
           RETURNING id, organization_id, board_id, list_id, title, description, position, status, priority, due_date, created_by, completed_at, version, created_at, updated_at, deleted_at"#,
    )
    .bind(input.id)
    .bind(input.organization_id)
    .bind(input.board_id)
    .bind(input.list_id)
    .bind(input.title)
    .bind(input.description)
    .bind(input.position)
    .bind(input.created_by)
    .fetch_one(executor)
    .await
}

pub async fn find_by_id<'e, E>(executor: E, id: Uuid) -> sqlx::Result<Option<Card>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Card>(
        r#"SELECT id, organization_id, board_id, list_id, title, description, position, status, priority, due_date, created_by, completed_at, version, created_at, updated_at, deleted_at
           FROM cards WHERE id = $1 AND deleted_at IS NULL"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

/// 按位置升序列出某列的卡片。
pub async fn list_by_list<'e, E>(executor: E, list_id: Uuid) -> sqlx::Result<Vec<Card>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Card>(
        r#"SELECT id, organization_id, board_id, list_id, title, description, position, status, priority, due_date, created_by, completed_at, version, created_at, updated_at, deleted_at
           FROM cards
           WHERE list_id = $1 AND deleted_at IS NULL
           ORDER BY position"#,
    )
    .bind(list_id)
    .fetch_all(executor)
    .await
}

pub async fn max_position<'e, E>(executor: E, list_id: Uuid) -> sqlx::Result<f64>
where
    E: Executor<'e, Database = Postgres>,
{
    let row: Option<(f64,)> = sqlx::query_as(
        "SELECT COALESCE(MAX(position), 0) FROM cards WHERE list_id = $1 AND deleted_at IS NULL",
    )
    .bind(list_id)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(|(p,)| p).unwrap_or(0.0))
}

/// 更新卡片内容，带乐观锁。status 变化时由 service 计算 completed_at。
pub async fn update<'e, E>(
    executor: E,
    id: Uuid,
    title: &str,
    description: Option<&str>,
    status: &str,
    completed_at: Option<DateTime<Utc>>,
    version: i32,
) -> sqlx::Result<Option<Card>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Card>(
        r#"UPDATE cards
           SET title = $2, description = $3, status = $4, completed_at = $5, version = version + 1, updated_at = now()
           WHERE id = $1 AND version = $6 AND deleted_at IS NULL
           RETURNING id, organization_id, board_id, list_id, title, description, position, status, priority, due_date, created_by, completed_at, version, created_at, updated_at, deleted_at"#,
    )
    .bind(id)
    .bind(title)
    .bind(description)
    .bind(status)
    .bind(completed_at)
    .bind(version)
    .fetch_optional(executor)
    .await
}

/// 移动卡片到目标列的指定 position。
pub async fn move_to<'e, E>(
    executor: E,
    id: Uuid,
    list_id: Uuid,
    position: f64,
) -> sqlx::Result<Card>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Card>(
        r#"UPDATE cards
           SET list_id = $2, position = $3, version = version + 1, updated_at = now()
           WHERE id = $1 AND deleted_at IS NULL
           RETURNING id, organization_id, board_id, list_id, title, description, position, status, priority, due_date, created_by, completed_at, version, created_at, updated_at, deleted_at"#,
    )
    .bind(id)
    .bind(list_id)
    .bind(position)
    .fetch_one(executor)
    .await
}

/// 单独设置 position（用于 rebalance）。
pub async fn set_position<'e, E>(executor: E, id: Uuid, position: f64) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("UPDATE cards SET position = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(position)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn soft_delete<'e, E>(executor: E, id: Uuid) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("UPDATE cards SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}
