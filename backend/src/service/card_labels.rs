use uuid::Uuid;

use crate::dto::LabelResponse;
use crate::error::{AppError, AppResult};
use crate::repository::{card_labels, cards, labels, outbox};
use crate::state::AppState;

use super::{event, require_member};

pub async fn attach(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
    label_id: Uuid,
) -> AppResult<()> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;
    let label = labels::find_by_id(&state.pg, label_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if label.organization_id != card.organization_id {
        return Err(AppError::BadRequest("标签不属于该卡片所在组织".into()));
    }

    let mut tx = state.pg.begin().await?;
    card_labels::add(&mut *tx, card_id, label_id).await?;
    outbox::insert(
        &mut *tx,
        event(
            card.organization_id,
            "card_label",
            card_id,
            "card_label.attached",
            serde_json::json!({ "card_id": card_id, "label_id": label_id }),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn detach(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
    label_id: Uuid,
) -> AppResult<()> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    card_labels::remove(&mut *tx, card_id, label_id).await?;
    outbox::insert(
        &mut *tx,
        event(
            card.organization_id,
            "card_label",
            card_id,
            "card_label.detached",
            serde_json::json!({ "card_id": card_id, "label_id": label_id }),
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
) -> AppResult<Vec<LabelResponse>> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;
    let ls = card_labels::list_for_card(&state.pg, card_id).await?;
    Ok(ls.into_iter().map(LabelResponse::from).collect())
}
