"use client";

import { useEffect, useState } from "react";
import { useRouter, useParams } from "next/navigation";
import { api, ApiError } from "@/lib/api";
import { useAuthStore } from "@/stores/auth";
import type { Board, Organization } from "@/lib/types";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Avatar } from "@/components/ui/avatar";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
  DialogClose,
} from "@/components/ui/dialog";
import { Plus, LayoutGrid, LogOut, LogIn, ChevronDown } from "lucide-react";
import { cn } from "@/lib/utils";

export function Sidebar() {
  const router = useRouter();
  const params = useParams();
  const currentBoardId = params?.id as string | undefined;
  const user = useAuthStore((s) => s.user);
  const logout = useAuthStore((s) => s.logout);
  const [orgs, setOrgs] = useState<Organization[]>([]);
  const [boards, setBoards] = useState<Record<string, Board[]>>({});
  const [expanded, setExpanded] = useState<string | null>(null);

  const reload = async () => {
    const orgList = await api.get<Organization[]>("/organizations");
    setOrgs(orgList);
    const b: Record<string, Board[]> = {};
    await Promise.all(
      orgList.map(async (o) => {
        b[o.id] = await api.get<Board[]>(`/organizations/${o.id}/boards`);
      }),
    );
    setBoards(b);
    if (!expanded && orgList[0]) setExpanded(orgList[0].id);
  };

  useEffect(() => {
    reload();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // 创建组织
  const [orgDialog, setOrgDialog] = useState(false);
  const [orgName, setOrgName] = useState("");
  const [orgSlug, setOrgSlug] = useState("");
  const submitOrg = async () => {
    if (!orgName.trim()) return;
    await api.post("/organizations", {
      name: orgName.trim(),
      slug: orgSlug.trim() || orgName.trim().toLowerCase().replace(/\s+/g, "-"),
    });
    setOrgName("");
    setOrgSlug("");
    setOrgDialog(false);
    reload();
  };

  // 加入组织（按 slug）
  const [joinDialog, setJoinDialog] = useState(false);
  const [joinSlug, setJoinSlug] = useState("");
  const [joinError, setJoinError] = useState("");
  const submitJoin = async () => {
    setJoinError("");
    try {
      await api.post("/organizations/join", { slug: joinSlug.trim() });
      setJoinSlug("");
      setJoinDialog(false);
      reload();
    } catch (e) {
      setJoinError(
        e instanceof ApiError
          ? e.code === "not_found"
            ? "找不到该组织（slug 不存在）"
            : e.message
          : "加入失败",
      );
    }
  };

  // 创建看板
  const [boardDialogOrgId, setBoardDialogOrgId] = useState<string | null>(null);
  const [boardName, setBoardName] = useState("");
  const submitBoard = async () => {
    if (!boardDialogOrgId || !boardName.trim()) return;
    const board = await api.post<Board>(`/organizations/${boardDialogOrgId}/boards`, {
      name: boardName.trim(),
    });
    setBoardName("");
    setBoardDialogOrgId(null);
    reload();
    router.push(`/boards/${board.id}`);
  };

  return (
    <aside className="flex w-64 shrink-0 flex-col border-r bg-card/70 backdrop-blur-xl">
      <div className="flex items-center gap-2 p-4 border-b">
        <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary text-primary-foreground font-bold">
          R
        </div>
        <span className="font-semibold tracking-tight">RustBan</span>
      </div>

      <nav className="flex-1 overflow-y-auto px-2 py-3 space-y-1">
        <button
          onClick={() => router.push("/boards")}
          className={cn(
            "flex w-full items-center gap-2 rounded-md px-3 py-2 text-sm hover:bg-secondary",
            !currentBoardId && "bg-secondary font-medium",
          )}
        >
          <LayoutGrid className="h-4 w-4" /> 全部看板
        </button>

        {orgs.map((org) => {
          const isOpen = expanded === org.id;
          return (
            <div key={org.id} className="pt-2">
              <div className="group flex items-center gap-1 rounded-md px-2 py-1 hover:bg-secondary">
                <button
                  onClick={() => setExpanded(isOpen ? null : org.id)}
                  className="flex flex-1 items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-muted-foreground"
                >
                  <ChevronDown
                    className={cn("h-3 w-3 transition-transform", !isOpen && "-rotate-90")}
                  />
                  <span className="truncate">{org.name}</span>
                </button>
                <Dialog
                  open={boardDialogOrgId === org.id}
                  onOpenChange={(o) => setBoardDialogOrgId(o ? org.id : null)}
                >
                  <DialogTrigger asChild>
                    <button
                      className="opacity-0 group-hover:opacity-100 transition-opacity p-1 rounded hover:bg-secondary-foreground/10"
                      title="新建看板"
                    >
                      <Plus className="h-3.5 w-3.5" />
                    </button>
                  </DialogTrigger>
                  <DialogContent>
                    <DialogHeader>
                      <DialogTitle>在「{org.name}」中新建看板</DialogTitle>
                    </DialogHeader>
                    <div className="space-y-3">
                      <div className="space-y-2">
                        <Label>看板名称</Label>
                        <Input
                          value={boardName}
                          onChange={(e) => setBoardName(e.target.value)}
                          autoFocus
                          onKeyDown={(e) => e.key === "Enter" && submitBoard()}
                        />
                      </div>
                      <div className="flex justify-end gap-2">
                        <DialogClose asChild>
                          <Button variant="ghost">取消</Button>
                        </DialogClose>
                        <Button onClick={submitBoard} disabled={!boardName.trim()}>
                          创建
                        </Button>
                      </div>
                    </div>
                  </DialogContent>
                </Dialog>
              </div>

              {isOpen &&
                (boards[org.id] || []).map((b) => (
                  <button
                    key={b.id}
                    onClick={() => router.push(`/boards/${b.id}`)}
                    className={cn(
                      "flex w-full items-center rounded-md px-3 py-1.5 pl-8 text-sm hover:bg-secondary",
                      currentBoardId === b.id && "bg-secondary font-medium text-primary",
                    )}
                  >
                    <span className="truncate">{b.name}</span>
                  </button>
                ))}
            </div>
          );
        })}
      </nav>

      <div className="border-t p-2 space-y-1">
        <Dialog open={orgDialog} onOpenChange={setOrgDialog}>
          <DialogTrigger asChild>
            <Button variant="ghost" size="sm" className="w-full justify-start gap-2">
              <Plus className="h-4 w-4" /> 新建组织
            </Button>
          </DialogTrigger>
          <DialogContent>
            <DialogHeader>
              <DialogTitle>新建组织</DialogTitle>
            </DialogHeader>
            <div className="space-y-3">
              <div className="space-y-2">
                <Label>组织名称</Label>
                <Input value={orgName} onChange={(e) => setOrgName(e.target.value)} autoFocus />
              </div>
              <div className="space-y-2">
                <Label>标识（slug，可选）</Label>
                <Input
                  value={orgSlug}
                  onChange={(e) => setOrgSlug(e.target.value)}
                  placeholder="自动从名称生成"
                />
                <p className="text-xs text-muted-foreground">
                  slug 全局唯一，其他人可通过它加入你的组织
                </p>
              </div>
              <div className="flex justify-end gap-2">
                <DialogClose asChild>
                  <Button variant="ghost">取消</Button>
                </DialogClose>
                <Button onClick={submitOrg} disabled={!orgName.trim()}>
                  创建
                </Button>
              </div>
            </div>
          </DialogContent>
        </Dialog>

        <Dialog open={joinDialog} onOpenChange={setJoinDialog}>
          <DialogTrigger asChild>
            <Button variant="ghost" size="sm" className="w-full justify-start gap-2">
              <LogIn className="h-4 w-4" /> 加入组织
            </Button>
          </DialogTrigger>
          <DialogContent>
            <DialogHeader>
              <DialogTitle>加入组织</DialogTitle>
            </DialogHeader>
            <div className="space-y-3">
              <div className="space-y-2">
                <Label>组织标识（slug）</Label>
                <Input
                  value={joinSlug}
                  onChange={(e) => setJoinSlug(e.target.value)}
                  placeholder="如 01"
                  autoFocus
                  onKeyDown={(e) => e.key === "Enter" && submitJoin()}
                />
                <p className="text-xs text-muted-foreground">
                  向组织创建者询问 slug（创建组织时填写的标识）
                </p>
              </div>
              {joinError && <p className="text-sm text-destructive">{joinError}</p>}
              <div className="flex justify-end gap-2">
                <DialogClose asChild>
                  <Button variant="ghost">取消</Button>
                </DialogClose>
                <Button onClick={submitJoin} disabled={!joinSlug.trim()}>
                  加入
                </Button>
              </div>
            </div>
          </DialogContent>
        </Dialog>

        <div className="flex items-center gap-2 rounded-md px-2 py-2">
          <Avatar name={user?.name || "?"} className="h-8 w-8" />
          <div className="flex-1 min-w-0">
            <p className="text-sm font-medium truncate">{user?.name}</p>
            <p className="text-xs text-muted-foreground truncate">{user?.email}</p>
          </div>
          <Button
            variant="ghost"
            size="icon"
            onClick={() => {
              logout();
              router.replace("/login");
            }}
            title="登出"
          >
            <LogOut className="h-4 w-4" />
          </Button>
        </div>
      </div>
    </aside>
  );
}
