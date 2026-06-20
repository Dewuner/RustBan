export type ID = string;

export interface User {
  id: ID;
  email: string;
  name: string;
  avatar_url: string | null;
  status: string;
  created_at: string;
}

export interface Organization {
  id: ID;
  name: string;
  slug: string;
  owner_id: ID;
  created_at: string;
}

/** 组织成员（含用户展示信息）。 */
export interface Member {
  id: ID;
  user_id: ID;
  role: string; // "owner" | "member"
  name: string;
  email: string;
  avatar_url: string | null;
  joined_at: string;
}

export interface Board {
  id: ID;
  organization_id: ID;
  name: string;
  description: string | null;
  position: number;
  visibility: string;
  version: number;
  created_by: ID;
  created_at: string;
}

export interface Card {
  id: ID;
  list_id: ID;
  title: string;
  description: string | null;
  position: number;
  status: string;
  priority: number;
  due_date: string | null;
  created_by: ID;
  completed_at: string | null;
  version: number;
  created_at: string;
}

export interface List {
  id: ID;
  board_id: ID;
  name: string;
  position: number;
  version: number;
  cards: Card[];
}

export interface BoardDetail {
  board: Board;
  lists: List[];
}

export interface AuthResponse {
  access_token: string;
  refresh_token: string;
  expires_in: number;
  user: User;
}

/** 后端 outbox 推送的实时事件。 */
export interface OutboxEvent {
  id: number;
  organization_id: ID;
  aggregate_type: string;
  aggregate_id: ID;
  event_type: string;
  payload: Record<string, unknown> & Partial<Card & List & Board>;
  created_at: string;
}
