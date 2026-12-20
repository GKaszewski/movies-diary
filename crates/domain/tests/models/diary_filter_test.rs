use chrono::NaiveDate;
use domain::{errors::DomainError, models::Period};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn closed(from: NaiveDate, to: NaiveDate) -> Period {
    Period::new(Some(from), Some(to)).unwrap()
}

#[test]
fn period_refuses_from_after_to() {
    let err = Period::new(Some(d(2026, 2, 1)), Some(d(2026, 1, 31))).unwrap_err();
    assert!(matches!(err, DomainError::ValidationError(_)));
}

#[test]
fn period_accepts_a_single_day_and_open_ends() {
    assert!(Period::new(Some(d(2026, 1, 1)), Some(d(2026, 1, 1))).is_ok());
    assert!(Period::new(Some(d(2026, 1, 1)), None).is_ok());
    assert!(Period::new(None, Some(d(2026, 1, 1))).is_ok());
    assert_eq!(Period::new(None, None).unwrap(), Period::all_time());
}

#[test]
fn year_to_date_compares_with_same_dates_a_year_earlier() {
    let p = closed(d(2026, 1, 1), d(2026, 12, 19));
    assert_eq!(p.comparison(), Some(closed(d(2025, 1, 1), d(2025, 12, 19))));
}

#[test]
fn a_whole_year_still_compares_with_the_year_before() {
    let p = closed(d(2026, 1, 1), d(2026, 12, 31));
    assert_eq!(p.comparison(), Some(closed(d(2025, 1, 1), d(2025, 12, 31))));
}

#[test]
fn a_month_compares_with_the_same_month_a_year_earlier() {
    let p = closed(d(2026, 12, 1), d(2026, 12, 19));
    assert_eq!(
        p.comparison(),
        Some(closed(d(2025, 12, 1), d(2025, 12, 19)))
    );
}

#[test]
fn leap_day_maps_to_february_28() {
    let p = closed(d(2028, 2, 29), d(2028, 3, 10));
    assert_eq!(p.comparison(), Some(closed(d(2027, 2, 28), d(2027, 3, 10))));
}

#[test]
fn longer_than_a_year_compares_with_the_equal_length_window_before() {
    // 2025-01-01..=2026-01-01 is 366 days.
    let p = closed(d(2025, 1, 1), d(2026, 1, 1));
    assert_eq!(p.comparison(), Some(closed(d(2024, 1, 1), d(2024, 12, 31))));
}

#[test]
fn open_ended_periods_have_no_comparison() {
    assert_eq!(Period::all_time().comparison(), None);
    assert_eq!(
        Period::new(Some(d(2026, 1, 1)), None).unwrap().comparison(),
        None
    );
    assert_eq!(
        Period::new(None, Some(d(2026, 1, 1))).unwrap().comparison(),
        None
    );
}

#[test]
fn medium_list_parses_named_mediums_and_unspecified() {
    use domain::models::DiaryFilter;
    use domain::value_objects::WatchMedium;
    assert_eq!(
        DiaryFilter::parse_mediums("cinema, media_server,unspecified").unwrap(),
        vec![
            Some(WatchMedium::Cinema),
            Some(WatchMedium::MediaServer),
            None
        ]
    );
    assert_eq!(DiaryFilter::parse_mediums("").unwrap(), vec![]);
    assert!(DiaryFilter::parse_mediums("cinema,vhs").is_err());
}

#[test]
fn period_bounds_parse_from_calendar_dates_only() {
    assert_eq!(
        Period::parse(Some("2026-01-01"), None).unwrap(),
        Period::new(Some(d(2026, 1, 1)), None).unwrap()
    );
    assert!(Period::parse(Some("2026-13-01"), None).is_err());
    assert!(Period::parse(None, Some("2026-01-01T10:00")).is_err());
    assert!(Period::parse(Some("2026-02-01"), Some("2026-01-01")).is_err());
}

mod subject {
    use super::d;
    use domain::models::{DiaryFilter, Period, PersonFilter, PersonRole};

    #[test]
    fn person_needs_both_an_id_and_a_role() {
        assert_eq!(PersonFilter::parse(None, None).unwrap(), None);
        assert_eq!(
            PersonFilter::parse(Some("525"), Some("director")).unwrap(),
            Some(PersonFilter {
                tmdb_person_id: 525,
                role: PersonRole::Director
            })
        );
        assert_eq!(
            PersonFilter::parse(Some("10990"), Some("cast"))
                .unwrap()
                .unwrap()
                .role,
            PersonRole::Cast
        );
        assert!(
            PersonFilter::parse(Some("525"), None).is_err(),
            "role missing"
        );
        assert!(
            PersonFilter::parse(None, Some("cast")).is_err(),
            "person missing"
        );
        assert!(
            PersonFilter::parse(Some("nolan"), Some("director")).is_err(),
            "not an id"
        );
        assert!(
            PersonFilter::parse(Some("525"), Some("writer")).is_err(),
            "unknown role"
        );
    }

    #[test]
    fn blank_genre_means_no_genre() {
        let f = DiaryFilter::default().with_genre(Some("  ".into()));
        assert_eq!(f.genre, None);
        let f = DiaryFilter::default().with_genre(Some(" Adventure ".into()));
        assert_eq!(f.genre.as_deref(), Some("Adventure"));
    }

    #[test]
    fn changing_the_period_keeps_genre_and_person() {
        let person = PersonFilter {
            tmdb_person_id: 525,
            role: PersonRole::Director,
        };
        let f = DiaryFilter::default()
            .with_genre(Some("Drama".into()))
            .with_person(Some(person));
        let moved = f.with_period(Period::new(Some(d(2025, 1, 1)), None).unwrap());
        assert_eq!(moved.genre.as_deref(), Some("Drama"));
        assert_eq!(moved.person, Some(person));
    }
}
