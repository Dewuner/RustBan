-- 启用 CITEXT 扩展，用于 email 大小写不敏感的唯一约束
CREATE EXTENSION IF NOT EXISTS citext;
