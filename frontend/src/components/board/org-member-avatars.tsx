"use client";

import { Avatar } from "@/components/ui/avatar";
import { AvatarGroup, type AvatarItem } from "@/components/ui/avatar-group";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import type { Member } from "@/lib/types";

function RoleBadge({ role }: { role: string }) {
  if (role === "owner") {
    return (
      <span className="rounded-full bg-primary px-2 py-0.5 text-[10px] font-medium text-primary-foreground">
        所有者
      </span>
    );
  }
  return (
    <span className="rounded-full bg-secondary px-2 py-0.5 text-[10px] font-medium text-secondary-foreground">
      成员
    </span>
  );
}

/**
 * 组织成员头像组：hover 单枚头像显示姓名，点击整组弹出完整成员名单（含角色）。
 */
export function OrgMemberAvatars({ members }: { members: Member[] }) {
  if (members.length === 0) return null;

  const items: AvatarItem[] = members.map((m) => ({
    id: m.id,
    name: m.name,
    avatarUrl: m.avatar_url,
  }));

  return (
    <Popover>
      <PopoverTrigger className="cursor-pointer appearance-none rounded-full border-0 bg-transparent p-0 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring">
        <AvatarGroup members={items} />
      </PopoverTrigger>
      <PopoverContent align="end" className="w-64">
        <p className="mb-2 text-xs font-semibold text-muted-foreground">
          成员 · {members.length}
        </p>
        <ul className="space-y-1">
          {members.map((m) => (
            <li key={m.id} className="flex items-center gap-2 py-1">
              <Avatar name={m.name} avatarUrl={m.avatar_url} className="h-7 w-7" />
              <div className="min-w-0 flex-1">
                <p className="truncate text-sm font-medium">{m.name}</p>
              </div>
              <RoleBadge role={m.role} />
            </li>
          ))}
        </ul>
      </PopoverContent>
    </Popover>
  );
}
