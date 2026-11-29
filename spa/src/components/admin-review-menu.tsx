import { useState } from "react"
import { useTranslation } from "react-i18next"
import { MoreHorizontal, ShieldX } from "lucide-react"
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu"
import { Button } from "@/components/ui/button"
import { RemoveReviewDialog } from "@/components/remove-review-dialog"
import { useAuth } from "@/components/auth-provider"

type Props = {
  reviewId: string
  authorId: string
  authorName: string
  movieTitle: string
  isFederated: boolean
}

/**
 * An Admin's menu on someone else's local Review. Renders nothing for anyone else:
 * authors delete their own Reviews, and federated Reviews cannot be removed here.
 */
export function AdminReviewMenu({ reviewId, authorId, authorName, movieTitle, isFederated }: Props) {
  const { t } = useTranslation()
  const { auth, isAdmin } = useAuth()
  const [removing, setRemoving] = useState(false)

  if (!isAdmin || isFederated || authorId === auth?.user_id) return null

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button
            variant="ghost"
            size="icon"
            className="relative z-10 size-7"
            aria-label={t("moderation.menuLabel")}
          >
            <MoreHorizontal className="size-4" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem variant="destructive" onClick={() => setRemoving(true)}>
            <ShieldX className="mr-2 size-3.5" />
            {t("moderation.removeReview")}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <RemoveReviewDialog
        open={removing}
        onOpenChange={setRemoving}
        reviewId={reviewId}
        authorName={authorName}
        movieTitle={movieTitle}
      />
    </>
  )
}
