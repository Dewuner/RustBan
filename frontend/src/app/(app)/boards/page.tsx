"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { api } from "@/lib/api";
import type { Board, Member, Organization } from "@/lib/types";
import { OrgMemberAvatars } from "@/components/board/org-member-avatars";
import { Card } from "@/components/ui/card";
import { Plus } from "lucide-react";

export default function BoardsPage() {
  const router = useRouter();
  const [groups, setGroups] = useState<{ org: Organization; boards: Board[]; members: Member[] }[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    (async () => {
      try {
        const orgs = await api.get<Organization[]>("/organizations");
        const data: { org: Organization; boards: Board[]; members: Member[] }[] = [];
        for (const o of orgs) {
          const [bs, ms] = await Promise.all([
            api.get<Board[]>(`/organizations/${o.id}/boards`),
            api.get<Member[]>(`/organizations/${o.id}/members`).catch(() => [] as Member[]),
          ]);
          data.push({ org: o, boards: bs, members: ms });
        }
        setGroups(data);
        // 若有看板，直接进入第一个
        if (data.length && data[0].boards.length) {
          router.replace(`/boards/${data[0].boards[0].id}`);
        }
      } finally {
        setLoading(false);
      }
    })();
  }, [router]);

  if (loading) return <div className="p-8 text-muted-foreground">加载中…</div>;

  return (
    <div className="p-8 overflow-y-auto">
      <h1 className="text-2xl font-semibold mb-6">我的看板</h1>
      {groups.length === 0 ? (
        <Card className="p-12 text-center text-muted-foreground">
          还没有组织或看板。点击左下角「+」创建一个组织，再在其中新建看板。
        </Card>
      ) : (
        <div className="space-y-8">
          {groups.map(({ org, boards, members }) => (
            <div key={org.id}>
              <div className="mb-3 flex items-center justify-between gap-2">
                <h2 className="text-sm font-semibold text-muted-foreground">{org.name}</h2>
                <OrgMemberAvatars members={members} />
              </div>
              <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
                {boards.map((b) => (
                  <button key={b.id} onClick={() => router.push(`/boards/${b.id}`)}>
                    <Card className="p-5 text-left hover:shadow-md hover:border-primary/40 transition-all h-full bg-gradient-to-br from-card to-secondary/30">
                      <Plus className="h-4 w-4 mb-3 text-primary" />
                      <p className="font-semibold">{b.name}</p>
                    </Card>
                  </button>
                ))}
                {boards.length === 0 && (
                  <p className="text-sm text-muted-foreground py-4">该组织还没有看板</p>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
