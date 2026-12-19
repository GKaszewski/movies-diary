use application::diary::{
    deps::GetDiarySummaryDeps, get_diary_summary, queries::GetDiarySummaryQuery,
};
use chrono::NaiveDate;
use domain::{
    models::{DiaryFilter, Period, SummaryRow},
    testing::FakeDiaryQuery,
    value_objects::WatchMedium,
};
use uuid::Uuid;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn row(day: NaiveDate, medium: Option<WatchMedium>) -> SummaryRow {
    SummaryRow {
        movie_id: Uuid::new_v4(),
        watched_on: day,
        medium,
    }
}

fn setup(user: Uuid) -> GetDiarySummaryDeps {
    let diary = FakeDiaryQuery::new();
    diary.seed_summary_row(user, row(d(2025, 3, 1), Some(WatchMedium::Cinema)));
    diary.seed_summary_row(user, row(d(2025, 12, 25), Some(WatchMedium::Cinema)));
    diary.seed_summary_row(user, row(d(2026, 2, 1), Some(WatchMedium::Cinema)));
    diary.seed_summary_row(user, row(d(2026, 4, 1), Some(WatchMedium::Streaming)));
    diary.seed_summary_row(
        Uuid::new_v4(),
        row(d(2026, 5, 1), Some(WatchMedium::Cinema)),
    );
    GetDiarySummaryDeps { diary }
}

#[tokio::test]
async fn summarizes_own_watchings_and_compares_with_last_year_same_dates() {
    let user = Uuid::new_v4();
    let summary = get_diary_summary::execute(
        &setup(user),
        GetDiarySummaryQuery {
            user_id: user,
            filter: DiaryFilter::new(
                Period::new(Some(d(2026, 1, 1)), Some(d(2026, 12, 19))).unwrap(),
                vec![Some(WatchMedium::Cinema)],
            ),
        },
    )
    .await
    .unwrap();

    assert_eq!(summary.totals.watchings, 1);
    let cmp = summary.comparison.expect("closed period has a comparison");
    assert_eq!(
        cmp.period,
        Period::new(Some(d(2025, 1, 1)), Some(d(2025, 12, 19))).unwrap()
    );
    assert_eq!(
        cmp.totals.watchings, 1,
        "only 2025-03-01; Dec 25 is past the 19th"
    );
}

#[tokio::test]
async fn all_time_has_no_comparison() {
    let user = Uuid::new_v4();
    let summary = get_diary_summary::execute(
        &setup(user),
        GetDiarySummaryQuery {
            user_id: user,
            filter: DiaryFilter::default(),
        },
    )
    .await
    .unwrap();
    assert_eq!(summary.totals.watchings, 4);
    assert!(summary.comparison.is_none());
}
