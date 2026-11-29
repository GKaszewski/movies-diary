import { useState } from "react"
import { useTranslation } from "react-i18next"
import { toast } from "sonner"
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog"
import { Button } from "@/components/ui/button"
import { ModerationReasonField } from "@/components/moderation-reason-field"
import { useRemoveReview } from "@/features/admin"
import { ApiError } from "@/lib/api/client"

function removalErrorKey(err: unknown): string {
  if (err instanceof ApiError) {
    switch (err.status) {
      case 400:
        return "moderation.errors.reasonTooLong"
      case 403:
        return "moderation.errors.cannotRemove"
      case 404:
        return "moderation.errors.alreadyGone"
    }
  }
  return "moderation.errors.generic"
}

type Props = {
  open: boolean
  onOpenChange: (open: boolean) => void
  reviewId: string
  authorName: string
  movieTitle: string
}

export function RemoveReviewDialog({ open, onOpenChange, reviewId, authorName, movieTitle }: Props) {
  const { t } = useTranslation()
  const [reason, setReason] = useState("")
  const remove = useRemoveReview()

  const handleOpenChange = (next: boolean) => {
    if (!next) {
      setReason("")
      remove.reset()
    }
    onOpenChange(next)
  }

  const submit = () =>
    remove.mutate(
      { id: reviewId, reason },
      {
        onSuccess: () => {
          toast.success(t("moderation.reviewRemoved"))
          handleOpenChange(false)
        },
      },
    )

  return (
    <AlertDialog open={open} onOpenChange={handleOpenChange}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>
            {t("moderation.removeReviewTitle", { name: authorName, title: movieTitle })}
          </AlertDialogTitle>
          <AlertDialogDescription>{t("moderation.removeReviewWarning")}</AlertDialogDescription>
        </AlertDialogHeader>
        <ModerationReasonField
          id={`remove-review-reason-${reviewId}`}
          value={reason}
          onChange={setReason}
          disabled={remove.isPending}
        />
        {remove.error != null && (
          <p role="alert" className="text-xs text-red-400">
            {t(removalErrorKey(remove.error))}
          </p>
        )}
        <AlertDialogFooter>
          <Button variant="ghost" onClick={() => handleOpenChange(false)} disabled={remove.isPending}>
            {t("common.cancel")}
          </Button>
          <Button
            onClick={submit}
            disabled={remove.isPending}
            className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
          >
            {t("moderation.removeReview")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}
