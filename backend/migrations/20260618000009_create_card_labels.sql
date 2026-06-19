-- 卡片-标签 多对多关联
CREATE TABLE card_labels (
    card_id  UUID NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
    label_id UUID NOT NULL REFERENCES labels(id) ON DELETE CASCADE,
    PRIMARY KEY (card_id, label_id)
);

CREATE INDEX idx_card_labels_label ON card_labels (label_id);
