# Diary Summary compares against the same dates a year earlier, and the API takes only dates

A Diary Summary answers questions like "how many films did I see in cinemas this year?", and also
shows how that compares with before. That means choosing an earlier comparison Period for any
`from`/`to` the client sends. The obvious rule is "the window of the same length just before",
but it gives strange windows for the most common question. "This year so far" (2026-01-01 →
2026-12-19, 353 days) would be compared with 2025-01-11 → 2025-12-31.

## Decision

**Comparison Period.** If the Period is a year or shorter, compare it with the same calendar dates
one year earlier (29 February becomes 28 February). Year-to-date, month-to-date and "last 30
days" then line up with the same season the year before. If the Period is longer than a year,
same-dates-a-year-earlier would overlap the Period itself, so compare with the window of the same
length immediately before it instead. A Period that is open at either end has no comparison. The
response always gives the comparison Period's `from`/`to`, so clients can label it without
repeating this rule.

**The API takes only `from`/`to` calendar dates. Presets belong to clients.** "This year", "Last
30 days" and so on are labels a client turns into dates. The server has no preset vocabulary. A
watched date has no timezone, so plain dates compare directly and the server needs no timezone
either.

**Never suppressed.** Unlike Insights (ADR-0010), a Diary Summary is plain counts of the owner's
own Reviews, not an inferred pattern. It is shown however small the numbers are. Zero is a real
answer.

## Considered Options

- **The window of the same length just before, always.** Rejected: it gives meaningless windows
  for year-to-date and month-to-date.
- **Same dates a year earlier, always.** Rejected: for Periods longer than a year the comparison
  overlaps the Period itself.
- **Presets resolved on the server (`?period=this_year`).** Rejected: it adds API vocabulary that
  every client has to learn anyway. Dates are enough.
