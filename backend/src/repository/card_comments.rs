use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::CardComment;

pub struct CreateComment {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub card_id: Uuid,
    pub author_id: Uuid,
    pub content: String,
}

pub async fn create<'e, E>(executor: E, input: CreateComment) -> sqlx::Result<CardComment>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, CardComment>(
        r#"INSERT INTO card_comments (id, organization_id, card_id, author_id, content)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, organization_id, card_id, author_id, content, version, created_at, updated_at, deleted_at"#,
    )
    .bind(input.id)
    .bind(input.organization_id)
    .bind(input.card_id)
    .bind(input.author_id)
    .bind(input.content)
    .fetch_one(executor)
    .await
}

pub async fn find_by_id<'e, E>(executor: E, id: Uuid) -> sqlx::Result<Option<CardComment>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, CardComment>(
        r#"SELECT id, organization_id, card_id, author_id, content, version, created_at, updated_at, deleted_at
           FROM card_comments WHERE id = $1 AND deleted_at IS NULL"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn list_by_card<'e, E>(
    executor: E,
    card_id: Uuid,
) -> sqlx::Result<Vec<CardComment>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, CardComment>(
        r#"SELECT id, organization_id, card_id, author_id, content, version, created_at, updated_at, deleted_at
           FROM card_comments
           WHERE card_id = $1 AND deleted_at IS NULL
           ORDER BY created_at"#,
    )
    .bind(card_id)
    .fetch_all(executor)
    .await
}

/// 更新评论内容，带乐观锁。
pub async fn update<'e, E>(
    executor: E,
    id: Uuid,
    content: &str,
    version: i32,
) -> sqlx::Result<Option<CardComment>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, CardComment>(
        r#"UPDATE card_comments
           SET content = $2, version = version + 1, updated_at = now()
           WHERE id = $1 AND version = $3 AND deleted_at IS NULL
           RETURNING id, organization_id, card_id, author_id, content, version, created_at, updated_at, deleted_at"#,
    )
    .bind(id)
    .bind(content)
    .bind(version)
    .fetch_optional(executor)
    .await
}

pub async fn soft_delete<'e, E>(executor: E, id: Uuid) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("UPDATE card_comments SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}
