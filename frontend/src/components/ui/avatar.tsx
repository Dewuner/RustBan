import { cn } from "@/lib/utils";

/** 字母头像（取名字前两位）。 */
export function Avatar({
  name,
  className,
}: {
  name: string;
  className?: string;
}) {
  const initials = name.trim().slice(0, 2).toUpperCase();
  return (
    <div
      className={cn(
        "flex items-center justify-center rounded-full bg-primary text-primary-foreground text-xs font-semibold shrink-0",
        className || "h-8 w-8",
      )}
      title={name}
    >
      {initials}
    </div>
  );
}
