use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::List;

pub struct CreateList {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub board_id: Uuid,
    pub name: String,
    pub position: f64,
}

pub async fn create<'e, E>(executor: E, input: CreateList) -> sqlx::Result<List>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, List>(
        r#"INSERT INTO lists (id, organization_id, board_id, name, position)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, organization_id, board_id, name, position, version, created_at, updated_at, deleted_at"#,
    )
    .bind(input.id)
    .bind(input.organization_id)
    .bind(input.board_id)
    .bind(input.name)
    .bind(input.position)
    .fetch_one(executor)
    .await
}

pub async fn find_by_id<'e, E>(executor: E, id: Uuid) -> sqlx::Result<Option<List>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, List>(
        r#"SELECT id, organization_id, board_id, name, position, version, created_at, updated_at, deleted_at
           FROM lists WHERE id = $1 AND deleted_at IS NULL"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

/// 按位置升序列出某看板的列。
pub async fn list_by_board<'e, E>(executor: E, board_id: Uuid) -> sqlx::Result<Vec<List>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, List>(
        r#"SELECT id, organization_id, board_id, name, position, version, created_at, updated_at, deleted_at
           FROM lists
           WHERE board_id = $1 AND deleted_at IS NULL
           ORDER BY position"#,
    )
    .bind(board_id)
    .fetch_all(executor)
    .await
}

pub async fn max_position<'e, E>(executor: E, board_id: Uuid) -> sqlx::Result<f64>
where
    E: Executor<'e, Database = Postgres>,
{
    let row: Option<(f64,)> = sqlx::query_as(
        "SELECT COALESCE(MAX(position), 0) FROM lists WHERE board_id = $1 AND deleted_at IS NULL",
    )
    .bind(board_id)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(|(p,)| p).unwrap_or(0.0))
}

/// 更新列名，带乐观锁。
pub async fn update_name<'e, E>(
    executor: E,
    id: Uuid,
    name: &str,
    version: i32,
) -> sqlx::Result<Option<List>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, List>(
        r#"UPDATE lists
           SET name = $2, version = version + 1, updated_at = now()
           WHERE id = $1 AND version = $3 AND deleted_at IS NULL
           RETURNING id, organization_id, board_id, name, position, version, created_at, updated_at, deleted_at"#,
    )
    .bind(id)
    .bind(name)
    .bind(version)
    .fetch_optional(executor)
    .await
}

/// 移动列到指定 position。
pub async fn move_to<'e, E>(
    executor: E,
    id: Uuid,
    position: f64,
) -> sqlx::Result<List>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, List>(
        r#"UPDATE lists
           SET position = $2, version = version + 1, updated_at = now()
           WHERE id = $1 AND deleted_at IS NULL
           RETURNING id, organization_id, board_id, name, position, version, created_at, updated_at, deleted_at"#,
    )
    .bind(id)
    .bind(position)
    .fetch_one(executor)
    .await
}

/// 单独设置 position（用于 rebalance）。
pub async fn set_position<'e, E>(executor: E, id: Uuid, position: f64) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("UPDATE lists SET position = $2, updated_at = now() WHERE id = $1")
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
    sqlx::query("UPDATE lists SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}
