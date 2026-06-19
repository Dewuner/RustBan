use uuid::Uuid;
use validator::Validate;

use crate::domain::List;
use crate::domain::ordering::{GAP, midpoint, needs_rebalance, rebalanced_positions};
use crate::dto::{CreateListRequest, ListResponse, MoveRequest, UpdateListRequest};
use crate::error::{AppError, AppResult};
use crate::repository::lists::CreateList;
use crate::repository::{boards, lists, outbox};
use crate::state::AppState;

use super::{event, require_member};

pub async fn create(
    state: &AppState,
    user_id: Uuid,
    board_id: Uuid,
    req: CreateListRequest,
) -> AppResult<ListResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let board = boards::find_by_id(&state.pg, board_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, board.organization_id, user_id).await?;

    let max_pos = lists::max_position(&state.pg, board_id).await?;
    let mut tx = state.pg.begin().await?;
    let list = lists::create(
        &mut *tx,
        CreateList {
            id: Uuid::now_v7(),
            organization_id: board.organization_id,
            board_id,
            name: req.name,
            position: max_pos + GAP,
        },
    )
    .await?;
    let resp = list_into_response(list);
    outbox::insert(
        &mut *tx,
        event(
            board.organization_id,
            "list",
            resp.id,
            "list.created",
            &resp,
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn update(
    state: &AppState,
    user_id: Uuid,
    list_id: Uuid,
    req: UpdateListRequest,
) -> AppResult<ListResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let list = lists::find_by_id(&state.pg, list_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, list.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    let updated = lists::update_name(&mut *tx, list_id, &req.name, req.version)
        .await?
        .ok_or_else(|| AppError::Conflict("版本冲突，请刷新后重试".into()))?;
    let resp = list_into_response(updated);
    outbox::insert(
        &mut *tx,
        event(list.organization_id, "list", resp.id, "list.updated", &resp),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn delete(state: &AppState, user_id: Uuid, list_id: Uuid) -> AppResult<()> {
    let list = lists::find_by_id(&state.pg, list_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, list.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    lists::soft_delete(&mut *tx, list_id).await?;
    outbox::insert(
        &mut *tx,
        event(
            list.organization_id,
            "list",
            list_id,
            "list.deleted",
            serde_json::json!({ "id": list_id }),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// 在看板内移动列（相对定位 after_id）+ 事件。
/// 事务内对看板取 advisory lock 串行化并发，杜绝 position 碰撞。
pub async fn move_list(
    state: &AppState,
    user_id: Uuid,
    list_id: Uuid,
    req: MoveRequest,
) -> AppResult<ListResponse> {
    let list = lists::find_by_id(&state.pg, list_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, list.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    let lock_key = format!("list:board:{}", list.board_id);
    crate::repository::advisory_xact_lock(&mut *tx, &lock_key).await?;
    let mut board_lists = lists::list_by_board(&mut *tx, list.board_id).await?;
    board_lists.retain(|l| l.id != list_id);

    let (prev, next) = position_bounds(&board_lists, req.after_id)?;

    let moved = if needs_rebalance(prev, next) {
        let order = compute_order(&board_lists, list_id, req.after_id)?;
        let positions = rebalanced_positions(order.len());
        let mut result = None;
        for (lid, pos) in order.iter().zip(positions.iter()) {
            if *lid == list_id {
                result = Some(lists::move_to(&mut *tx, *lid, *pos).await?);
            } else {
                lists::set_position(&mut *tx, *lid, *pos).await?;
            }
        }
        result.ok_or(AppError::NotFound)?
    } else {
        lists::move_to(&mut *tx, list_id, midpoint(prev, next)).await?
    };

    let resp = list_into_response(moved);
    outbox::insert(
        &mut *tx,
        event(list.organization_id, "list", resp.id, "list.moved", &resp),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

fn list_into_response(l: List) -> ListResponse {
    ListResponse {
        id: l.id,
        board_id: l.board_id,
        name: l.name,
        position: l.position,
        version: l.version,
        cards: vec![],
    }
}

fn position_bounds(
    lists: &[List],
    after_id: Option<Uuid>,
) -> AppResult<(Option<f64>, Option<f64>)> {
    match after_id {
        None => Ok((None, lists.first().map(|l| l.position))),
        Some(aid) => {
            let idx = lists
                .iter()
                .position(|l| l.id == aid)
                .ok_or_else(|| AppError::BadRequest("after_id 不在目标看板中".into()))?;
            Ok((
                Some(lists[idx].position),
                lists.get(idx + 1).map(|l| l.position),
            ))
        }
    }
}

fn compute_order(lists: &[List], moving_id: Uuid, after_id: Option<Uuid>) -> AppResult<Vec<Uuid>> {
    let mut ids: Vec<Uuid> = lists.iter().map(|l| l.id).collect();
    let idx = match after_id {
        None => 0,
        Some(aid) => {
            ids.iter()
                .position(|&id| id == aid)
                .ok_or_else(|| AppError::BadRequest("after_id 无效".into()))?
                + 1
        }
    };
    ids.insert(idx, moving_id);
    Ok(ids)
}
