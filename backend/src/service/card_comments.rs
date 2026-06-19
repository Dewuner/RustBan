use uuid::Uuid;
use validator::Validate;

use crate::dto::{CommentResponse, CreateCommentRequest, UpdateCommentRequest};
use crate::error::{AppError, AppResult};
use crate::repository::card_comments::CreateComment;
use crate::repository::{card_comments, cards, outbox};
use crate::state::AppState;

use super::{event, require_member};

pub async fn create(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
    req: CreateCommentRequest,
) -> AppResult<CommentResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    let comment = card_comments::create(
        &mut *tx,
        CreateComment {
            id: Uuid::now_v7(),
            organization_id: card.organization_id,
            card_id,
            author_id: user_id,
            content: req.content,
        },
    )
    .await?;
    let resp = CommentResponse::from(comment);
    outbox::insert(
        &mut *tx,
        event(
            card.organization_id,
            "comment",
            resp.id,
            "comment.created",
            &resp,
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn list_by_card(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
) -> AppResult<Vec<CommentResponse>> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;
    let cs = card_comments::list_by_card(&state.pg, card_id).await?;
    Ok(cs.into_iter().map(CommentResponse::from).collect())
}

pub async fn update(
    state: &AppState,
    user_id: Uuid,
    comment_id: Uuid,
    req: UpdateCommentRequest,
) -> AppResult<CommentResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let comment = card_comments::find_by_id(&state.pg, comment_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, comment.organization_id, user_id).await?;
    if comment.author_id != user_id {
        return Err(AppError::Forbidden);
    }

    let mut tx = state.pg.begin().await?;
    let updated = card_comments::update(&mut *tx, comment_id, &req.content, req.version)
        .await?
        .ok_or_else(|| AppError::Conflict("版本冲突，请刷新后重试".into()))?;
    let resp = CommentResponse::from(updated);
    outbox::insert(
        &mut *tx,
        event(
            comment.organization_id,
            "comment",
            resp.id,
            "comment.updated",
            &resp,
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn delete(state: &AppState, user_id: Uuid, comment_id: Uuid) -> AppResult<()> {
    let comment = card_comments::find_by_id(&state.pg, comment_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, comment.organization_id, user_id).await?;
    if comment.author_id != user_id {
        return Err(AppError::Forbidden);
    }

    let mut tx = state.pg.begin().await?;
    card_comments::soft_delete(&mut *tx, comment_id).await?;
    outbox::insert(
        &mut *tx,
        event(
            comment.organization_id,
            "comment",
            comment_id,
            "comment.deleted",
            serde_json::json!({ "id": comment_id }),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
