use chrono::NaiveDate;
use uuid::Uuid;

use domain::models::{DiaryFilter, Granularity, Period, SummaryRow};
use domain::services::diary_summary::summarize;
use domain::value_objects::WatchMedium::{self, *};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn row(movie: Uuid, on: NaiveDate, medium: Option<WatchMedium>) -> SummaryRow {
    SummaryRow {
        movie_id: movie,
        watched_on: on,
        medium,
    }
}

fn filter(from: NaiveDate, to: NaiveDate, mediums: Vec<Option<WatchMedium>>) -> DiaryFilter {
    DiaryFilter::new(Period::new(Some(from), Some(to)).unwrap(), mediums)
}

#[test]
fn counts_watchings_and_distinct_movies() {
    let dune = Uuid::new_v4();
    let memento = Uuid::new_v4();
    let rows = vec![
        row(dune, d(2026, 3, 1), Some(Cinema)),
        row(dune, d(2026, 4, 1), Some(Cinema)),
        row(memento, d(2026, 5, 1), Some(MediaServer)),
    ];
    let s = summarize(&filter(d(2026, 1, 1), d(2026, 12, 31), vec![]), &rows, None);
    assert_eq!(s.totals.watchings, 3);
    assert_eq!(s.totals.distinct_movies, 2);
}

#[test]
fn breakdown_lists_every_medium_plus_unspecified_when_none_chosen() {
    let s = summarize(&filter(d(2026, 1, 1), d(2026, 1, 31), vec![]), &[], None);
    let mediums: Vec<_> = s.by_medium.iter().map(|m| m.medium).collect();
    let mut expected: Vec<_> = WatchMedium::ALL.iter().copied().map(Some).collect();
    expected.push(None);
    assert_eq!(mediums, expected);
}

#[test]
fn breakdown_lists_only_chosen_mediums() {
    let s = summarize(
        &filter(d(2026, 1, 1), d(2026, 1, 31), vec![Some(Cinema), None]),
        &[],
        None,
    );
    let mediums: Vec<_> = s.by_medium.iter().map(|m| m.medium).collect();
    assert_eq!(mediums, vec![Some(Cinema), None]);
}

#[test]
fn same_movie_counts_once_per_medium_but_once_overall() {
    let dune = Uuid::new_v4();
    let rows = vec![
        row(dune, d(2026, 3, 1), Some(Cinema)),
        row(dune, d(2026, 4, 1), Some(MediaServer)),
        row(Uuid::new_v4(), d(2026, 4, 2), None),
    ];
    let s = summarize(&filter(d(2026, 1, 1), d(2026, 12, 31), vec![]), &rows, None);
    let get = |m| s.by_medium.iter().find(|t| t.medium == m).unwrap();
    assert_eq!(get(Some(Cinema)).distinct_movies, 1);
    assert_eq!(get(Some(MediaServer)).distinct_movies, 1);
    assert_eq!(get(None).watchings, 1);
    assert_eq!(s.totals.distinct_movies, 2);
    assert!((get(Some(Cinema)).share - 1.0 / 3.0).abs() < 1e-9);
}

#[test]
fn shares_are_zero_when_nothing_watched() {
    let s = summarize(&filter(d(2026, 1, 1), d(2026, 1, 31), vec![]), &[], None);
    assert!(s.by_medium.iter().all(|m| m.share == 0.0));
    assert_eq!(s.totals.watchings, 0);
}

#[test]
fn granularity_follows_period_length() {
    let g = |from, to| {
        summarize(&filter(from, to, vec![]), &[], None)
            .granularity
            .unwrap()
    };
    assert_eq!(g(d(2026, 1, 1), d(2026, 1, 31)), Granularity::Day);
    assert_eq!(g(d(2026, 1, 1), d(2026, 2, 1)), Granularity::Week);
    assert_eq!(g(d(2026, 1, 1), d(2026, 7, 2)), Granularity::Week); // 183 days
    assert_eq!(g(d(2026, 1, 1), d(2026, 7, 3)), Granularity::Month);
    assert_eq!(g(d(2024, 1, 1), d(2026, 12, 31)), Granularity::Month); // 1096 days
    assert_eq!(g(d(2024, 1, 1), d(2027, 1, 1)), Granularity::Year);
}

#[test]
fn daily_series_is_zero_filled() {
    let rows = vec![row(Uuid::new_v4(), d(2026, 12, 3), Some(Cinema))];
    let s = summarize(&filter(d(2026, 12, 1), d(2026, 12, 5), vec![]), &rows, None);
    assert_eq!(s.series.len(), 5);
    let totals: Vec<u32> = s.series.iter().map(|b| b.watchings).collect();
    assert_eq!(totals, vec![0, 0, 1, 0, 0]);
    let cinema = s.series[2]
        .by_medium
        .iter()
        .find(|c| c.medium == Some(Cinema))
        .unwrap();
    assert_eq!(cinema.watchings, 1);
}

#[test]
fn weekly_buckets_are_iso_weeks_trimmed_to_the_period() {
    // 2026-01-01 is a Thursday; 2026-02-15 a Sunday.
    let s = summarize(&filter(d(2026, 1, 1), d(2026, 2, 15), vec![]), &[], None);
    assert_eq!(s.granularity, Some(Granularity::Week));
    assert_eq!(s.series.first().unwrap().start, d(2026, 1, 1));
    assert_eq!(s.series.first().unwrap().end, d(2026, 1, 4));
    assert_eq!(s.series[1].start, d(2026, 1, 5));
    assert_eq!(s.series[1].end, d(2026, 1, 11));
    assert_eq!(s.series.last().unwrap().start, d(2026, 2, 9));
    assert_eq!(s.series.last().unwrap().end, d(2026, 2, 15));
}

#[test]
fn monthly_buckets_trim_partial_months() {
    let rows = vec![
        row(Uuid::new_v4(), d(2026, 1, 20), Some(Cinema)),
        row(Uuid::new_v4(), d(2026, 3, 31), Some(Cinema)),
    ];
    let s = summarize(
        &filter(d(2026, 1, 15), d(2026, 12, 19), vec![]),
        &rows,
        None,
    );
    assert_eq!(s.series.len(), 12);
    assert_eq!(s.series[0].start, d(2026, 1, 15));
    assert_eq!(s.series[0].end, d(2026, 1, 31));
    assert_eq!(s.series[0].watchings, 1);
    assert_eq!(s.series[2].watchings, 1);
    assert_eq!(s.series[11].end, d(2026, 12, 19));
}

#[test]
fn open_period_spans_the_rows_it_has() {
    let rows = vec![
        row(Uuid::new_v4(), d(2019, 6, 1), Some(Cinema)),
        row(Uuid::new_v4(), d(2026, 12, 19), Some(Cinema)),
    ];
    let s = summarize(&DiaryFilter::default(), &rows, None);
    assert_eq!(s.granularity, Some(Granularity::Year));
    assert_eq!(s.series.len(), 8);
    assert_eq!(s.series[0].start, d(2019, 6, 1));
    assert!(s.comparison.is_none());
}

#[test]
fn open_period_without_rows_has_no_series() {
    let s = summarize(&DiaryFilter::default(), &[], None);
    assert_eq!(s.granularity, None);
    assert!(s.series.is_empty());
}

#[test]
fn comparison_reports_its_period_and_counts() {
    let f = filter(d(2026, 1, 1), d(2026, 12, 19), vec![Some(Cinema)]);
    let previous = Period::new(Some(d(2025, 1, 1)), Some(d(2025, 12, 19))).unwrap();
    let prev_rows = vec![
        row(Uuid::new_v4(), d(2025, 2, 1), Some(Cinema)),
        row(Uuid::new_v4(), d(2025, 3, 1), Some(Cinema)),
    ];
    let rows = vec![row(Uuid::new_v4(), d(2026, 2, 1), Some(Cinema))];
    let s = summarize(&f, &rows, Some((previous, &prev_rows)));
    let c = s.comparison.unwrap();
    assert_eq!(c.period, previous);
    assert_eq!(c.totals.watchings, 2);
    assert_eq!(c.by_medium[0].medium, Some(Cinema));
    assert_eq!(c.by_medium[0].watchings, 2);
}
