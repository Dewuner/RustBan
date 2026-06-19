use axum::extract::{Path, State};
use axum::routing::{patch, post};
use axum::{Json, Router};
use uuid::Uuid;

use crate::dto::{CreateListRequest, ListResponse, MoveRequest, UpdateListRequest};
use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::service;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/boards/{board_id}/lists", post(create_list))
        .route("/lists/{id}", patch(update_list).delete(delete_list))
        .route("/lists/{id}/move", post(move_list))
}

async fn create_list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(board_id): Path<Uuid>,
    Json(req): Json<CreateListRequest>,
) -> AppResult<Json<ListResponse>> {
    Ok(Json(
        service::lists::create(&state, auth.user_id, board_id, req).await?,
    ))
}

async fn update_list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateListRequest>,
) -> AppResult<Json<ListResponse>> {
    Ok(Json(
        service::lists::update(&state, auth.user_id, id, req).await?,
    ))
}

async fn delete_list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    service::lists::delete(&state, auth.user_id, id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn move_list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<MoveRequest>,
) -> AppResult<Json<ListResponse>> {
    Ok(Json(
        service::lists::move_list(&state, auth.user_id, id, req).await?,
    ))
}
