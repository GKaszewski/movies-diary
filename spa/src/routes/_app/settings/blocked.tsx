import { createFileRoute, Link } from "@tanstack/react-router"
import { useTranslation } from "react-i18next"
import { ArrowLeft, ShieldBan } from "lucide-react"
import { Button } from "@/components/ui/button"
import { EmptyState } from "@/components/empty-state"
import { Skeleton } from "@/components/ui/skeleton"
import { useBlockedActors, useUnblockActor } from "@/features/social"
import { useDocumentTitle } from "@/hooks/use-document-title"

export const Route = createFileRoute("/_app/settings/blocked")({
  component: BlockedPage,
})

function BlockedPage() {
  const { t } = useTranslation()
  useDocumentTitle(t("blocked.title"))

  return (
    <div className="space-y-4 p-4">
      <div className="flex items-center gap-3">
        <Link to="/settings" className="text-muted-foreground">
          <ArrowLeft className="size-5" />
        </Link>
        <h1 className="text-lg font-bold">{t("blocked.title")}</h1>
      </div>

      <UsersTab />
    </div>
  )
}

function UsersTab() {
  const { t } = useTranslation()
  const { data: actors, isPending } = useBlockedActors()
  const unblock = useUnblockActor()

  if (isPending) {
    return (
      <div className="space-y-2">
        {[1, 2].map((i) => (
          <Skeleton key={i} className="h-12 rounded-xl" />
        ))}
      </div>
    )
  }

  if (!actors?.length) {
    return <EmptyState icon={ShieldBan} title={t("blocked.noBlockedUsers")} />
  }

  return (
    <div className="space-y-2">
      {actors.map((a) => (
        <div
          key={a.url}
          className="flex items-center justify-between rounded-xl bg-card p-3"
        >
          <div>
            <p className="text-sm font-medium">
              {a.display_name || a.handle}
            </p>
            {a.display_name && (
              <p className="text-xs text-muted-foreground">{a.handle}</p>
            )}
          </div>
          <Button
            variant="outline"
            size="sm"
            onClick={() => unblock.mutate({ actor_url: a.url })}
          >
            {t("common.unblock")}
          </Button>
        </div>
      ))}
    </div>
  )
}
