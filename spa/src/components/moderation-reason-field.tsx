import { useTranslation } from "react-i18next"
import { Textarea } from "@/components/ui/textarea"

/** Mirrors the server's ModerationReason limit. */
export const MODERATION_REASON_MAX_LENGTH = 500

type Props = {
  id: string
  value: string
  onChange: (value: string) => void
  disabled?: boolean
}

/** The optional reason an Admin records in the Moderation Log. */
export function ModerationReasonField({ id, value, onChange, disabled }: Props) {
  const { t } = useTranslation()
  return (
    <div className="space-y-1.5">
      <label className="text-xs font-medium text-muted-foreground" htmlFor={id}>
        {t("moderation.reasonLabel")}
      </label>
      <Textarea
        id={id}
        value={value}
        maxLength={MODERATION_REASON_MAX_LENGTH}
        placeholder={t("moderation.reasonPlaceholder")}
        onChange={(e) => onChange(e.target.value)}
        disabled={disabled}
      />
      <p className="text-right text-[10px] text-muted-foreground">
        {value.length}/{MODERATION_REASON_MAX_LENGTH}
      </p>
    </div>
  )
}
