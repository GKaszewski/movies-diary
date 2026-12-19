import {
  addMonths,
  endOfMonth,
  endOfYear,
  format,
  isSameDay,
  min,
  parseISO,
  startOfMonth,
  startOfYear,
  subDays,
  subMonths,
  subYears,
} from "date-fns"

/** A Period as the API takes it: inclusive `YYYY-MM-DD` bounds, either open. */
export type PeriodBounds = { from?: string; to?: string }

export type PeriodPreset =
  | "this_month"
  | "last_month"
  | "last_30_days"
  | "this_year"
  | "last_year"
  | "last_12_months"
  | "all_time"

export const PERIOD_PRESETS: PeriodPreset[] = [
  "this_month",
  "last_month",
  "last_30_days",
  "this_year",
  "last_year",
  "last_12_months",
  "all_time",
]

const day = (d: Date) => format(d, "yyyy-MM-dd")

/** Client-side convenience: turns a preset label into Period bounds for today. */
export function presetBounds(preset: PeriodPreset, today = new Date()): PeriodBounds {
  switch (preset) {
    case "this_month":
      return monthBounds(today, today)
    case "last_month":
      return monthBounds(subMonths(today, 1), today)
    case "last_30_days":
      return { from: day(subDays(today, 29)), to: day(today) }
    case "this_year":
      // "So far": ends today, so the comparison is last year's same dates (ADR-0018).
      return { from: day(startOfYear(today)), to: day(today) }
    case "last_year": {
      const y = subYears(today, 1)
      return { from: day(startOfYear(y)), to: day(endOfYear(y)) }
    }
    case "last_12_months":
      return { from: day(startOfMonth(subMonths(today, 11))), to: day(today) }
    case "all_time":
      return {}
  }
}

/** A calendar month, ending today when it is the current month. */
export function monthBounds(month: Date, today = new Date()): PeriodBounds {
  return { from: day(startOfMonth(month)), to: day(min([endOfMonth(month), today])) }
}

/** The preset these bounds correspond to today, if any. */
export function matchPreset(bounds: PeriodBounds, today = new Date()): PeriodPreset | undefined {
  return PERIOD_PRESETS.find((p) => {
    const b = presetBounds(p, today)
    return b.from === bounds.from && b.to === bounds.to
  })
}

/** The month these bounds span exactly, for the ◀ ▶ stepper. */
export function exactMonth(bounds: PeriodBounds, today = new Date()): Date | undefined {
  if (!bounds.from || !bounds.to) return undefined
  const from = parseISO(bounds.from)
  const expected = monthBounds(from, today)
  return isSameDay(from, startOfMonth(from)) && expected.to === bounds.to ? from : undefined
}

export function stepMonth(month: Date, by: number, today = new Date()): PeriodBounds {
  return monthBounds(addMonths(month, by), today)
}
