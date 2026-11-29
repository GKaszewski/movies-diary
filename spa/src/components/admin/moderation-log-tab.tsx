import { useState } from "react"
import { useTranslation } from "react-i18next"
import type { TFunction } from "i18next"
import { ScrollText } from "lucide-react"
import { Badge } from "@/components/ui/badge"
import { Skeleton } from "@/components/ui/skeleton"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { EmptyState } from "@/components/empty-state"
import { AdminPager } from "@/components/admin/admin-pager"
import { ADMIN_PAGE_SIZE, useModerationLog } from "@/features/admin"
import type { ModerationActionDto } from "@/features/admin"
import { timeAgo } from "@/lib/date"

function describeTarget(entry: ModerationActionDto, t: TFunction) {
  switch (entry.action) {
    case "review_removed":
      return t("admin.log.targetReview", {
        name: entry.target_username,
        title: entry.target_movie_title,
      })
    case "account_deleted":
      return entry.target_username ?? ""
    case "domain_blocked":
    case "domain_unblocked":
      return entry.target_domain ?? ""
  }
}

export function ModerationLogTab() {
  const { t } = useTranslation()
  const [offset, setOffset] = useState(0)
  const { data, isPending } = useModerationLog({ offset })

  if (isPending) {
    return (
      <div className="space-y-2">
        {[1, 2, 3].map((i) => (
          <Skeleton key={i} className="h-12 rounded-xl" />
        ))}
      </div>
    )
  }

  if (!data?.items.length) {
    return (
      <EmptyState icon={ScrollText} title={t("admin.log.empty")} description={t("admin.log.emptyDesc")} />
    )
  }

  return (
    <div className="space-y-3">
      <div className="rounded-xl bg-card">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>{t("admin.log.action")}</TableHead>
              <TableHead className="hidden sm:table-cell">{t("admin.log.admin")}</TableHead>
              <TableHead className="text-right">{t("admin.log.when")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {data.items.map((entry) => (
              <TableRow key={entry.id}>
                <TableCell className="max-w-0">
                  <div className="flex items-center gap-1.5">
                    <Badge variant={entry.action === "domain_unblocked" ? "outline" : "destructive"}>
                      {t(`admin.log.actions.${entry.action}`)}
                    </Badge>
                    <span className="truncate text-sm">{describeTarget(entry, t)}</span>
                  </div>
                  {entry.reason && (
                    <p className="mt-0.5 text-xs whitespace-normal text-muted-foreground">“{entry.reason}”</p>
                  )}
                  <p className="text-xs text-muted-foreground sm:hidden">{entry.admin_username}</p>
                </TableCell>
                <TableCell className="hidden text-xs text-muted-foreground sm:table-cell">
                  {entry.admin_username}
                </TableCell>
                <TableCell className="text-right text-xs whitespace-nowrap text-muted-foreground">
                  {timeAgo(entry.taken_at)}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
      <AdminPager
        offset={offset}
        pageSize={ADMIN_PAGE_SIZE}
        totalCount={data.total_count}
        onOffsetChange={setOffset}
      />
    </div>
  )
}
