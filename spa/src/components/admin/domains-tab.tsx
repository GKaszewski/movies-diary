import { useState } from "react"
import { useTranslation } from "react-i18next"
import { ShieldBan } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Skeleton } from "@/components/ui/skeleton"
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog"
import { EmptyState } from "@/components/empty-state"
import { ModerationReasonField, MODERATION_REASON_MAX_LENGTH } from "@/components/moderation-reason-field"
import { useAddBlockedDomain, useBlockedDomains, useRemoveBlockedDomain } from "@/features/admin"
import { ApiError } from "@/lib/api/client"
import { shortDate } from "@/lib/date"

function blockErrorKey(err: unknown): string {
  if (err instanceof ApiError && err.status === 400) return "admin.domains.invalid"
  return "admin.domains.failed"
}

export function DomainsTab() {
  const { t } = useTranslation()
  const { data: domains, isPending } = useBlockedDomains()
  const addDomain = useAddBlockedDomain()
  const [newDomain, setNewDomain] = useState("")
  const [reason, setReason] = useState("")
  const [unblocking, setUnblocking] = useState<string | null>(null)

  const handleAdd = () => {
    if (!newDomain.trim()) return
    addDomain.mutate(
      { domain: newDomain.trim(), reason: reason.trim() || undefined },
      {
        onSuccess: () => {
          setNewDomain("")
          setReason("")
        },
      },
    )
  }

  return (
    <div className="space-y-3">
      <form
        className="space-y-2 rounded-xl bg-card p-3"
        onSubmit={(e) => {
          e.preventDefault()
          handleAdd()
        }}
      >
        <div className="flex gap-2">
          <Input
            value={newDomain}
            onChange={(e) => setNewDomain(e.target.value)}
            placeholder={t("blocked.domainPlaceholder")}
            className="flex-1"
            disabled={addDomain.isPending}
          />
          <Button type="submit" disabled={addDomain.isPending || !newDomain.trim()} size="sm">
            {t("common.block")}
          </Button>
        </div>
        <Input
          value={reason}
          onChange={(e) => setReason(e.target.value)}
          maxLength={MODERATION_REASON_MAX_LENGTH}
          placeholder={t("moderation.reasonPlaceholder")}
          disabled={addDomain.isPending}
        />
        {addDomain.error != null && (
          <p role="alert" className="text-xs text-red-400">
            {t(blockErrorKey(addDomain.error))}
          </p>
        )}
      </form>

      {isPending ? (
        <div className="space-y-2">
          {[1, 2].map((i) => (
            <Skeleton key={i} className="h-12 rounded-xl" />
          ))}
        </div>
      ) : !domains?.length ? (
        <EmptyState icon={ShieldBan} title={t("blocked.noBlockedDomains")} />
      ) : (
        <div className="space-y-2">
          {domains.map((d) => (
            <div key={d.domain} className="flex items-center justify-between gap-3 rounded-xl bg-card p-3">
              <div className="min-w-0">
                <p className="truncate text-sm font-medium">{d.domain}</p>
                <p className="truncate text-xs text-muted-foreground">
                  {shortDate(d.blocked_at)}
                  {d.reason && ` · ${d.reason}`}
                </p>
              </div>
              <Button variant="outline" size="sm" onClick={() => setUnblocking(d.domain)}>
                {t("common.unblock")}
              </Button>
            </div>
          ))}
        </div>
      )}

      <UnblockDialog domain={unblocking} onClose={() => setUnblocking(null)} />
    </div>
  )
}

function UnblockDialog({ domain, onClose }: { domain: string | null; onClose: () => void }) {
  const { t } = useTranslation()
  const [reason, setReason] = useState("")
  const removeDomain = useRemoveBlockedDomain()

  const close = () => {
    setReason("")
    removeDomain.reset()
    onClose()
  }

  return (
    <AlertDialog open={!!domain} onOpenChange={(open) => !open && close()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("admin.domains.unblockTitle", { domain })}</AlertDialogTitle>
          <AlertDialogDescription>{t("admin.domains.unblockWarning")}</AlertDialogDescription>
        </AlertDialogHeader>
        <ModerationReasonField
          id="unblock-reason"
          value={reason}
          onChange={setReason}
          disabled={removeDomain.isPending}
        />
        {removeDomain.error != null && (
          <p role="alert" className="text-xs text-red-400">
            {t("admin.domains.failed")}
          </p>
        )}
        <AlertDialogFooter>
          <Button variant="ghost" onClick={close} disabled={removeDomain.isPending}>
            {t("common.cancel")}
          </Button>
          <Button
            disabled={removeDomain.isPending}
            onClick={() => domain && removeDomain.mutate({ domain, reason }, { onSuccess: close })}
          >
            {t("common.unblock")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}
