//! Profile Stats count distinct movies ("films"), never watchings.

use domain::{ports::StatsRepository, value_objects::UserId};
use sqlite::SqliteStatsRepository;
use sqlx::SqlitePool;
use uuid::Uuid;

const ALICE: &str = "11111111-1111-1111-1111-111111111111";

/// Alice watched Inception three times (cinema, cinema, streaming), Interstellar
/// once (streaming) and an unenriched home video once (tv).
async fn repo() -> SqliteStatsRepository {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    sqlite::migrate(&pool).await.unwrap();
    for sql in [
        "INSERT INTO users (id, email, username, password_hash, created_at) VALUES
         ('11111111-1111-1111-1111-111111111111', 'alice@example.com', 'alice', 'hash', '2024-01-01 00:00:00')",
        "INSERT INTO movies (id, title, release_year, director) VALUES
         ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'Inception', 2010, 'Christopher Nolan'),
         ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 'Interstellar', 2014, 'Christopher Nolan'),
         ('cccccccc-cccc-cccc-cccc-cccccccccccc', 'Home Video', 2001, 'Uncle Bob')",
        "INSERT INTO reviews (id, movie_id, user_id, rating, watched_at, created_at, watch_medium) VALUES
         ('d1000000-0000-0000-0000-000000000001', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '11111111-1111-1111-1111-111111111111', 5, '2024-01-01 00:00:00', '2024-01-01 00:00:00', 'cinema'),
         ('d1000000-0000-0000-0000-000000000002', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '11111111-1111-1111-1111-111111111111', 5, '2024-02-01 00:00:00', '2024-02-01 00:00:00', 'cinema'),
         ('d1000000-0000-0000-0000-000000000003', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '11111111-1111-1111-1111-111111111111', 5, '2024-03-01 00:00:00', '2024-03-01 00:00:00', 'streaming'),
         ('d1000000-0000-0000-0000-000000000004', 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', '11111111-1111-1111-1111-111111111111', 4, '2024-04-01 00:00:00', '2024-04-01 00:00:00', 'streaming'),
         ('d1000000-0000-0000-0000-000000000005', 'cccccccc-cccc-cccc-cccc-cccccccccccc', '11111111-1111-1111-1111-111111111111', 3, '2024-05-01 00:00:00', '2024-05-01 00:00:00', 'tv')",
        "INSERT INTO movie_crew (movie_id, tmdb_person_id, name, job, department, profile_path) VALUES
         ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 525, 'Christopher Nolan', 'Director', 'Directing', '/nolan.jpg'),
         ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 525, 'Christopher Nolan', 'Writer', 'Writing', '/nolan.jpg'),
         ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 525, 'Christopher Nolan', 'Director', 'Directing', '/nolan.jpg'),
         ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 1000, 'Hoyte van Hoytema', 'Director of Photography', 'Camera', NULL)",
        "INSERT INTO movie_genres (movie_id, tmdb_id, name) VALUES
         ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 878, 'Science Fiction'),
         ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 878, 'Science Fiction'),
         ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 18, 'Drama')",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    SqliteStatsRepository::new(pool)
}

fn alice() -> UserId {
    UserId::from_uuid(Uuid::parse_str(ALICE).unwrap())
}

#[tokio::test]
async fn directors_are_crew_people_counted_in_distinct_movies() {
    let t = repo().await.get_user_trends(&alice()).await.unwrap();
    assert_eq!(
        t.top_directors.len(),
        1,
        "only job = Director; unenriched movies have no crew"
    );
    let nolan = &t.top_directors[0];
    assert_eq!(nolan.director, "Christopher Nolan");
    assert_eq!(nolan.tmdb_person_id, 525);
    assert_eq!(nolan.profile_path.as_deref(), Some("/nolan.jpg"));
    assert_eq!(nolan.count, 2, "Inception (seen 3x) + Interstellar");
    assert_eq!(t.max_director_count, 2);
}

#[tokio::test]
async fn genres_count_distinct_movies() {
    let t = repo().await.get_user_trends(&alice()).await.unwrap();
    let sci_fi = t
        .top_genres
        .iter()
        .find(|g| g.genre == "Science Fiction")
        .unwrap();
    assert_eq!(sci_fi.count, 2);
}

#[tokio::test]
async fn watch_mediums_count_distinct_movies_per_medium() {
    let t = repo().await.get_user_trends(&alice()).await.unwrap();
    let count = |m: &str| {
        t.watch_medium_distribution
            .iter()
            .find(|w| w.medium == m)
            .unwrap()
            .count
    };
    assert_eq!(
        count("cinema"),
        1,
        "Inception twice in a cinema is one film"
    );
    assert_eq!(count("streaming"), 2, "Inception and Interstellar");
    assert_eq!(count("tv"), 1);
}
