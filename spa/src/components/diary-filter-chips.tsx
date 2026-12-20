import { X } from "lucide-react"
import { useTranslation } from "react-i18next"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import type { DiaryFilterSearch } from "@/lib/diary-filter-search"

type DiaryFilterChipsProps = {
  search: DiaryFilterSearch
  onClearGenre: () => void
  onClearPerson: () => void
}

/** The Genre and Person a drill-down set; each can be removed, never picked here. */
export function DiaryFilterChips({ search, onClearGenre, onClearPerson }: DiaryFilterChipsProps) {
  const { t } = useTranslation()
  if (!search.genre && !search.person) return null

  return (
    <div className="flex flex-wrap gap-2">
      {search.genre && (
        <Chip label={`${t("diaryFilter.genre")}: ${search.genre}`} onRemove={onClearGenre} />
      )}
      {search.person && search.role && (
        <Chip
          label={`${t(`diaryFilter.role.${search.role}`)}: ${search.name ?? `#${search.person}`}`}
          onRemove={onClearPerson}
        />
      )}
    </div>
  )
}

function Chip({ label, onRemove }: { label: string; onRemove: () => void }) {
  const { t } = useTranslation()
  return (
    <Badge variant="secondary" className="gap-1 py-0.5 pr-0.5 pl-2.5">
      {label}
      <Button
        variant="ghost"
        size="icon"
        className="size-5 rounded-full"
        aria-label={t("diaryFilter.remove", { label })}
        onClick={onRemove}
      >
        <X className="size-3" />
      </Button>
    </Badge>
  )
}
