import { createFileRoute } from "@tanstack/react-router"
import { useCallback, useState } from "react"
import { useTranslation } from "react-i18next"
import { BookOpen, Pencil } from "lucide-react"
import { ReviewSheet } from "@/components/review-sheet"
import { ReviewDetailSheet } from "@/components/review-detail-sheet"
import { EditableContextMenu } from "@/components/editable-context-menu"
import { MovieCard } from "@/components/movie-card"
import { EmptyState } from "@/components/empty-state"
import { SwipeToDelete } from "@/components/swipe-to-delete"
import { WatchMediumBadge } from "@/components/watch-medium-badge"
import { VirtualList } from "@/components/virtual-list"
import { Button } from "@/components/ui/button"
import { DiaryFilterBar } from "@/components/diary-filter-bar"
import { DiarySummaryCard } from "@/components/diary-summary-card"
import { Skeleton } from "@/components/ui/skeleton"
import { useAuth } from "@/components/auth-provider"
import { useInfiniteDiary, useDeleteReview, useDiarySummary } from "@/features/diary"
import { monthBounds, type PeriodBounds } from "@/lib/periods"
import { useDocumentTitle } from "@/hooks/use-document-title"
import type { DiaryEntryDto } from "@/lib/api/common"

type DiarySearch = {
  from?: string
  to?: string
  /** Comma-separated Watch Mediums, `unspecified` included. */
  medium?: string
  /** Explicit all-time Period; without any bounds the Diary shows this month. */
  all?: true
}

const isDay = (v: unknown): v is string => typeof v === "string" && /^\d{4}-\d{2}-\d{2}$/.test(v)

export const Route = createFileRoute("/_app/diary")({
  validateSearch: (search: Record<string, unknown>): DiarySearch => ({
    from: isDay(search.from) ? search.from : undefined,
    to: isDay(search.to) ? search.to : undefined,
    medium: typeof search.medium === "string" && search.medium ? search.medium : undefined,
    all: search.all === true || search.all === "true" ? true : undefined,
  }),
  component: DiaryPage,
})

function groupByDate(items: DiaryEntryDto[]) {
  const groups: Record<string, DiaryEntryDto[]> = {}
  for (const entry of items) {
    const date = entry.review.watched_at.slice(0, 10)
    ;(groups[date] ??= []).push(entry)
  }
  return Object.entries(groups).sort(([a], [b]) => b.localeCompare(a))
}

function DiaryPage() {
  const { t } = useTranslation()
  const { auth } = useAuth()
  useDocumentTitle(t("diary.title"))
  const search = Route.useSearch()
  const navigate = Route.useNavigate()

  const period: PeriodBounds = search.all
    ? {}
    : search.from || search.to
      ? { from: search.from, to: search.to }
      : monthBounds(new Date())
  const mediums = search.medium ? search.medium.split(",") : []
  const filter = { ...period, medium: search.medium }

  const { data, isPending, hasNextPage, isFetchingNextPage, fetchNextPage } = useInfiniteDiary({
    sort_by: "desc",
    user_id: auth?.user_id,
    ...filter,
  })
  const summary = useDiarySummary(filter, !!auth?.user_id)
  const deleteReview = useDeleteReview()
  const [editingEntry, setEditingEntry] = useState<DiaryEntryDto | null>(null)
  const [detailEntry, setDetailEntry] = useState<DiaryEntryDto | null>(null)

  const grouped = groupByDate(data?.pages.flatMap((p) => p.items) ?? [])
  const loadMore = useCallback(() => fetchNextPage(), [fetchNextPage])

  type FlatItem =
    | { type: "header"; date: string }
    | { type: "entry"; entry: DiaryEntryDto }

  const flatItems: FlatItem[] = grouped.flatMap(([date, entries]) => [
    { type: "header" as const, date },
    ...entries.map((entry) => ({ type: "entry" as const, entry })),
  ])

  function setPeriod(next: PeriodBounds) {
    navigate({
      search: (prev) => ({
        medium: prev.medium,
        from: next.from,
        to: next.to,
        all: !next.from && !next.to ? true : undefined,
      }),
    })
  }

  function setMediums(next: string[]) {
    navigate({ search: (prev) => ({ ...prev, medium: next.length ? next.join(",") : undefined }) })
  }

  return (
    <div className="space-y-4 p-4">
      <h1 className="text-lg font-bold">{t("diary.title")}</h1>

      <DiaryFilterBar
        period={period}
        mediums={mediums}
        onPeriodChange={setPeriod}
        onMediumsChange={setMediums}
      />

      <DiarySummaryCard summary={summary.data} isPending={summary.isPending} />

      {isPending && <DiarySkeleton />}

      {!isPending && grouped.length === 0 && (
        <EmptyState icon={BookOpen} title={t("diary.noEntries")} description={t("diary.nothingLogged")} />
      )}

      {flatItems.length > 0 && (
        <VirtualList
          items={flatItems}
          estimateSize={80}
          hasMore={!!hasNextPage}
          isFetching={isFetchingNextPage}
          onLoadMore={loadMore}
          renderItem={(item) =>
            item.type === "header" ? (
              <h2 className="pt-2 text-xs font-medium text-muted-foreground">{item.date}</h2>
            ) : (
              <SwipeToDelete
                onDelete={() => deleteReview.mutate(item.entry.review.id)}
                confirmTitle={t("diary.deleteReview")}
                confirmDescription={`${item.entry.movie.title} — ${item.entry.review.watched_at.slice(0, 10)}`}
              >
                <EditableContextMenu onEdit={() => setEditingEntry(item.entry)}>
                  <MovieCard
                    movie={item.entry.movie}
                    rating={item.entry.review.rating}
                    comment={item.entry.review.comment}
                    variant="full"
                    onShowDetail={item.entry.review.comment ? () => setDetailEntry(item.entry) : undefined}
                    action={
                      <div className="flex items-center gap-1">
                        {item.entry.review.watch_medium && (
                          <WatchMediumBadge medium={item.entry.review.watch_medium} />
                        )}
                        <Button
                          variant="ghost"
                          size="icon"
                          className="hidden size-7 md:inline-flex"
                          onClick={(e) => { e.preventDefault(); setEditingEntry(item.entry) }}
                        >
                          <Pencil className="size-3.5" />
                        </Button>
                      </div>
                    }
                  />
                </EditableContextMenu>
              </SwipeToDelete>
            )
          }
        />
      )}

      {editingEntry && (
        <ReviewSheet
          key={editingEntry.review.id}
          mode="edit"
          open={!!editingEntry}
          onOpenChange={(open) => !open && setEditingEntry(null)}
          movie={editingEntry.movie}
          review={editingEntry.review}
        />
      )}

      {detailEntry && (
        <ReviewDetailSheet
          open={!!detailEntry}
          onOpenChange={(open) => !open && setDetailEntry(null)}
          movie={detailEntry.movie}
          review={detailEntry.review}
        />
      )}
    </div>
  )
}

function DiarySkeleton() {
  return (
    <div className="space-y-2">
      {[1, 2, 3].map((i) => (
        <div key={i} className="flex gap-3 rounded-xl bg-card p-3">
          <Skeleton className="h-[84px] w-14 rounded-lg" />
          <div className="flex-1 space-y-2">
            <Skeleton className="h-4 w-32" />
            <Skeleton className="h-3 w-24" />
          </div>
        </div>
      ))}
    </div>
  )
}
