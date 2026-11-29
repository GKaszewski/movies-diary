import { useCallback } from "react"
import { useTranslation } from "react-i18next"
import { toast } from "sonner"
import { burstConfetti } from "./confetti"
import { playChime } from "./chime"
import { isCelebrationSoundOn } from "./sound-preference"

export { useCelebrationSound } from "./sound-preference"

const CELEBRATION_VIBRATION_MS = [20, 60, 30]

/**
 * Celebrates a Watchlist Fulfilment: confetti, a chime (if this device allows sound),
 * a buzz on phones and a toast. One call per user action, however many movies it covered.
 */
export function useCelebration() {
  const { t } = useTranslation()
  return useCallback(
    (fulfilledTitles: string[]) => {
      if (!fulfilledTitles.length) return
      burstConfetti()
      if (isCelebrationSoundOn()) playChime()
      navigator?.vibrate?.(CELEBRATION_VIBRATION_MS)
      toast.success(
        fulfilledTitles.length === 1
          ? t("celebration.crossedOffOne", { title: fulfilledTitles[0] })
          : t("celebration.crossedOffMany", { count: fulfilledTitles.length }),
      )
    },
    [t],
  )
}
