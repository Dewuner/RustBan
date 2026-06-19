use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::Label;

/// 给卡片添加标签（已存在则忽略）。
pub async fn add<'e, E>(executor: E, card_id: Uuid, label_id: Uuid) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        "INSERT INTO card_labels (card_id, label_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(card_id)
    .bind(label_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn remove<'e, E>(executor: E, card_id: Uuid, label_id: Uuid) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("DELETE FROM card_labels WHERE card_id = $1 AND label_id = $2")
        .bind(card_id)
        .bind(label_id)
        .execute(executor)
        .await?;
    Ok(())
}

/// 列出某卡片的所有标签。
pub async fn list_for_card<'e, E>(executor: E, card_id: Uuid) -> sqlx::Result<Vec<Label>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Label>(
        r#"SELECT l.id, l.organization_id, l.name, l.color, l.created_at, l.updated_at
           FROM labels l
           JOIN card_labels cl ON cl.label_id = l.id
           WHERE cl.card_id = $1
           ORDER BY l.name"#,
    )
    .bind(card_id)
    .fetch_all(executor)
    .await
}
