use uuid::Uuid;
use validator::Validate;

use crate::domain::Role;
use crate::dto::{CreateOrganizationRequest, MemberResponse, OrganizationResponse};
use crate::error::{AppError, AppResult};
use crate::repository::organization_members::{
    CreateMember, create as create_member, find_by_org_and_user, list_with_user_by_org,
};
use crate::repository::organizations::{
    CreateOrganization, create as create_org, find_by_slug, list_for_user as list_orgs_for_user,
};
use crate::repository::outbox;
use crate::state::AppState;

use super::{event, require_member};

/// 创建组织，并在同一事务内把创建者写入 owner 成员 + organization.created 事件。
pub async fn create(
    state: &AppState,
    owner_id: Uuid,
    req: CreateOrganizationRequest,
) -> AppResult<OrganizationResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let mut tx = state.pg.begin().await?;

    let org = create_org(
        &mut *tx,
        CreateOrganization {
            id: Uuid::now_v7(),
            name: req.name,
            slug: req.slug,
            owner_id,
        },
    )
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref de) if de.is_unique_violation() => {
            AppError::Conflict("slug 已被占用".into())
        }
        other => AppError::Database(other),
    })?;

    create_member(
        &mut *tx,
        CreateMember {
            id: Uuid::now_v7(),
            organization_id: org.id,
            user_id: owner_id,
            role: Role::Owner.to_string(),
        },
    )
    .await?;

    let resp = OrganizationResponse::from(org);
    outbox::insert(
        &mut *tx,
        event(
            resp.id,
            "organization",
            resp.id,
            "organization.created",
            &resp,
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

/// 列出当前用户所属的全部组织。
pub async fn list_for_user(
    state: &AppState,
    user_id: Uuid,
) -> AppResult<Vec<OrganizationResponse>> {
    let orgs = list_orgs_for_user(&state.pg, user_id).await?;
    Ok(orgs.into_iter().map(OrganizationResponse::from).collect())
}

/// 通过 slug 加入组织（开放加入，role=member）。已是成员则幂等返回。
pub async fn join_by_slug(
    state: &AppState,
    user_id: Uuid,
    slug: &str,
) -> AppResult<OrganizationResponse> {
    let org = find_by_slug(&state.pg, slug)
        .await?
        .ok_or(AppError::NotFound)?;

    let already = find_by_org_and_user(&state.pg, org.id, user_id).await?;
    if already.is_none() {
        let mut tx = state.pg.begin().await?;
        create_member(
            &mut *tx,
            CreateMember {
                id: Uuid::now_v7(),
                organization_id: org.id,
                user_id,
                role: Role::Member.to_string(),
            },
        )
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(ref de) if de.is_unique_violation() => {
                AppError::Conflict("已加入该组织".into())
            }
            other => AppError::Database(other),
        })?;
        outbox::insert(
            &mut *tx,
            event(
                org.id,
                "organization",
                org.id,
                "organization.member_joined",
                serde_json::json!({ "organization_id": org.id, "user_id": user_id }),
            ),
        )
        .await?;
        tx.commit().await?;
    }
    Ok(OrganizationResponse::from(org))
}

/// 列出某组织的成员。
pub async fn list_members(
    state: &AppState,
    organization_id: Uuid,
    user_id: Uuid,
) -> AppResult<Vec<MemberResponse>> {
    require_member(&state.pg, organization_id, user_id).await?;
    let members = list_with_user_by_org(&state.pg, organization_id).await?;
    Ok(members.into_iter().map(MemberResponse::from).collect())
}
