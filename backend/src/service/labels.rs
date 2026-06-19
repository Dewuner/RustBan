use uuid::Uuid;
use validator::Validate;

use crate::dto::{CreateLabelRequest, LabelResponse, UpdateLabelRequest};
use crate::error::{AppError, AppResult};
use crate::repository::labels::CreateLabel;
use crate::repository::{labels, outbox};
use crate::state::AppState;

use super::{event, require_member};

pub async fn create(
    state: &AppState,
    user_id: Uuid,
    organization_id: Uuid,
    req: CreateLabelRequest,
) -> AppResult<LabelResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    require_member(&state.pg, organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    let label = labels::create(
        &mut *tx,
        CreateLabel {
            id: Uuid::now_v7(),
            organization_id,
            name: req.name,
            color: req.color,
        },
    )
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref de) if de.is_unique_violation() => {
            AppError::Conflict("标签名已存在".into())
        }
        other => AppError::Database(other),
    })?;
    let resp = LabelResponse::from(label);
    outbox::insert(
        &mut *tx,
        event(organization_id, "label", resp.id, "label.created", &resp),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn list(
    state: &AppState,
    user_id: Uuid,
    organization_id: Uuid,
) -> AppResult<Vec<LabelResponse>> {
    require_member(&state.pg, organization_id, user_id).await?;
    let ls = labels::list_by_organization(&state.pg, organization_id).await?;
    Ok(ls.into_iter().map(LabelResponse::from).collect())
}

pub async fn update(
    state: &AppState,
    user_id: Uuid,
    label_id: Uuid,
    req: UpdateLabelRequest,
) -> AppResult<LabelResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let label = labels::find_by_id(&state.pg, label_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, label.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    let updated = labels::update(&mut *tx, label_id, &req.name, &req.color)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(ref de) if de.is_unique_violation() => {
                AppError::Conflict("标签名已存在".into())
            }
            other => AppError::Database(other),
        })?;
    let resp = LabelResponse::from(updated);
    outbox::insert(
        &mut *tx,
        event(
            label.organization_id,
            "label",
            resp.id,
            "label.updated",
            &resp,
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn delete(state: &AppState, user_id: Uuid, label_id: Uuid) -> AppResult<()> {
    let label = labels::find_by_id(&state.pg, label_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, label.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    labels::delete(&mut *tx, label_id).await?;
    outbox::insert(
        &mut *tx,
        event(
            label.organization_id,
            "label",
            label_id,
            "label.deleted",
            serde_json::json!({ "id": label_id }),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
