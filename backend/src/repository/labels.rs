use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::Label;

pub struct CreateLabel {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub color: String,
}

pub async fn create<'e, E>(executor: E, input: CreateLabel) -> sqlx::Result<Label>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Label>(
        r#"INSERT INTO labels (id, organization_id, name, color)
           VALUES ($1, $2, $3, $4)
           RETURNING id, organization_id, name, color, created_at, updated_at"#,
    )
    .bind(input.id)
    .bind(input.organization_id)
    .bind(input.name)
    .bind(input.color)
    .fetch_one(executor)
    .await
}

pub async fn find_by_id<'e, E>(executor: E, id: Uuid) -> sqlx::Result<Option<Label>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Label>(
        r#"SELECT id, organization_id, name, color, created_at, updated_at
           FROM labels WHERE id = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn list_by_organization<'e, E>(
    executor: E,
    organization_id: Uuid,
) -> sqlx::Result<Vec<Label>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Label>(
        r#"SELECT id, organization_id, name, color, created_at, updated_at
           FROM labels WHERE organization_id = $1 ORDER BY name"#,
    )
    .bind(organization_id)
    .fetch_all(executor)
    .await
}

pub async fn update<'e, E>(
    executor: E,
    id: Uuid,
    name: &str,
    color: &str,
) -> sqlx::Result<Label>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Label>(
        r#"UPDATE labels SET name = $2, color = $3, updated_at = now()
           WHERE id = $1
           RETURNING id, organization_id, name, color, created_at, updated_at"#,
    )
    .bind(id)
    .bind(name)
    .bind(color)
    .fetch_one(executor)
    .await
}

pub async fn delete<'e, E>(executor: E, id: Uuid) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("DELETE FROM labels WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}
