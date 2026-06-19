use uuid::Uuid;
use validator::Validate;

use crate::domain::Card;
use crate::domain::ordering::{GAP, midpoint, needs_rebalance, rebalanced_positions};
use crate::dto::{CardResponse, CreateCardRequest, MoveRequest, UpdateCardRequest};
use crate::error::{AppError, AppResult};
use crate::repository::cards::CreateCard;
use crate::repository::{cards, lists, outbox};
use crate::state::AppState;

use super::{event, require_member};

pub async fn create(
    state: &AppState,
    user_id: Uuid,
    list_id: Uuid,
    req: CreateCardRequest,
) -> AppResult<CardResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let list = lists::find_by_id(&state.pg, list_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, list.organization_id, user_id).await?;

    let max_pos = cards::max_position(&state.pg, list_id).await?;
    let mut tx = state.pg.begin().await?;
    let card = cards::create(
        &mut *tx,
        CreateCard {
            id: Uuid::now_v7(),
            organization_id: list.organization_id,
            board_id: list.board_id,
            list_id,
            title: req.title,
            description: req.description,
            position: max_pos + GAP,
            created_by: user_id,
        },
    )
    .await?;
    let resp = CardResponse::from(card);
    outbox::insert(
        &mut *tx,
        event(list.organization_id, "card", resp.id, "card.created", &resp),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn update(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
    req: UpdateCardRequest,
) -> AppResult<CardResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;

    let completed_at = match req.status.as_str() {
        "done" => card.completed_at.or(Some(chrono::Utc::now())),
        "open" => None,
        other => return Err(AppError::BadRequest(format!("未知状态: {other}"))),
    };

    let mut tx = state.pg.begin().await?;
    let updated = cards::update(
        &mut *tx,
        card_id,
        &req.title,
        req.description.as_deref(),
        &req.status,
        completed_at,
        req.version,
    )
    .await?
    .ok_or_else(|| AppError::Conflict("版本冲突，请刷新后重试".into()))?;
    let resp = CardResponse::from(updated);
    outbox::insert(
        &mut *tx,
        event(card.organization_id, "card", resp.id, "card.updated", &resp),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn delete(state: &AppState, user_id: Uuid, card_id: Uuid) -> AppResult<()> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    cards::soft_delete(&mut *tx, card_id).await?;
    outbox::insert(
        &mut *tx,
        event(
            card.organization_id,
            "card",
            card_id,
            "card.deleted",
            serde_json::json!({ "id": card_id }),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// 移动卡片（可跨列，相对定位 after_id；禁止跨看板）+ 事件。
/// 事务内对目标列取 advisory lock 串行化并发，杜绝 position 碰撞。
pub async fn move_card(
    state: &AppState,
    user_id: Uuid,
    card_id: Uuid,
    req: MoveRequest,
) -> AppResult<CardResponse> {
    let card = cards::find_by_id(&state.pg, card_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, card.organization_id, user_id).await?;

    let target_list_id = req.list_id.unwrap_or(card.list_id);
    let target_list = lists::find_by_id(&state.pg, target_list_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if target_list.board_id != card.board_id {
        return Err(AppError::BadRequest("不能跨看板移动卡片".into()));
    }

    let mut tx = state.pg.begin().await?;
    // 串行化同列并发移动：后到事务读到前者 commit 后的最新快照
    let lock_key = format!("card:list:{}", target_list_id);
    crate::repository::advisory_xact_lock(&mut *tx, &lock_key).await?;
    let mut target_cards = cards::list_by_list(&mut *tx, target_list_id).await?;
    target_cards.retain(|c| c.id != card_id);

    // 过滤掉 after_id == card_id（前端 onDragOver 已移卡片，onDragEnd 可能传自身）
    let after_id = req.after_id.filter(|id| *id != card_id);
    let (prev, next) = position_bounds(&target_cards, after_id)?;

    let moved = if needs_rebalance(prev, next) {
        let order = compute_order(&target_cards, card_id, after_id)?;
        let positions = rebalanced_positions(order.len());
        let mut result = None;
        for (cid, pos) in order.iter().zip(positions.iter()) {
            if *cid == card_id {
                result = Some(cards::move_to(&mut *tx, card_id, target_list_id, *pos).await?);
            } else {
                cards::set_position(&mut *tx, *cid, *pos).await?;
            }
        }
        result.ok_or(AppError::NotFound)?
    } else {
        cards::move_to(&mut *tx, card_id, target_list_id, midpoint(prev, next)).await?
    };

    let resp = CardResponse::from(moved);
    outbox::insert(
        &mut *tx,
        event(card.organization_id, "card", resp.id, "card.moved", &resp),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

fn position_bounds(
    cards: &[Card],
    after_id: Option<Uuid>,
) -> AppResult<(Option<f64>, Option<f64>)> {
    match after_id {
        None => Ok((None, cards.first().map(|c| c.position))),
        Some(aid) => {
            let idx = cards
                .iter()
                .position(|c| c.id == aid)
                .ok_or_else(|| AppError::BadRequest("after_id 不在目标列中".into()))?;
            Ok((
                Some(cards[idx].position),
                cards.get(idx + 1).map(|c| c.position),
            ))
        }
    }
}

fn compute_order(cards: &[Card], moving_id: Uuid, after_id: Option<Uuid>) -> AppResult<Vec<Uuid>> {
    let mut ids: Vec<Uuid> = cards.iter().map(|c| c.id).collect();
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
