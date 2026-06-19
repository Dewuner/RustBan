use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::User;

/// 给卡片指派负责人（已存在则忽略）。
pub async fn add<'e, E>(executor: E, card_id: Uuid, user_id: Uuid) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        "INSERT INTO card_assignees (card_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(card_id)
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn remove<'e, E>(executor: E, card_id: Uuid, user_id: Uuid) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("DELETE FROM card_assignees WHERE card_id = $1 AND user_id = $2")
        .bind(card_id)
        .bind(user_id)
        .execute(executor)
        .await?;
    Ok(())
}

/// 列出某卡片的全部负责人。
pub async fn list_users_for_card<'e, E>(executor: E, card_id: Uuid) -> sqlx::Result<Vec<User>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, User>(
        r#"SELECT u.id, u.email, u.password_hash, u.name, u.avatar_url, u.status, u.created_at, u.updated_at
           FROM users u
           JOIN card_assignees ca ON ca.user_id = u.id
           WHERE ca.card_id = $1
           ORDER BY u.name"#,
    )
    .bind(card_id)
    .fetch_all(executor)
    .await
}
