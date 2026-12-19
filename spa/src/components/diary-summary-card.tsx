import { useTranslation } from "react-i18next"
import { format, parseISO } from "date-fns"
import { Bar, BarChart, XAxis } from "recharts"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import {
  ChartContainer,
  ChartLegend,
  ChartLegendContent,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig,
} from "@/components/ui/chart"
import { Skeleton } from "@/components/ui/skeleton"
import { UNSPECIFIED } from "@/components/diary-filter-bar"
import type { DiarySummary } from "@/features/diary"
import { WATCH_MEDIUMS } from "@/lib/watch-mediums"

/** One fixed hue per Watch Medium so a medium keeps its colour across charts. */
const MEDIUM_COLORS: Record<string, string> = {
  cinema: "var(--chart-1)",
  streaming: "oklch(0.70 0.16 25)",
  tv: "oklch(0.72 0.13 250)",
  physical_media: "oklch(0.72 0.15 320)",
  download: "oklch(0.75 0.14 160)",
  media_server: "oklch(0.70 0.14 200)",
  other: "oklch(0.70 0.10 60)",
  [UNSPECIFIED]: "var(--chart-3)",
}

const BUCKET_LABEL: Record<NonNullable<DiarySummary["granularity"]>, string> = {
  day: "d MMM",
  week: "d MMM",
  month: "MMM yy",
  year: "yyyy",
}

export function DiarySummaryCard({ summary, isPending }: { summary?: DiarySummary; isPending: boolean }) {
  const { t } = useTranslation()

  if (isPending || !summary) return <Skeleton className="h-64 w-full rounded-xl" />

  const labelFor = (medium: string) =>
    medium === UNSPECIFIED
      ? t("watchMedium.unspecified")
      : t(WATCH_MEDIUMS.find((m) => m.value === medium)?.labelKey ?? medium)

  const present = summary.by_medium.filter((m) => m.watchings > 0)
  const config: ChartConfig = Object.fromEntries(
    present.map((m) => [m.medium, { label: labelFor(m.medium), color: MEDIUM_COLORS[m.medium] }]),
  )
  const fmt = summary.granularity ? BUCKET_LABEL[summary.granularity] : "d MMM"
  const data = summary.series.map((b) => ({
    label: format(parseISO(b.start), fmt),
    ...Object.fromEntries(b.by_medium.map((c) => [c.medium, c.watchings])),
  }))
  const { totals, comparison } = summary

  return (
    <Card>
      <CardHeader>
        <CardDescription>{t("diarySummary.title")}</CardDescription>
        <CardTitle className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
          <span className="text-3xl tabular-nums">{totals.watchings}</span>
          <span className="text-sm font-normal text-muted-foreground">
            {t("diarySummary.watchings", { count: totals.watchings })} ·{" "}
            {t("diarySummary.distinctMovies", { count: totals.distinct_movies })}
          </span>
        </CardTitle>
        {comparison && (
          <CardDescription>
            <Delta now={totals.watchings} before={comparison.totals.watchings} />{" "}
            {t("diarySummary.versus", {
              count: comparison.totals.watchings,
              range: `${format(parseISO(comparison.from), "d MMM yyyy")} – ${format(parseISO(comparison.to), "d MMM yyyy")}`,
            })}
          </CardDescription>
        )}
      </CardHeader>

      <CardContent className="space-y-4">
        {data.length > 1 && present.length > 0 && (
          <ChartContainer config={config} className="aspect-[2/1] w-full">
            <BarChart data={data} margin={{ top: 4, right: 0, bottom: 0, left: 0 }}>
              <XAxis dataKey="label" tickLine={false} axisLine={false} tick={{ fontSize: 11, fill: "var(--foreground)", fillOpacity: 0.85 }} minTickGap={16} />
              <ChartTooltip content={<ChartTooltipContent />} />
              <ChartLegend content={<ChartLegendContent />} />
              {present.map((m, i) => (
                <Bar
                  key={m.medium}
                  dataKey={m.medium}
                  stackId="watchings"
                  fill={`var(--color-${m.medium})`}
                  radius={i === present.length - 1 ? [4, 4, 0, 0] : 0}
                />
              ))}
            </BarChart>
          </ChartContainer>
        )}

        {present.length > 0 ? (
          <ul className="space-y-1.5 text-sm">
            {present.map((m) => {
              const before = comparison?.by_medium.find((c) => c.medium === m.medium)?.watchings
              return (
                <li key={m.medium} className="flex items-center gap-2">
                  <span className="size-2.5 shrink-0 rounded-sm" style={{ background: MEDIUM_COLORS[m.medium] }} />
                  <span className="flex-1">{labelFor(m.medium)}</span>
                  <span className="tabular-nums text-muted-foreground">{Math.round(m.share * 100)}%</span>
                  <span className="w-16 text-right tabular-nums">
                    {m.watchings}
                    <span className="text-muted-foreground"> / {m.distinct_movies}</span>
                  </span>
                  {before !== undefined && (
                    <span className="w-12 text-right text-xs">
                      <Delta now={m.watchings} before={before} />
                    </span>
                  )}
                </li>
              )
            })}
          </ul>
        ) : (
          <p className="text-sm text-muted-foreground">{t("diarySummary.empty")}</p>
        )}
      </CardContent>
    </Card>
  )
}

function Delta({ now, before }: { now: number; before: number }) {
  const diff = now - before
  const tone = diff > 0 ? "text-emerald-400" : diff < 0 ? "text-rose-400" : "text-muted-foreground"
  return (
    <span className={`tabular-nums ${tone}`}>
      {diff > 0 ? "+" : diff < 0 ? "−" : "±"}
      {Math.abs(diff)}
    </span>
  )
}
