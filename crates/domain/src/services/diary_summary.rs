//! Pure Diary Summary analyzer (ADR-0018): rows in, summary out.

use std::collections::HashSet;

use chrono::{Datelike, Duration, NaiveDate};

use crate::models::{
    DiaryFilter, DiarySummary, Granularity, MediumCount, MediumTally, Period, SummaryBucket,
    SummaryComparison, SummaryRow, Tally,
};
use crate::value_objects::WatchMedium;

/// `rows` are the watchings matching `filter`; `comparison`, when present, is
/// the comparison Period and its watchings under the same mediums.
pub fn summarize(
    filter: &DiaryFilter,
    rows: &[SummaryRow],
    comparison: Option<(Period, &[SummaryRow])>,
) -> DiarySummary {
    let mediums = filter.breakdown_mediums();
    let (granularity, series) = match span(&filter.period, rows) {
        Some((from, to)) => {
            let g = granularity_for(from, to);
            (Some(g), build_series(from, to, g, &mediums, rows))
        }
        None => (None, Vec::new()),
    };
    DiarySummary {
        filter: filter.clone(),
        totals: tally(rows),
        by_medium: breakdown(&mediums, rows),
        granularity,
        series,
        comparison: comparison.map(|(period, prev)| SummaryComparison {
            period,
            totals: tally(prev),
            by_medium: breakdown(&mediums, prev),
        }),
    }
}

fn tally<'a>(rows: impl IntoIterator<Item = &'a SummaryRow>) -> Tally {
    let mut movies = HashSet::new();
    let mut watchings = 0;
    for r in rows {
        watchings += 1;
        movies.insert(r.movie_id);
    }
    Tally {
        watchings,
        distinct_movies: movies.len() as u32,
    }
}

fn breakdown(mediums: &[Option<WatchMedium>], rows: &[SummaryRow]) -> Vec<MediumTally> {
    let total = rows.len();
    mediums
        .iter()
        .map(|&medium| {
            let t = tally(rows.iter().filter(|r| r.medium == medium));
            MediumTally {
                medium,
                watchings: t.watchings,
                distinct_movies: t.distinct_movies,
                share: if total == 0 {
                    0.0
                } else {
                    t.watchings as f64 / total as f64
                },
            }
        })
        .collect()
}

/// The days the chart covers: the Period, with open ends closed by the
/// earliest/latest watching. `None` when an open end has no rows to close it.
fn span(period: &Period, rows: &[SummaryRow]) -> Option<(NaiveDate, NaiveDate)> {
    let from = period
        .from()
        .or_else(|| rows.iter().map(|r| r.watched_on).min())?;
    let to = period
        .to()
        .or_else(|| rows.iter().map(|r| r.watched_on).max())?;
    (from <= to).then_some((from, to))
}

fn granularity_for(from: NaiveDate, to: NaiveDate) -> Granularity {
    match (to - from).num_days() + 1 {
        ..=31 => Granularity::Day,
        32..=183 => Granularity::Week,
        184..=1096 => Granularity::Month,
        _ => Granularity::Year,
    }
}

fn natural_start(day: NaiveDate, g: Granularity) -> NaiveDate {
    match g {
        Granularity::Day => day,
        Granularity::Week => day - Duration::days(day.weekday().num_days_from_monday() as i64),
        Granularity::Month => day.with_day(1).expect("day 1 exists"),
        Granularity::Year => NaiveDate::from_ymd_opt(day.year(), 1, 1).expect("Jan 1 exists"),
    }
}

fn next_start(start: NaiveDate, g: Granularity) -> NaiveDate {
    match g {
        Granularity::Day => start + Duration::days(1),
        Granularity::Week => start + Duration::days(7),
        Granularity::Month => start
            .checked_add_months(chrono::Months::new(1))
            .expect("in range"),
        Granularity::Year => NaiveDate::from_ymd_opt(start.year() + 1, 1, 1).expect("in range"),
    }
}

fn build_series(
    from: NaiveDate,
    to: NaiveDate,
    g: Granularity,
    mediums: &[Option<WatchMedium>],
    rows: &[SummaryRow],
) -> Vec<SummaryBucket> {
    let mut buckets = Vec::new();
    let mut natural = natural_start(from, g);
    while natural <= to {
        let next = next_start(natural, g);
        let start = natural.max(from);
        let end = (next - Duration::days(1)).min(to);
        let inside: Vec<&SummaryRow> = rows
            .iter()
            .filter(|r| r.watched_on >= start && r.watched_on <= end)
            .collect();
        buckets.push(SummaryBucket {
            start,
            end,
            watchings: inside.len() as u32,
            by_medium: mediums
                .iter()
                .map(|&medium| MediumCount {
                    medium,
                    watchings: inside.iter().filter(|r| r.medium == medium).count() as u32,
                })
                .collect(),
        });
        natural = next;
    }
    buckets
}
