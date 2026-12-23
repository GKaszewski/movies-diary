import { Link } from "@tanstack/react-router"
import { useCallback, useEffect, useState } from "react"
import { useTranslation } from "react-i18next"
import { Bar, BarChart, XAxis, YAxis } from "recharts"
import { ChevronRight, Globe, Search, User } from "lucide-react"
import { startOfMonth } from "date-fns"
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@/components/ui/chart"
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Skeleton } from "@/components/ui/skeleton"
import { Input } from "@/components/ui/input"
import { MovieCard } from "@/components/movie-card"
import { RatingHistogram } from "@/components/rating-histogram"
import { EmptyState } from "@/components/empty-state"
import { SwipeTabs } from "@/components/swipe-tabs"
import { VirtualList } from "@/components/virtual-list"
import { useInfiniteDiary } from "@/features/diary"
import { TimeAgo } from "@/components/time-ago"
import { WATCH_MEDIUMS } from "@/lib/watch-mediums"
import { calendarGridRange, isoDay } from "@/lib/date"
import { ReviewDetailSheet } from "@/components/review-detail-sheet"
import { DiaryCalendar } from "@/components/diary-calendar"
import type { DiaryEntryDto } from "@/lib/api/common"
import { AdminReviewMenu } from "@/components/admin-review-menu"
import { tmdbProfileUrl } from "@/lib/api/client"
import { cn } from "@/lib/utils"
import { DiaryFilterBar } from "@/components/diary-filter-bar"
import { DiaryFilterChips } from "@/components/diary-filter-chips"
import {
  periodSearch,
  searchPeriod,
  toFilterParams,
  type DiaryFilterSearch,
} from "@/lib/diary-filter-search"
import type { UserProfileResponse } from "@/features/users"

export function hasDrilldown(f?: DiaryFilterSearch) {
  return !!f && (!!f.genre || !!f.person)
}

type ProfileViewProps = {
  /** The profile diary tab's Diary Filter (from the route's search params). */
  diaryFilter?: DiaryFilterSearch
  onDiaryFilterChange?: (next: DiaryFilterSearch) => void
  /** Overrides where a Profile Stats row leads (e.g. your own Diary page). */
  onOpenStat?: (filter: DiaryFilterSearch) => void
  data: UserProfileResponse
  actions?: React.ReactNode
  headerRight?: React.ReactNode
  userId?: string
  search?: string
  onSearchChange?: (value: string) => void
  isFederated?: boolean
  bio?: string
  handle?: string
  actorUrl?: string
}

export function ProfileView({
  data,
  actions,
  headerRight,
  userId,
  search,
  onSearchChange,
  isFederated,
  bio,
  handle,
  diaryFilter,
  onDiaryFilterChange,
  onOpenStat,
}: ProfileViewProps) {
  const { t } = useTranslation()
  const initial = (data.username || "?")[0]?.toUpperCase() ?? "?"
  const avatar = data.avatar_url

  const [tab, setTab] = useState("recent")
  const filtering = hasDrilldown(diaryFilter) || !!diaryFilter?.from || !!diaryFilter?.to || !!diaryFilter?.medium
  // Opening a stat: let the route decide where the diary lives; by default show
  // this profile's own diary tab.
  const openStat = (filter: DiaryFilterSearch) => {
    if (onOpenStat) return onOpenStat(filter)
    onDiaryFilterChange?.(filter)
    setTab("recent")
  }

  const profileTabs = [
    { value: "recent", label: t("profile.recent") },
    { value: "top_rated", label: t("profile.topRated") },
    { value: "calendar", label: t("profile.calendar", { defaultValue: "Calendar" }) },
    { value: "trends", label: t("profile.trends") },
  ] as const

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-4">
        <Avatar size="lg">
          {avatar && <AvatarImage src={avatar} />}
          <AvatarFallback>{initial}</AvatarFallback>
        </Avatar>
        <div className="min-w-0 flex-1">
          <p className="font-semibold">{data.username}</p>
          {handle && (
            <div className="flex items-center gap-1 text-xs text-muted-foreground">
              <Globe className="size-3" />
              <span>{handle}</span>
            </div>
          )}
          {bio && <p className="mt-1 text-sm text-muted-foreground">{bio}</p>}
        </div>
        {headerRight}
      </div>

      <div className="grid grid-cols-4 gap-2 text-center">
        <StatCell label={t("profile.movies")} value={data.stats.total_movies} />
        <StatCell
          label={t("profile.avg")}
          value={data.stats.avg_rating?.toFixed(1) ?? "-"}
        />
        <Link
          to="/social"
          search={userId ? { user: userId } : {}}
          className="block"
        >
          <StatCell label={t("profile.followingStat")} value={data.following_count} />
        </Link>
        <Link
          to="/social"
          search={userId ? { user: userId } : {}}
          className="block"
        >
          <StatCell label={t("profile.followers")} value={data.followers_count} />
        </Link>
      </div>

      {onSearchChange && (
        <div className="relative">
          <Search className="absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            placeholder={t("profile.searchPlaceholder")}
            value={search ?? ""}
            onChange={(e) => onSearchChange(e.target.value)}
            className="pl-9"
          />
        </div>
      )}

      {actions}

      <SwipeTabs
        tabs={profileTabs}
        value={tab}
        onValueChange={setTab}
        tabsListClassName="w-full"
      >
        {(tab) => (
          <>
            {tab === "recent" && (
              <DiaryTab
                key="date_desc"
                sortBy="date_desc"
                userId={userId}
                authorName={data.display_name ?? data.username}
                isFederated={!!isFederated}
                search={search}
                diaryFilter={filtering ? diaryFilter : undefined}
                onDiaryFilterChange={onDiaryFilterChange}
              />
            )}
            {tab === "top_rated" && (
              <DiaryTab
                key="rating_desc"
                sortBy="rating_desc"
                userId={userId}
                authorName={data.display_name ?? data.username}
                isFederated={!!isFederated}
                search={search}
              />
            )}
            {tab === "calendar" && <CalendarTab userId={userId} />}
            {tab === "trends" && (
              <TrendsView data={data} onOpen={onDiaryFilterChange || onOpenStat ? openStat : undefined} />
            )}
          </>
        )}
      </SwipeTabs>
    </div>
  )
}

function StatCell({ label, value }: { label: string; value: string | number }) {
  return (
    <div className="rounded-xl bg-card py-2">
      <p className="text-sm font-bold">{value}</p>
      <p className="text-[10px] text-muted-foreground">{label}</p>
    </div>
  )
}

type DiaryTabProps = {
  sortBy: string
  userId?: string
  authorName: string
  isFederated: boolean
  search?: string
  diaryFilter?: DiaryFilterSearch
  onDiaryFilterChange?: (next: DiaryFilterSearch) => void
}

function DiaryTab({
  sortBy,
  userId,
  authorName,
  isFederated,
  search,
  diaryFilter,
  onDiaryFilterChange,
}: DiaryTabProps) {
  const { t } = useTranslation()
  const period = diaryFilter ? searchPeriod(diaryFilter, "all_time") : {}
  const { data, isPending, hasNextPage, isFetchingNextPage, fetchNextPage } = useInfiniteDiary({
    sort_by: sortBy,
    user_id: userId,
    ...(diaryFilter ? toFilterParams(diaryFilter, period) : {}),
  })
  const filterControls = diaryFilter && onDiaryFilterChange && (
    <div className="mb-3 space-y-2">
      <DiaryFilterBar
        period={period}
        mediums={diaryFilter.medium ? diaryFilter.medium.split(",") : []}
        onPeriodChange={(next) => onDiaryFilterChange({ ...diaryFilter, ...periodSearch(next) })}
        onMediumsChange={(next) =>
          onDiaryFilterChange({ ...diaryFilter, medium: next.length ? next.join(",") : undefined })
        }
      />
      <DiaryFilterChips
        search={diaryFilter}
        onClearGenre={() => onDiaryFilterChange({ ...diaryFilter, genre: undefined })}
        onClearPerson={() =>
          onDiaryFilterChange({ ...diaryFilter, person: undefined, role: undefined, name: undefined })
        }
      />
    </div>
  )
  const items = data?.pages.flatMap((p) => p.items) ?? []
  const filtered = search
    ? items.filter((e) =>
        e.movie.title.toLowerCase().includes(search.toLowerCase())
      )
    : items
  const loadMore = useCallback(() => fetchNextPage(), [fetchNextPage])
  const [detailEntry, setDetailEntry] = useState<DiaryEntryDto | null>(null)

  if (isPending)
    return (
      <>
        {filterControls}
        <Skeleton className="h-40 w-full rounded-xl" />
      </>
    )
  if (!filtered.length)
    return (
      <>
        {filterControls}
        <EmptyState icon={User} title={t("profile.noEntries")} />
      </>
    )

  return (
    <>
      {filterControls}
      <VirtualList
        items={filtered}
        estimateSize={52}
        hasMore={!!hasNextPage}
        isFetching={isFetchingNextPage}
        onLoadMore={loadMore}
        renderItem={(e) => (
          <div className="flex items-center gap-1">
            <div className="min-w-0 flex-1">
              <MovieCard
                movie={e.movie}
                rating={e.review.rating}
                comment={e.review.comment}
                subtitle={<><TimeAgo date={e.review.watched_at} /></>}
                variant="compact"
                spoilers={e.review.spoilers}
                onShowDetail={e.review.comment ? () => setDetailEntry(e) : undefined}
              />
            </div>
            {userId && (
              <AdminReviewMenu
                reviewId={e.review.id}
                authorId={userId}
                authorName={authorName}
                movieTitle={e.movie.title}
                isFederated={isFederated}
              />
            )}
          </div>
        )}
      />
      {detailEntry && (
        <ReviewDetailSheet
          open={!!detailEntry}
          onOpenChange={(open) => !open && setDetailEntry(null)}
          movie={detailEntry.movie}
          review={detailEntry.review}
        />
      )}
    </>
  )
}

function CalendarTab({ userId }: { userId?: string }) {
  const [month, setMonth] = useState(() => startOfMonth(new Date()))
  // Fetch only the weeks on screen rather than the whole diary.
  const { start, end } = calendarGridRange(month)
  const { data, isPending, hasNextPage, isFetchingNextPage, fetchNextPage } =
    useInfiniteDiary({
      sort_by: "date_desc",
      user_id: userId,
      from: isoDay(start),
      to: isoDay(end),
    })
  const items = data?.pages.flatMap((p) => p.items) ?? []
  const [detailEntry, setDetailEntry] = useState<DiaryEntryDto | null>(null)

  // A busy month can span more than one page; pull the rest in after render.
  useEffect(() => {
    if (hasNextPage && !isFetchingNextPage) fetchNextPage()
  }, [hasNextPage, isFetchingNextPage, fetchNextPage])

  if (isPending) return <Skeleton className="h-80 w-full rounded-xl" />

  return (
    <>
      <DiaryCalendar
        entries={items}
        month={month}
        onMonthChange={setMonth}
        onSelectEntry={setDetailEntry}
      />
      {detailEntry && (
        <ReviewDetailSheet
          open={!!detailEntry}
          onOpenChange={(open) => !open && setDetailEntry(null)}
          movie={detailEntry.movie}
          review={detailEntry.review}
        />
      )}
    </>
  )
}

const trendChartConfig = {
  count: { label: "Movies", color: "var(--primary)" },
} satisfies ChartConfig

/** One clickable Profile Stats row; opens the owner's diary under `filter`. */
function StatRow({
  onOpen,
  avatar,
  label,
  icon,
  count,
}: {
  onOpen?: () => void
  avatar?: { name: string; path?: string | null }
  label: string
  icon?: React.ReactNode
  count: number
}) {
  const { t } = useTranslation()
  const content = (
    <>
      {avatar && (
        <Avatar size="sm">
          {avatar.path && <AvatarImage src={tmdbProfileUrl(avatar.path)} />}
          <AvatarFallback>{avatar.name[0]}</AvatarFallback>
        </Avatar>
      )}
      <span className="flex flex-1 items-center gap-2 truncate text-left text-sm">
        {icon}
        {label}
      </span>
      <span className="text-xs text-muted-foreground">{t("common.films", { count })}</span>
      {onOpen && <ChevronRight className="size-4 text-muted-foreground" />}
    </>
  )
  const className = cn(
    "-mx-2 flex w-[calc(100%+1rem)] items-center gap-3 rounded-lg px-2",
    avatar ? "py-1.5" : "py-1",
  )
  if (!onOpen) return <div className={className}>{content}</div>
  return (
    <button
      type="button"
      onClick={onOpen}
      className={cn(className, "transition-colors hover:bg-white/5 focus-visible:bg-white/10 focus-visible:outline-none")}
    >
      {content}
    </button>
  )
}

function TrendsView({
  data,
  onOpen,
}: {
  onOpen?: (filter: DiaryFilterSearch) => void
  data: {
    trends?: {
      top_directors: { tmdb_person_id: number; director: string; profile_path?: string | null; count: number }[]
      top_actors?: { tmdb_person_id: number; name: string; profile_path?: string; movie_count: number; score: number }[]
      monthly_ratings: {
        month_label: string
        avg_rating: number
        count: number
      }[]
      top_genres: { genre: string; count: number }[]
      rating_distribution: number[]
      watch_medium_distribution: { medium: string; count: number }[]
    }
  }
}) {
  const { t } = useTranslation()
  const open = (filter: DiaryFilterSearch) => (onOpen ? () => onOpen(filter) : undefined)

  if (!data.trends) return <EmptyState icon={User} title={t("profile.noTrends")} />

  return (
    <div className="space-y-3">
      {data.trends.top_directors.some((d) => d.count >= 2) && (
        <Card size="sm">
          <CardHeader>
            <CardTitle className="text-sm">{t("profile.topDirectors")}</CardTitle>
          </CardHeader>
          <CardContent>
            {data.trends.top_directors.map((d) => (
              <StatRow
                key={d.tmdb_person_id}
                avatar={{ name: d.director, path: d.profile_path }}
                label={d.director}
                count={d.count}
                onOpen={open({ person: String(d.tmdb_person_id), role: "director", name: d.director, all: true })}
              />
            ))}
          </CardContent>
        </Card>
      )}

      {data.trends.top_actors && data.trends.top_actors.length > 0 && (
        <Card size="sm">
          <CardHeader>
            <CardTitle className="text-sm">{t("profile.topActors")}</CardTitle>
          </CardHeader>
          <CardContent>
            {data.trends.top_actors.map((a) => (
              <StatRow
                key={a.tmdb_person_id}
                avatar={{ name: a.name, path: a.profile_path }}
                label={a.name}
                count={a.movie_count}
                onOpen={open({ person: String(a.tmdb_person_id), role: "cast", name: a.name, all: true })}
              />
            ))}
          </CardContent>
        </Card>
      )}

      {data.trends.top_genres.length > 0 && (
        <Card size="sm">
          <CardHeader>
            <CardTitle className="text-sm">{t("profile.topGenres", { defaultValue: "Top Genres" })}</CardTitle>
          </CardHeader>
          <CardContent>
            {data.trends.top_genres.map((g) => (
              <StatRow key={g.genre} label={g.genre} count={g.count} onOpen={open({ genre: g.genre, all: true })} />
            ))}
          </CardContent>
        </Card>
      )}

      {data.trends.rating_distribution.length > 0 && (
        <Card size="sm">
          <CardHeader>
            <CardTitle className="text-sm">{t("profile.ratingDistribution", { defaultValue: "Rating Distribution" })}</CardTitle>
          </CardHeader>
          <CardContent>
            <RatingHistogram histogram={data.trends.rating_distribution} />
          </CardContent>
        </Card>
      )}

      {data.trends.watch_medium_distribution.length > 0 && (
        <Card size="sm">
          <CardHeader>
            <CardTitle className="text-sm">{t("profile.howYouWatch", { defaultValue: "How You Watch" })}</CardTitle>
          </CardHeader>
          <CardContent>
            {data.trends.watch_medium_distribution.map((wm) => {
              const def = WATCH_MEDIUMS.find((d) => d.value === wm.medium)
              const Icon = def?.icon
              return (
                <StatRow
                  key={wm.medium}
                  icon={Icon && <Icon className="size-4 text-muted-foreground" />}
                  label={def ? t(def.labelKey) : wm.medium}
                  count={wm.count}
                  onOpen={open({ medium: wm.medium, all: true })}
                />
              )
            })}
          </CardContent>
        </Card>
      )}

      {data.trends.monthly_ratings.length > 0 && (
        <Card size="sm">
          <CardHeader>
            <CardTitle className="text-sm">{t("profile.monthlyActivity")}</CardTitle>
          </CardHeader>
          <CardContent>
            <ChartContainer config={trendChartConfig} className="aspect-[2/1] w-full">
              <BarChart data={data.trends.monthly_ratings} margin={{ top: 8, right: 0, bottom: 0, left: -20 }}>
                <XAxis dataKey="month_label" tickFormatter={(v: string) => v.slice(0, 3)} tick={{ fontSize: 10, fill: "rgba(255,255,255,0.85)" }} tickLine={false} axisLine={false} />
                <YAxis allowDecimals={false} tick={{ fontSize: 10, fill: "rgba(255,255,255,0.85)" }} tickLine={false} axisLine={false} width={30} />
                <ChartTooltip content={<ChartTooltipContent />} />
                <Bar dataKey="count" fill="var(--color-count)" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ChartContainer>
          </CardContent>
        </Card>
      )}
    </div>
  )
}

export function ProfileSkeleton() {
  return (
    <div className="space-y-4 p-4">
      <div className="flex items-center justify-between">
        <Skeleton className="h-6 w-20" />
        <Skeleton className="size-5 rounded" />
      </div>
      <div className="flex items-center gap-4">
        <Skeleton className="size-14 rounded-full" />
        <Skeleton className="h-5 w-28" />
      </div>
      <div className="grid grid-cols-4 gap-2">
        {[1, 2, 3, 4].map((i) => (
          <Skeleton key={i} className="h-12 rounded-xl" />
        ))}
      </div>
      <Skeleton className="h-9 rounded-xl" />
      <div className="space-y-2">
        {[1, 2, 3].map((i) => (
          <Skeleton key={i} className="h-10 rounded-lg" />
        ))}
      </div>
    </div>
  )
}
