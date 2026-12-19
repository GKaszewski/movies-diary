import { useState } from "react"
import { useTranslation } from "react-i18next"
import { format, isSameMonth, parseISO } from "date-fns"
import type { DateRange } from "react-day-picker"
import { CalendarRange, ChevronLeft, ChevronRight, CircleHelp } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Calendar } from "@/components/ui/calendar"
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import {
  PERIOD_PRESETS,
  type PeriodBounds,
  type PeriodPreset,
  exactMonth,
  matchPreset,
  presetBounds,
  stepMonth,
} from "@/lib/periods"
import { WATCH_MEDIUMS } from "@/lib/watch-mediums"

export const UNSPECIFIED = "unspecified"

type DiaryFilterBarProps = {
  period: PeriodBounds
  mediums: string[]
  onPeriodChange: (period: PeriodBounds) => void
  onMediumsChange: (mediums: string[]) => void
}

export function DiaryFilterBar({ period, mediums, onPeriodChange, onMediumsChange }: DiaryFilterBarProps) {
  const { t } = useTranslation()
  const preset = matchPreset(period)
  const month = exactMonth(period)
  const periodLabel = month
    ? format(month, "MMMM yyyy")
    : preset
      ? t(`diaryFilter.preset.${preset}`)
      : rangeLabel(period, t("diaryFilter.open"))

  return (
    <div className="space-y-2 rounded-xl bg-card p-3">
      <div className="flex flex-wrap items-center gap-2">
        <Select
          value={preset ?? "custom"}
          onValueChange={(v) => v !== "custom" && onPeriodChange(presetBounds(v as PeriodPreset))}
        >
          <SelectTrigger className="w-40" aria-label={t("diaryFilter.period")}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {PERIOD_PRESETS.map((p) => (
              <SelectItem key={p} value={p}>
                {t(`diaryFilter.preset.${p}`)}
              </SelectItem>
            ))}
            {!preset && <SelectItem value="custom">{t("diaryFilter.custom")}</SelectItem>}
          </SelectContent>
        </Select>

        <CustomRangePicker period={period} onChange={onPeriodChange} />

        {month && (
          <div className="ml-auto flex items-center gap-1">
            <Button
              variant="ghost"
              size="icon"
              aria-label={t("diaryFilter.previousMonth")}
              onClick={() => onPeriodChange(stepMonth(month, -1))}
            >
              <ChevronLeft className="size-5" />
            </Button>
            <Button
              variant="ghost"
              size="icon"
              aria-label={t("diaryFilter.nextMonth")}
              disabled={isSameMonth(month, new Date())}
              onClick={() => onPeriodChange(stepMonth(month, 1))}
            >
              <ChevronRight className="size-5" />
            </Button>
          </div>
        )}
      </div>

      <p className="text-sm font-medium" aria-live="polite">
        {periodLabel}
      </p>

      <ToggleGroup
        type="multiple"
        variant="outline"
        size="sm"
        spacing={1}
        value={mediums}
        onValueChange={onMediumsChange}
        className="flex-wrap"
        aria-label={t("watchMedium.label")}
      >
        {WATCH_MEDIUMS.map(({ value, icon: Icon, labelKey }) => (
          <Tooltip key={value}>
            <TooltipTrigger asChild>
              <ToggleGroupItem value={value} aria-label={t(labelKey)}>
                <Icon />
              </ToggleGroupItem>
            </TooltipTrigger>
            <TooltipContent sideOffset={4}>{t(labelKey)}</TooltipContent>
          </Tooltip>
        ))}
        <Tooltip>
          <TooltipTrigger asChild>
            <ToggleGroupItem value={UNSPECIFIED} aria-label={t("watchMedium.unspecified")}>
              <CircleHelp />
            </ToggleGroupItem>
          </TooltipTrigger>
          <TooltipContent sideOffset={4}>{t("watchMedium.unspecified")}</TooltipContent>
        </Tooltip>
      </ToggleGroup>
    </div>
  )
}

function rangeLabel({ from, to }: PeriodBounds, open: string) {
  const fmt = (s?: string) => (s ? format(parseISO(s), "d MMM yyyy") : open)
  return `${fmt(from)} – ${fmt(to)}`
}

function CustomRangePicker({
  period,
  onChange,
}: {
  period: PeriodBounds
  onChange: (period: PeriodBounds) => void
}) {
  const { t } = useTranslation()
  const [open, setOpen] = useState(false)
  const [range, setRange] = useState<DateRange | undefined>()

  function handleOpenChange(next: boolean) {
    if (next) {
      setRange({
        from: period.from ? parseISO(period.from) : undefined,
        to: period.to ? parseISO(period.to) : undefined,
      })
    }
    setOpen(next)
  }

  function apply() {
    if (!range?.from) return
    onChange({
      from: format(range.from, "yyyy-MM-dd"),
      to: format(range.to ?? range.from, "yyyy-MM-dd"),
    })
    setOpen(false)
  }

  return (
    <Popover open={open} onOpenChange={handleOpenChange}>
      <PopoverTrigger asChild>
        <Button variant="outline" size="sm">
          <CalendarRange />
          {t("diaryFilter.custom")}
        </Button>
      </PopoverTrigger>
      <PopoverContent className="w-auto p-0" align="start">
        <Calendar
          mode="range"
          selected={range}
          onSelect={setRange}
          defaultMonth={range?.from}
          captionLayout="dropdown"
          weekStartsOn={1}
        />
        <div className="flex justify-end gap-2 border-t p-2">
          <Button variant="ghost" size="sm" onClick={() => setOpen(false)}>
            {t("common.cancel")}
          </Button>
          <Button size="sm" onClick={apply} disabled={!range?.from}>
            {t("diaryFilter.apply")}
          </Button>
        </div>
      </PopoverContent>
    </Popover>
  )
}
