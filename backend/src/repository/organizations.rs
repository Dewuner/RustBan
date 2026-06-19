use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::Organization;

/// 创建组织的输入参数。
pub struct CreateOrganization {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub owner_id: Uuid,
}

pub async fn create<'e, E>(executor: E, input: CreateOrganization) -> sqlx::Result<Organization>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Organization>(
        r#"INSERT INTO organizations (id, name, slug, owner_id)
           VALUES ($1, $2, $3, $4)
           RETURNING id, name, slug, owner_id, created_at, updated_at"#,
    )
    .bind(input.id)
    .bind(input.name)
    .bind(input.slug)
    .bind(input.owner_id)
    .fetch_one(executor)
    .await
}

#[allow(dead_code)] // 阶段 2 获取单个组织详情使用
pub async fn find_by_id<'e, E>(executor: E, id: Uuid) -> sqlx::Result<Option<Organization>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Organization>(
        r#"SELECT id, name, slug, owner_id, created_at, updated_at
           FROM organizations WHERE id = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn find_by_slug<'e, E>(executor: E, slug: &str) -> sqlx::Result<Option<Organization>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Organization>(
        r#"SELECT id, name, slug, owner_id, created_at, updated_at
           FROM organizations WHERE slug = $1"#,
    )
    .bind(slug)
    .fetch_optional(executor)
    .await
}

/// 列出某用户所属的全部组织。
pub async fn list_for_user<'e, E>(executor: E, user_id: Uuid) -> sqlx::Result<Vec<Organization>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, Organization>(
        r#"SELECT o.id, o.name, o.slug, o.owner_id, o.created_at, o.updated_at
           FROM organizations o
           JOIN organization_members m ON m.organization_id = o.id
           WHERE m.user_id = $1
           ORDER BY o.created_at"#,
    )
    .bind(user_id)
    .fetch_all(executor)
    .await
}
