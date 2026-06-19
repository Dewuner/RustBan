use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::domain::OrganizationMember;

/// 创建成员关系的输入参数。
pub struct CreateMember {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub user_id: Uuid,
    pub role: String,
}

pub async fn create<'e, E>(executor: E, input: CreateMember) -> sqlx::Result<OrganizationMember>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, OrganizationMember>(
        r#"INSERT INTO organization_members (id, organization_id, user_id, role)
           VALUES ($1, $2, $3, $4)
           RETURNING id, organization_id, user_id, role, joined_at"#,
    )
    .bind(input.id)
    .bind(input.organization_id)
    .bind(input.user_id)
    .bind(input.role)
    .fetch_one(executor)
    .await
}

#[allow(dead_code)] // 阶段 2 校验用户是否组织成员使用
pub async fn find_by_org_and_user<'e, E>(
    executor: E,
    organization_id: Uuid,
    user_id: Uuid,
) -> sqlx::Result<Option<OrganizationMember>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, OrganizationMember>(
        r#"SELECT id, organization_id, user_id, role, joined_at
           FROM organization_members
           WHERE organization_id = $1 AND user_id = $2"#,
    )
    .bind(organization_id)
    .bind(user_id)
    .fetch_optional(executor)
    .await
}

pub async fn list_by_org<'e, E>(
    executor: E,
    organization_id: Uuid,
) -> sqlx::Result<Vec<OrganizationMember>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, OrganizationMember>(
        r#"SELECT id, organization_id, user_id, role, joined_at
           FROM organization_members
           WHERE organization_id = $1
           ORDER BY joined_at"#,
    )
    .bind(organization_id)
    .fetch_all(executor)
    .await
}
