use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::User;

/// 创建用户的输入参数。
pub struct CreateUser {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub name: String,
}

pub async fn create<'e, E>(executor: E, input: CreateUser) -> sqlx::Result<User>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, User>(
        r#"INSERT INTO users (id, email, password_hash, name)
           VALUES ($1, $2, $3, $4)
           RETURNING id, email, password_hash, name, avatar_url, status, created_at, updated_at"#,
    )
    .bind(input.id)
    .bind(input.email)
    .bind(input.password_hash)
    .bind(input.name)
    .fetch_one(executor)
    .await
}

pub async fn find_by_id<'e, E>(executor: E, id: Uuid) -> sqlx::Result<Option<User>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, User>(
        r#"SELECT id, email, password_hash, name, avatar_url, status, created_at, updated_at
           FROM users WHERE id = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn find_by_email<'e, E>(executor: E, email: &str) -> sqlx::Result<Option<User>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, User>(
        r#"SELECT id, email, password_hash, name, avatar_url, status, created_at, updated_at
           FROM users WHERE email = $1"#,
    )
    .bind(email)
    .fetch_optional(executor)
    .await
}
