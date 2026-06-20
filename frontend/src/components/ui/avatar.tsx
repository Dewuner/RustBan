import { cn } from "@/lib/utils";

/** 头像：avatar_url 有值用图片，否则取名字前两位的字母头像。 */
export function Avatar({
  name,
  avatarUrl,
  className,
}: {
  name: string;
  avatarUrl?: string | null;
  className?: string;
}) {
  const size = className || "h-8 w-8";
  if (avatarUrl) {
    return (
      // 头像来自外部 URL（用户上传），暂用 <img>；接入 next/image 需配 remotePatterns，作后续优化
      // eslint-disable-next-line @next/next/no-img-element
      <img
        src={avatarUrl}
        alt={name}
        title={name}
        className={cn("rounded-full object-cover shrink-0", size)}
      />
    );
  }
  const initials = name.trim().slice(0, 2).toUpperCase();
  return (
    <div
      className={cn(
        "flex items-center justify-center rounded-full bg-primary text-primary-foreground text-xs font-semibold shrink-0 overflow-hidden",
        size,
      )}
      title={name}
    >
      {initials}
    </div>
  );
}
