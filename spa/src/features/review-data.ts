import type { QueryClient } from "@tanstack/react-query"
import { diaryKeys } from "@/features/diary"
import { goalKeys } from "@/features/goals"
import { insightsKeys } from "@/features/insights"
import { movieKeys } from "@/features/movies"
import { userKeys } from "@/features/users"

/**
 * Everything the server derives from reviews: the diary and feed, a movie's
 * stats/history/community reviews, profile stats, goal progress and insights.
 * Every mutation that creates, edits or removes a review calls this, so the
 * list can't drift between them.
 */
export function invalidateReviewData(qc: QueryClient) {
  for (const queryKey of [
    diaryKeys.all,
    diaryKeys.feedAll,
    movieKeys.all,
    userKeys.all,
    goalKeys.all,
    insightsKeys.all,
  ]) {
    qc.invalidateQueries({ queryKey })
  }
}
