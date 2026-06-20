use chrono::{DateTime, Utc};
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

/// 成员 + 用户信息的联表行（供 list_members 返回 name/email/avatar）。
#[derive(Debug, sqlx::FromRow)]
pub struct MemberWithUser {
    pub id: Uuid,
    pub user_id: Uuid,
    pub role: String,
    pub joined_at: DateTime<Utc>,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
}

/// 列出某组织的全部成员（JOIN users，含 name/email/avatar_url）。
pub async fn list_with_user_by_org<'e, E>(
    executor: E,
    organization_id: Uuid,
) -> sqlx::Result<Vec<MemberWithUser>>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as::<_, MemberWithUser>(
        r#"SELECT m.id, m.user_id, m.role, m.joined_at,
                  u.name, u.email, u.avatar_url
           FROM organization_members m
           JOIN users u ON u.id = m.user_id
           WHERE m.organization_id = $1
           ORDER BY m.joined_at"#,
    )
    .bind(organization_id)
    .fetch_all(executor)
    .await
}
