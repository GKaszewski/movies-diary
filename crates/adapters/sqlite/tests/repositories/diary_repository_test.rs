use domain::{
    models::collections::PageParams,
    models::{FeedSortBy, FollowingFilter},
    ports::DiaryQuery,
};
use sqlite::SqliteDiaryRepository;
use sqlx::SqlitePool;

async fn setup(pool: &SqlitePool) {
    sqlite::migrate(pool).await.unwrap();

    sqlx::query(
        "INSERT INTO users (id, email, username, password_hash, created_at) VALUES
         ('11111111-1111-1111-1111-111111111111', 'alice@example.com', 'alice', 'hash', '2024-01-01 00:00:00'),
         ('22222222-2222-2222-2222-222222222222', 'bob@example.com', 'bob', 'hash', '2024-01-01 00:00:00'),
         ('33333333-3333-3333-3333-333333333333', 'carol@remote.social', 'carol', 'hash', '2024-01-01 00:00:00')",
    )
    .execute(pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO movies (id, title, release_year) VALUES
         ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'Inception', 2010),
         ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 'Interstellar', 2014),
         ('cccccccc-cccc-cccc-cccc-cccccccccccc', 'Dune', 2021)",
    )
    .execute(pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO reviews (id, movie_id, user_id, rating, watched_at, created_at, remote_actor_url) VALUES
         ('a1a1a1a1-a1a1-a1a1-a1a1-a1a1a1a1a1a1', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '11111111-1111-1111-1111-111111111111', 5, '2024-01-01 00:00:00', '2024-01-01 00:00:00', NULL),
         ('b2b2b2b2-b2b2-b2b2-b2b2-b2b2b2b2b2b2', 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', '22222222-2222-2222-2222-222222222222', 3, '2024-01-02 00:00:00', '2024-01-02 00:00:00', NULL),
         ('c3c3c3c3-c3c3-c3c3-c3c3-c3c3c3c3c3c3', 'cccccccc-cccc-cccc-cccc-cccccccccccc', '33333333-3333-3333-3333-333333333333', 4, '2024-01-03 00:00:00', '2024-01-03 00:00:00', 'https://remote.social/users/carol')",
    )
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn activity_feed_sorts_by_rating_descending() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    let repo = SqliteDiaryRepository::new(pool);

    let page = PageParams::new(Some(10), Some(0)).unwrap();
    let result = repo
        .query_activity_feed_filtered(&page, &FeedSortBy::Rating, None, None)
        .await
        .unwrap();

    let ratings: Vec<u8> = result
        .items
        .iter()
        .map(|e| e.review().rating().value())
        .collect();
    assert_eq!(ratings, vec![5, 4, 3]);
}

#[tokio::test]
async fn activity_feed_filters_by_title_search() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    let repo = SqliteDiaryRepository::new(pool);

    let page = PageParams::new(Some(10), Some(0)).unwrap();
    let result = repo
        .query_activity_feed_filtered(&page, &FeedSortBy::Date, Some("Dune"), None)
        .await
        .unwrap();

    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].movie().title().value(), "Dune");
}

#[tokio::test]
async fn activity_feed_restricts_to_followed_local_and_remote_authors() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    let repo = SqliteDiaryRepository::new(pool);

    let filter = FollowingFilter {
        local_user_ids: vec![
            uuid::Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap(),
        ],
        remote_actor_urls: vec!["https://remote.social/users/carol".to_string()],
    };
    let page = PageParams::new(Some(10), Some(0)).unwrap();
    let result = repo
        .query_activity_feed_filtered(&page, &FeedSortBy::Date, None, Some(&filter))
        .await
        .unwrap();

    assert_eq!(result.items.len(), 2);
    let titles: Vec<String> = result
        .items
        .iter()
        .map(|e| e.movie().title().value().to_string())
        .collect();
    assert!(titles.contains(&"Inception".to_string()));
    assert!(titles.contains(&"Dune".to_string()));
}

#[tokio::test]
async fn movie_stats_for_local_review() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    let repo = SqliteDiaryRepository::new(pool);

    let movie_id = domain::value_objects::MovieId::from_uuid(
        uuid::Uuid::parse_str("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa").unwrap(),
    );
    let stats = repo.get_movie_stats(&movie_id).await.unwrap();

    assert_eq!(stats.total_count, 1);
    assert_eq!(stats.federated_count, 0);
    assert!((stats.avg_rating.unwrap() - 5.0).abs() < 0.001);
    assert_eq!(stats.rating_histogram[4], 1);
    assert_eq!(stats.rating_histogram[0], 0);
}

#[tokio::test]
async fn movie_social_feed_returns_reviews_for_movie() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    let repo = SqliteDiaryRepository::new(pool);

    let movie_id = domain::value_objects::MovieId::from_uuid(
        uuid::Uuid::parse_str("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa").unwrap(),
    );
    let page = PageParams::new(Some(10), Some(0)).unwrap();
    let result = repo.get_movie_social_feed(&movie_id, &page).await.unwrap();

    assert_eq!(result.total_count, 1);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].movie().title().value(), "Inception");
    assert_eq!(result.items[0].review().rating().value(), 5);
    assert_eq!(result.items[0].user_display_name(), "alice");
    assert!(!result.items[0].review().is_remote());
}

#[tokio::test]
async fn movie_social_feed_marks_federated_review_as_remote() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    let repo = SqliteDiaryRepository::new(pool);

    let movie_id = domain::value_objects::MovieId::from_uuid(
        uuid::Uuid::parse_str("cccccccc-cccc-cccc-cccc-cccccccccccc").unwrap(),
    );
    let page = PageParams::new(Some(10), Some(0)).unwrap();
    let result = repo.get_movie_social_feed(&movie_id, &page).await.unwrap();

    assert_eq!(result.total_count, 1);
    assert_eq!(result.items.len(), 1);
    assert!(result.items[0].review().is_remote());
    assert_eq!(
        result.items[0].user_email(),
        "https://remote.social/users/carol"
    );
}

#[tokio::test]
async fn movie_social_feed_offset_past_end_returns_no_items() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    let repo = SqliteDiaryRepository::new(pool);

    let movie_id = domain::value_objects::MovieId::from_uuid(
        uuid::Uuid::parse_str("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa").unwrap(),
    );
    let page = PageParams::new(Some(10), Some(5)).unwrap();
    let result = repo.get_movie_social_feed(&movie_id, &page).await.unwrap();

    assert_eq!(result.total_count, 1);
    assert_eq!(result.items.len(), 0);
}

#[tokio::test]
async fn movie_stats_counts_federated_review() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    let repo = SqliteDiaryRepository::new(pool);

    let movie_id = domain::value_objects::MovieId::from_uuid(
        uuid::Uuid::parse_str("cccccccc-cccc-cccc-cccc-cccccccccccc").unwrap(),
    );
    let stats = repo.get_movie_stats(&movie_id).await.unwrap();

    assert_eq!(stats.total_count, 1);
    assert_eq!(stats.federated_count, 1);
    assert_eq!(stats.rating_histogram[3], 1);
    assert_eq!(stats.rating_histogram[4], 0);
}

#[tokio::test]
async fn count_local_posts_excludes_remote_reviews() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    let repo = SqliteDiaryRepository::new(pool);

    let count = repo.count_local_posts().await.unwrap();
    assert_eq!(count, 2);
}

#[tokio::test]
async fn feeds_hide_reviews_of_deleted_local_authors() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    setup(&pool).await;
    sqlx::query("UPDATE users SET deleted_at = '2026-01-01T00:00:00Z' WHERE username = 'alice'")
        .execute(&pool)
        .await
        .unwrap();
    let repo = SqliteDiaryRepository::new(pool);

    let page = PageParams::new(Some(10), Some(0)).unwrap();
    let feed = repo
        .query_activity_feed_filtered(&page, &FeedSortBy::Date, None, None)
        .await
        .unwrap();
    assert_eq!(feed.total_count, 2);
    assert!(
        feed.items
            .iter()
            .all(|e| e.movie().title().value() != "Inception")
    );

    let movie = domain::value_objects::MovieId::from_uuid(
        uuid::Uuid::parse_str("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa").unwrap(),
    );
    let social = repo.get_movie_social_feed(&movie, &page).await.unwrap();
    assert!(social.items.is_empty());
}

mod diary_filter {
    use chrono::NaiveDate;
    use domain::{
        models::{
            DiaryFilter, DiaryPageQuery, Period, PersonFilter, PersonRole, collections::PageParams,
        },
        ports::DiaryQuery,
        value_objects::{UserId, WatchMedium},
    };
    use sqlite::SqliteDiaryRepository;
    use sqlx::SqlitePool;
    use uuid::Uuid;

    const ALICE: &str = "11111111-1111-1111-1111-111111111111";

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    /// Alice: Inception in a cinema on 2025-12-31 23:30 and 2026-01-01, Dune
    /// on her media server 2026-03-01, Interstellar unspecified 2026-12-31.
    async fn repo() -> SqliteDiaryRepository {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        super::setup(&pool).await;
        sqlx::query("DELETE FROM reviews")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO reviews (id, movie_id, user_id, rating, watched_at, created_at, watch_medium) VALUES
             ('d1000000-0000-0000-0000-000000000001', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '11111111-1111-1111-1111-111111111111', 5, '2025-12-31 23:30:00', '2025-12-31 23:30:00', 'cinema'),
             ('d1000000-0000-0000-0000-000000000002', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '11111111-1111-1111-1111-111111111111', 4, '2026-01-01 00:00:00', '2026-01-01 00:00:00', 'cinema'),
             ('d1000000-0000-0000-0000-000000000003', 'cccccccc-cccc-cccc-cccc-cccccccccccc', '11111111-1111-1111-1111-111111111111', 4, '2026-03-01 20:00:00', '2026-03-01 20:00:00', 'media_server'),
             ('d1000000-0000-0000-0000-000000000004', 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', '11111111-1111-1111-1111-111111111111', 3, '2026-12-31 23:59:59', '2026-12-31 23:59:59', NULL),
             ('d1000000-0000-0000-0000-000000000005', 'cccccccc-cccc-cccc-cccc-cccccccccccc', '22222222-2222-2222-2222-222222222222', 2, '2026-02-01 00:00:00', '2026-02-01 00:00:00', 'cinema')",
        )
        .execute(&pool)
        .await
        .unwrap();
        // Nolan (525) directs Inception and Interstellar, Villeneuve (137427)
        // Dune; Michael Caine (3895) is in Inception and Interstellar's cast.
        for sql in [
            "INSERT INTO movie_crew (movie_id, tmdb_person_id, name, job, department) VALUES
             ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 525, 'Christopher Nolan', 'Director', 'Directing'),
             ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 525, 'Christopher Nolan', 'Writer', 'Writing'),
             ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 525, 'Christopher Nolan', 'Director', 'Directing'),
             ('cccccccc-cccc-cccc-cccc-cccccccccccc', 137427, 'Denis Villeneuve', 'Director', 'Directing')",
            "INSERT INTO movie_cast (movie_id, tmdb_person_id, name, character, billing_order) VALUES
             ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 3895, 'Michael Caine', 'Miles', 5),
             ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 3895, 'Michael Caine', 'Brand', 4),
             ('cccccccc-cccc-cccc-cccc-cccccccccccc', 1190668, 'Timothée Chalamet', 'Paul', 0)",
            "INSERT INTO movie_genres (movie_id, tmdb_id, name) VALUES
             ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 28, 'Action'),
             ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 878, 'Science Fiction'),
             ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 878, 'Science Fiction'),
             ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 18, 'Drama'),
             ('cccccccc-cccc-cccc-cccc-cccccccccccc', 12, 'Adventure')",
        ] {
            sqlx::query(sql).execute(&pool).await.unwrap();
        }
        SqliteDiaryRepository::new(pool)
    }

    fn year_2026(mediums: Vec<Option<WatchMedium>>) -> DiaryFilter {
        DiaryFilter::new(
            Period::new(Some(d(2026, 1, 1)), Some(d(2026, 12, 31))).unwrap(),
            mediums,
        )
    }

    fn alice_page(filter: DiaryFilter) -> DiaryPageQuery {
        DiaryPageQuery {
            user_id: Some(UserId::from_uuid(Uuid::parse_str(ALICE).unwrap())),
            page: PageParams::new(Some(50), Some(0)).unwrap(),
            filter,
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn period_covers_whole_calendar_days_inclusive() {
        let repo = repo().await;
        let page = repo
            .query_diary(&alice_page(year_2026(vec![])))
            .await
            .unwrap();
        assert_eq!(page.total_count, 3);
        assert_eq!(page.items.len(), 3);
    }

    #[tokio::test]
    async fn mediums_filter_includes_unspecified_on_request() {
        let repo = repo().await;
        let page = repo
            .query_diary(&alice_page(year_2026(vec![
                Some(WatchMedium::Cinema),
                None,
            ])))
            .await
            .unwrap();
        let titles: Vec<&str> = page
            .items
            .iter()
            .map(|e| e.movie().title().value())
            .collect();
        assert_eq!(page.total_count, 2);
        assert!(titles.contains(&"Inception") && titles.contains(&"Interstellar"));
    }

    #[tokio::test]
    async fn filter_applies_without_a_user() {
        let repo = repo().await;
        let q = DiaryPageQuery {
            page: PageParams::new(Some(50), Some(0)).unwrap(),
            filter: year_2026(vec![Some(WatchMedium::Cinema)]),
            ..Default::default()
        };
        let page = repo.query_diary(&q).await.unwrap();
        assert_eq!(page.total_count, 2, "alice 2026-01-01 and bob 2026-02-01");
    }

    #[tokio::test]
    async fn summary_rows_are_the_users_own_matching_watchings() {
        let repo = repo().await;
        let alice = UserId::from_uuid(Uuid::parse_str(ALICE).unwrap());
        let rows = repo
            .summary_rows(
                &alice,
                &year_2026(vec![
                    Some(WatchMedium::Cinema),
                    Some(WatchMedium::MediaServer),
                ]),
            )
            .await
            .unwrap();
        let days: Vec<NaiveDate> = rows.iter().map(|r| r.watched_on).collect();
        assert_eq!(days, vec![d(2026, 1, 1), d(2026, 3, 1)]);
        assert_eq!(rows[1].medium, Some(WatchMedium::MediaServer));
    }

    fn titles(
        page: &domain::models::collections::Paginated<domain::models::DiaryEntry>,
    ) -> Vec<String> {
        let mut t: Vec<String> = page
            .items
            .iter()
            .map(|e| e.movie().title().value().to_string())
            .collect();
        t.sort();
        t
    }

    fn all_time() -> DiaryFilter {
        DiaryFilter::new(Period::all_time(), vec![])
    }

    #[tokio::test]
    async fn genre_narrows_to_movies_with_that_genre() {
        let repo = repo().await;
        let page = repo
            .query_diary(&alice_page(
                all_time().with_genre(Some("Science Fiction".into())),
            ))
            .await
            .unwrap();
        assert_eq!(page.total_count, 3, "Inception twice + Interstellar");
        assert_eq!(
            titles(&page),
            vec!["Inception", "Inception", "Interstellar"]
        );
    }

    #[tokio::test]
    async fn director_narrows_by_crew_job_not_other_credits() {
        let repo = repo().await;
        let nolan = PersonFilter {
            tmdb_person_id: 525,
            role: PersonRole::Director,
        };
        let page = repo
            .query_diary(&alice_page(all_time().with_person(Some(nolan))))
            .await
            .unwrap();
        // Inception lists Nolan as Director *and* Writer: still one row per watching.
        assert_eq!(page.total_count, 3);
        assert_eq!(
            titles(&page),
            vec!["Inception", "Inception", "Interstellar"]
        );
    }

    #[tokio::test]
    async fn cast_role_does_not_match_directors() {
        let repo = repo().await;
        let as_cast = |id| PersonFilter {
            tmdb_person_id: id,
            role: PersonRole::Cast,
        };
        let caine = repo
            .query_diary(&alice_page(all_time().with_person(Some(as_cast(3895)))))
            .await
            .unwrap();
        assert_eq!(caine.total_count, 3);
        let nolan_as_cast = repo
            .query_diary(&alice_page(all_time().with_person(Some(as_cast(525)))))
            .await
            .unwrap();
        assert_eq!(nolan_as_cast.total_count, 0);
    }

    #[tokio::test]
    async fn genre_person_period_and_medium_combine() {
        let repo = repo().await;
        let nolan = PersonFilter {
            tmdb_person_id: 525,
            role: PersonRole::Director,
        };
        let any_medium = year_2026(vec![])
            .with_genre(Some("Science Fiction".into()))
            .with_person(Some(nolan));
        let page = repo.query_diary(&alice_page(any_medium)).await.unwrap();
        assert_eq!(
            titles(&page),
            vec!["Inception", "Interstellar"],
            "2026 only, no Dune"
        );

        let f = year_2026(vec![Some(WatchMedium::Cinema)])
            .with_genre(Some("Science Fiction".into()))
            .with_person(Some(nolan));
        let page = repo.query_diary(&alice_page(f.clone())).await.unwrap();
        assert_eq!(page.total_count, 1, "only the 2026-01-01 cinema Inception");

        let alice = UserId::from_uuid(Uuid::parse_str(ALICE).unwrap());
        let rows = repo.summary_rows(&alice, &f).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].watched_on, d(2026, 1, 1));
    }
}
