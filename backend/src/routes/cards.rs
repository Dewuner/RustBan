use axum::extract::{Path, State};
use axum::routing::{delete, patch, post};
use axum::{Json, Router};
use uuid::Uuid;

use crate::dto::{
    AssignRequest, AttachLabelRequest, CardResponse, CommentResponse, CreateCardRequest,
    CreateCommentRequest, LabelResponse, MoveRequest, UpdateCardRequest, UserResponse,
};
use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::service;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/lists/{list_id}/cards", post(create_card))
        .route("/cards/{id}", patch(update_card).delete(delete_card))
        .route("/cards/{id}/move", post(move_card))
        .route(
            "/cards/{card_id}/labels",
            post(attach_label).get(list_card_labels),
        )
        .route("/cards/{card_id}/labels/{label_id}", delete(detach_label))
        .route(
            "/cards/{card_id}/assignees",
            post(assign_user).get(list_assignees),
        )
        .route(
            "/cards/{card_id}/assignees/{user_id}",
            delete(unassign_user),
        )
        .route(
            "/cards/{card_id}/comments",
            post(create_comment).get(list_comments),
        )
}

async fn create_card(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(list_id): Path<Uuid>,
    Json(req): Json<CreateCardRequest>,
) -> AppResult<Json<CardResponse>> {
    Ok(Json(
        service::cards::create(&state, auth.user_id, list_id, req).await?,
    ))
}

async fn update_card(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCardRequest>,
) -> AppResult<Json<CardResponse>> {
    Ok(Json(
        service::cards::update(&state, auth.user_id, id, req).await?,
    ))
}

async fn delete_card(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    service::cards::delete(&state, auth.user_id, id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn move_card(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<MoveRequest>,
) -> AppResult<Json<CardResponse>> {
    Ok(Json(
        service::cards::move_card(&state, auth.user_id, id, req).await?,
    ))
}

// ----- 卡片标签 -----

async fn attach_label(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(card_id): Path<Uuid>,
    Json(req): Json<AttachLabelRequest>,
) -> AppResult<Json<serde_json::Value>> {
    service::card_labels::attach(&state, auth.user_id, card_id, req.label_id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn list_card_labels(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(card_id): Path<Uuid>,
) -> AppResult<Json<Vec<LabelResponse>>> {
    Ok(Json(
        service::card_labels::list_for_card(&state, auth.user_id, card_id).await?,
    ))
}

async fn detach_label(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((card_id, label_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<serde_json::Value>> {
    service::card_labels::detach(&state, auth.user_id, card_id, label_id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

// ----- 卡片负责人 -----

async fn assign_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(card_id): Path<Uuid>,
    Json(req): Json<AssignRequest>,
) -> AppResult<Json<serde_json::Value>> {
    service::card_assignees::assign(&state, auth.user_id, card_id, req.user_id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn list_assignees(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(card_id): Path<Uuid>,
) -> AppResult<Json<Vec<UserResponse>>> {
    Ok(Json(
        service::card_assignees::list_for_card(&state, auth.user_id, card_id).await?,
    ))
}

async fn unassign_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((card_id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<serde_json::Value>> {
    service::card_assignees::unassign(&state, auth.user_id, card_id, user_id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

// ----- 卡片评论 -----

async fn create_comment(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(card_id): Path<Uuid>,
    Json(req): Json<CreateCommentRequest>,
) -> AppResult<Json<CommentResponse>> {
    Ok(Json(
        service::card_comments::create(&state, auth.user_id, card_id, req).await?,
    ))
}

async fn list_comments(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(card_id): Path<Uuid>,
) -> AppResult<Json<Vec<CommentResponse>>> {
    Ok(Json(
        service::card_comments::list_by_card(&state, auth.user_id, card_id).await?,
    ))
}
