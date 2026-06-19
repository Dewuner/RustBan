use axum::extract::{Path, State};
use axum::routing::patch;
use axum::{Json, Router};
use uuid::Uuid;

use crate::dto::{LabelResponse, UpdateLabelRequest};
use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::service;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/labels/{id}", patch(update_label).delete(delete_label))
}

async fn update_label(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateLabelRequest>,
) -> AppResult<Json<LabelResponse>> {
    Ok(Json(
        service::labels::update(&state, auth.user_id, id, req).await?,
    ))
}

async fn delete_label(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    service::labels::delete(&state, auth.user_id, id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}
