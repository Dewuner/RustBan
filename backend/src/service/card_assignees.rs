use uuid::Uuid;

use crate::dto::UserResponse;
use crate::error::{AppError, AppResult};
use crate::repository::{card_assignees, cards, outbox};
use crate::state::AppState;

use super::{event, require_member};

pub async fn assign(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
    target_user_id: Uuid,
) -> AppResult<()> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;
    require_member(&state.pg, card.organization_id, target_user_id).await?;

    let mut tx = state.pg.begin().await?;
    card_assignees::add(&mut *tx, card_id, target_user_id).await?;
    outbox::insert(
        &mut *tx,
        event(
            card.organization_id,
            "assignee",
            card_id,
            "assignee.assigned",
            serde_json::json!({ "card_id": card_id, "user_id": target_user_id }),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn unassign(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
    target_user_id: Uuid,
) -> AppResult<()> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    card_assignees::remove(&mut *tx, card_id, target_user_id).await?;
    outbox::insert(
        &mut *tx,
        event(
            card.organization_id,
            "assignee",
            card_id,
            "assignee.unassigned",
            serde_json::json!({ "card_id": card_id, "user_id": target_user_id }),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn list_for_card(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
) -> AppResult<Vec<UserResponse>> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;
    let users = card_assignees::list_users_for_card(&state.pg, card_id).await?;
    Ok(users.into_iter().map(UserResponse::from).collect())
}
