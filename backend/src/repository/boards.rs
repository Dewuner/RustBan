use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::Board;

pub struct CreateBoard {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub position: f64,
    pub created_by: Uuid,
}

pub async fn create<'e, E>(executor: E, input: CreateBoard) -> sqlx::Result<Board>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Board>(
        r#"INSERT INTO boards (id, organization_id, name, description, position, created_by)
           VALUES ($1, $2, $3, $4, $5, $6)
           RETURNING id, organization_id, name, description, position, visibility, version, created_by, created_at, updated_at, deleted_at"#,
    )
    .bind(input.id)
    .bind(input.organization_id)
    .bind(input.name)
    .bind(input.description)
    .bind(input.position)
    .bind(input.created_by)
    .fetch_one(executor)
    .await
}

pub async fn find_by_id<'e, E>(executor: E, id: Uuid) -> sqlx::Result<Option<Board>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Board>(
        r#"SELECT id, organization_id, name, description, position, visibility, version, created_by, created_at, updated_at, deleted_at
           FROM boards WHERE id = $1 AND deleted_at IS NULL"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn list_by_organization<'e, E>(
    executor: E,
    organization_id: Uuid,
) -> sqlx::Result<Vec<Board>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Board>(
        r#"SELECT id, organization_id, name, description, position, visibility, version, created_by, created_at, updated_at, deleted_at
           FROM boards
           WHERE organization_id = $1 AND deleted_at IS NULL
           ORDER BY position"#,
    )
    .bind(organization_id)
    .fetch_all(executor)
    .await
}

/// 当前最大 position（用于新看板追加到末尾）。
pub async fn max_position<'e, E>(executor: E, organization_id: Uuid) -> sqlx::Result<f64>
where
    E: Executor<'e, Database = Postgres>,
{
    let row: Option<(f64,)> = sqlx::query_as(
        "SELECT COALESCE(MAX(position), 0) FROM boards WHERE organization_id = $1 AND deleted_at IS NULL",
    )
    .bind(organization_id)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(|(p,)| p).unwrap_or(0.0))
}

/// 全量更新 name + description，带乐观锁（version 不匹配返回 None）。
pub async fn update<'e, E>(
    executor: E,
    id: Uuid,
    name: &str,
    description: Option<&str>,
    version: i32,
) -> sqlx::Result<Option<Board>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Board>(
        r#"UPDATE boards
           SET name = $2, description = $3, version = version + 1, updated_at = now()
           WHERE id = $1 AND version = $4 AND deleted_at IS NULL
           RETURNING id, organization_id, name, description, position, visibility, version, created_by, created_at, updated_at, deleted_at"#,
    )
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(version)
    .fetch_optional(executor)
    .await
}

pub async fn soft_delete<'e, E>(executor: E, id: Uuid) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("UPDATE boards SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}
