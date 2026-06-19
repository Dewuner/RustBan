-- 拖拽排序读路径加速：ORDER BY position WHERE list_id/board_id =
-- 部分索引排除软删除行，与 list_by_list/list_by_board 查询完全匹配
CREATE INDEX IF NOT EXISTS idx_cards_list_position
    ON cards(list_id, position)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_lists_board_position
    ON lists(board_id, position)
    WHERE deleted_at IS NULL;
