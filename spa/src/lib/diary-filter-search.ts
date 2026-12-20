import { monthBounds, type PeriodBounds } from "@/lib/periods"
import type { DiaryFilterParams } from "@/features/diary"

/** A Diary Filter as URL search params (see CONTEXT.md). */
export type DiaryFilterSearch = {
  from?: string
  to?: string
  /** Comma-separated Watch Mediums, `unspecified` included. */
  medium?: string
  /** Explicit all-time Period. */
  all?: true
  genre?: string
  /** TMDB person id, with `role`. */
  person?: string
  role?: "director" | "cast"
  /** Display name for the person chip; never sent to the API. */
  name?: string
}

const isDay = (v: unknown): v is string => typeof v === "string" && /^\d{4}-\d{2}-\d{2}$/.test(v)
const text = (v: unknown) => (typeof v === "string" && v.trim() ? v : undefined)

export function parseDiaryFilterSearch(search: Record<string, unknown>): DiaryFilterSearch {
  const person = search.person == null ? undefined : String(search.person)
  const role = search.role === "director" || search.role === "cast" ? search.role : undefined
  const hasPerson = !!person && /^\d+$/.test(person) && !!role
  return {
    from: isDay(search.from) ? search.from : undefined,
    to: isDay(search.to) ? search.to : undefined,
    medium: text(search.medium),
    all: search.all === true || search.all === "true" ? true : undefined,
    genre: text(search.genre),
    person: hasPerson ? person : undefined,
    role: hasPerson ? role : undefined,
    name: hasPerson ? text(search.name) : undefined,
  }
}

/**
 * The Period a search selects. Without bounds, `defaultPeriod` applies: the
 * Diary page opens on this month, a profile's diary on all time.
 */
export function searchPeriod(
  search: DiaryFilterSearch,
  defaultPeriod: "this_month" | "all_time",
): PeriodBounds {
  if (search.all) return {}
  if (search.from || search.to) return { from: search.from, to: search.to }
  return defaultPeriod === "this_month" ? monthBounds(new Date()) : {}
}

export function toFilterParams(search: DiaryFilterSearch, period: PeriodBounds): DiaryFilterParams {
  return {
    ...period,
    medium: search.medium,
    genre: search.genre,
    person: search.person,
    role: search.role,
  }
}

export function periodSearch(next: PeriodBounds): Pick<DiaryFilterSearch, "from" | "to" | "all"> {
  return { from: next.from, to: next.to, all: !next.from && !next.to ? true : undefined }
}
