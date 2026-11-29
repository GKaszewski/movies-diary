import { useTranslation } from "react-i18next"
import { ChevronLeft, ChevronRight } from "lucide-react"
import { Button } from "@/components/ui/button"

type Props = {
  offset: number
  pageSize: number
  totalCount: number
  onOffsetChange: (offset: number) => void
}

export function AdminPager({ offset, pageSize, totalCount, onOffsetChange }: Props) {
  const { t } = useTranslation()
  if (totalCount <= pageSize) return null
  const last = Math.min(offset + pageSize, totalCount)

  return (
    <div className="flex items-center justify-between text-xs text-muted-foreground">
      <span>{t("admin.pageRange", { first: offset + 1, last, total: totalCount })}</span>
      <div className="flex gap-1">
        <Button
          variant="outline"
          size="icon"
          className="size-8"
          aria-label={t("admin.previousPage")}
          disabled={offset === 0}
          onClick={() => onOffsetChange(Math.max(0, offset - pageSize))}
        >
          <ChevronLeft className="size-4" />
        </Button>
        <Button
          variant="outline"
          size="icon"
          className="size-8"
          aria-label={t("admin.nextPage")}
          disabled={last >= totalCount}
          onClick={() => onOffsetChange(offset + pageSize)}
        >
          <ChevronRight className="size-4" />
        </Button>
      </div>
    </div>
  )
}
