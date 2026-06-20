"use client";

import { Avatar } from "@/components/ui/avatar";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

export interface AvatarItem {
  id: string;
  name: string;
  avatarUrl?: string | null;
}

/**
 * 头像堆叠（类 GitHub contributors）：最多 max 个 +「+N」占位。
 * 自带 TooltipProvider；每枚头像 hover 显示 name。
 */
export function AvatarGroup({
  members,
  max = 4,
  size = "h-8 w-8",
}: {
  members: AvatarItem[];
  max?: number;
  size?: string;
}) {
  const shown = members.slice(0, max);
  const rest = Math.max(0, members.length - shown.length);

  return (
    <TooltipProvider delayDuration={200}>
      <div className="flex -space-x-2">
        {shown.map((m) => (
          <Tooltip key={m.id}>
            <TooltipTrigger asChild>
              <span className="inline-flex rounded-full ring-2 ring-background cursor-default">
                <Avatar name={m.name} avatarUrl={m.avatarUrl} className={size} />
              </span>
            </TooltipTrigger>
            <TooltipContent>{m.name}</TooltipContent>
          </Tooltip>
        ))}
        {rest > 0 && (
          <div
            title={`还有 ${rest} 位成员`}
            className={cn(
              "flex items-center justify-center rounded-full bg-secondary text-secondary-foreground text-xs font-semibold ring-2 ring-background",
              size,
            )}
          >
            +{rest}
          </div>
        )}
      </div>
    </TooltipProvider>
  );
}
