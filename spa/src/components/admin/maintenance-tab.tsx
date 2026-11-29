import { useTranslation } from "react-i18next"
import { useMutation } from "@tanstack/react-query"
import { RefreshCw } from "lucide-react"
import { Button } from "@/components/ui/button"
import { reindexSearch } from "@/features/admin"

export function MaintenanceTab() {
  const { t } = useTranslation()
  const reindex = useMutation({
    mutationFn: reindexSearch,
  })

  return (
    <div className="divide-y divide-border rounded-xl bg-card">
      <div className="flex items-center gap-3 p-3">
        <span className="text-muted-foreground">
          <RefreshCw className={`size-4 ${reindex.isPending ? "animate-spin" : ""}`} />
        </span>
        <div className="flex-1">
          <p className="text-sm font-medium">{t("settings.rebuildSearch")}</p>
          <p className="text-xs text-muted-foreground">
            {reindex.isSuccess ? t("settings.rebuildSearchDone") : t("settings.rebuildSearchDesc")}
          </p>
        </div>
        <Button variant="outline" size="sm" onClick={() => reindex.mutate()} disabled={reindex.isPending}>
          {reindex.isPending ? t("common.generating") : t("common.run")}
        </Button>
      </div>
    </div>
  )
}
