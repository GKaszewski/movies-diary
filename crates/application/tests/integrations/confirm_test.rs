use crate::support::confirm_watch_events_command;
use std::sync::Arc;

use domain::models::{WatchEvent, WatchEventSource};
use domain::ports::{MovieCommand, WatchEventCommand};
use domain::testing::InMemoryStore;
use domain::value_objects::UserId;
use uuid::Uuid;

use crate::support::NoopReviewLogger;
use application::integrations::commands::{ConfirmWatchEventsCommand, WatchEventConfirmation};
use application::integrations::confirm;
use application::integrations::deps::ConfirmWatchEventsDeps;

fn noop_logger() -> Arc<dyn application::ports::ReviewLogger> {
    Arc::new(NoopReviewLogger)
}

fn deps(
    watch_events: &Arc<InMemoryStore>,
    review_logger: Arc<dyn application::ports::ReviewLogger>,
) -> ConfirmWatchEventsDeps {
    ConfirmWatchEventsDeps {
        watch_event_command: Arc::clone(watch_events) as _,
        watch_event_query: Arc::clone(watch_events) as _,
        review_logger,
    }
}

#[tokio::test]
async fn confirms_watch_event_via_review_logger() {
    let watch_events = InMemoryStore::new();
    let uid = Uuid::new_v4();

    let event = WatchEvent::new(
        UserId::from_uuid(uid),
        "Test Movie".into(),
        Some(2024),
        None,
        WatchEventSource::Jellyfin,
        chrono::Utc::now().naive_utc(),
        None,
    );
    let event_id = event.id().value();
    watch_events.save(&event, &[]).await.unwrap();

    let result = confirm::execute(
        &deps(&watch_events, noop_logger()),
        confirm_watch_events_command(uid, event_id, 4),
    )
    .await
    .unwrap();

    assert_eq!(result.confirmed, 1);
}

#[tokio::test]
async fn empty_confirmations_returns_zero() {
    let watch_events = InMemoryStore::new();

    let result = confirm::execute(
        &deps(&watch_events, noop_logger()),
        ConfirmWatchEventsCommand {
            user_id: Uuid::new_v4(),
            confirmations: vec![],
        },
    )
    .await
    .unwrap();

    assert_eq!(result.confirmed, 0);
}

#[tokio::test]
async fn confirms_event_with_external_metadata_id_and_no_movie_id() {
    let watch_events = InMemoryStore::new();
    let uid = Uuid::new_v4();

    let event = WatchEvent::new(
        UserId::from_uuid(uid),
        "External Movie".into(),
        Some(2023),
        Some("tt1234567".into()),
        WatchEventSource::Jellyfin,
        chrono::Utc::now().naive_utc(),
        None,
    );
    let event_id = event.id().value();
    watch_events.save(&event, &[]).await.unwrap();

    let result = confirm::execute(
        &deps(&watch_events, noop_logger()),
        ConfirmWatchEventsCommand {
            user_id: uid,
            confirmations: vec![WatchEventConfirmation {
                watch_event_id: event_id,
                rating: 3,
                comment: Some("Great film".into()),
            }],
        },
    )
    .await
    .unwrap();

    assert_eq!(result.confirmed, 1);
}

#[tokio::test]
async fn rejects_other_users_event() {
    let watch_events = InMemoryStore::new();
    let owner = Uuid::new_v4();
    let intruder = Uuid::new_v4();

    let event = WatchEvent::new(
        UserId::from_uuid(owner),
        "Movie".into(),
        None,
        None,
        WatchEventSource::Jellyfin,
        chrono::Utc::now().naive_utc(),
        None,
    );
    let event_id = event.id().value();
    watch_events.save(&event, &[]).await.unwrap();

    let result = confirm::execute(
        &deps(&watch_events, noop_logger()),
        confirm_watch_events_command(intruder, event_id, 3),
    )
    .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn fails_when_event_not_found() {
    let watch_events = InMemoryStore::new();

    let result = confirm::execute(
        &deps(&watch_events, noop_logger()),
        confirm_watch_events_command(Uuid::new_v4(), Uuid::new_v4(), 4),
    )
    .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn confirms_event_with_movie_id() {
    let watch_events = InMemoryStore::new();
    let uid = Uuid::new_v4();
    let movie_uuid = Uuid::new_v4();

    let event = WatchEvent::new(
        UserId::from_uuid(uid),
        "Movie With Id".into(),
        Some(2024),
        None,
        WatchEventSource::Jellyfin,
        chrono::Utc::now().naive_utc(),
        Some(domain::value_objects::MovieId::from_uuid(movie_uuid)),
    );
    let event_id = event.id().value();
    watch_events.save(&event, &[]).await.unwrap();

    // Also seed movie repo so review_logger can find it
    let movies = domain::testing::InMemoryStore::new();
    let movie = domain::models::Movie::from_persistence(
        domain::value_objects::MovieId::from_uuid(movie_uuid),
        None,
        domain::value_objects::MovieTitle::new("Movie With Id".into()).unwrap(),
        domain::value_objects::ReleaseYear::new(2024).unwrap(),
        None,
        None,
    );
    movies.upsert_movie(&movie, &[]).await.unwrap();

    // Build a real review logger
    let reviews = domain::testing::InMemoryStore::new();
    let watchlist = domain::testing::InMemoryStore::new();
    let review_logger: Arc<dyn application::ports::ReviewLogger> =
        Arc::new(application::diary::review_logger::DefaultReviewLogger::new(
            Arc::clone(&movies) as _,
            Arc::clone(&movies) as _,
            Arc::clone(&reviews) as _,
            Arc::clone(&watchlist) as _,
            Arc::new(domain::testing::FakeMetadataClient) as _,
        ));

    let result = confirm::execute(
        &deps(&watch_events, review_logger),
        confirm_watch_events_command(uid, event_id, 4),
    )
    .await
    .unwrap();

    assert_eq!(result.confirmed, 1);
}

#[tokio::test]
async fn confirms_event_without_movie_id_and_without_external_metadata_id() {
    let watch_events = InMemoryStore::new();
    let uid = Uuid::new_v4();

    let event = WatchEvent::new(
        UserId::from_uuid(uid),
        "Title Only Movie".into(),
        Some(2022),
        None,
        WatchEventSource::Jellyfin,
        chrono::Utc::now().naive_utc(),
        None,
    );
    let event_id = event.id().value();
    watch_events.save(&event, &[]).await.unwrap();

    let result = confirm::execute(
        &deps(&watch_events, noop_logger()),
        ConfirmWatchEventsCommand {
            user_id: uid,
            confirmations: vec![WatchEventConfirmation {
                watch_event_id: event_id,
                rating: 5,
                comment: Some("Amazing".into()),
            }],
        },
    )
    .await
    .unwrap();

    assert_eq!(result.confirmed, 1);
}

#[tokio::test]
async fn confirms_multiple_events() {
    let watch_events = InMemoryStore::new();
    let uid = Uuid::new_v4();

    let event1 = WatchEvent::new(
        UserId::from_uuid(uid),
        "Movie One".into(),
        Some(2020),
        None,
        WatchEventSource::Jellyfin,
        chrono::Utc::now().naive_utc(),
        None,
    );
    let id1 = event1.id().value();

    let event2 = WatchEvent::new(
        UserId::from_uuid(uid),
        "Movie Two".into(),
        Some(2021),
        None,
        WatchEventSource::Jellyfin,
        chrono::Utc::now().naive_utc(),
        None,
    );
    let id2 = event2.id().value();

    watch_events.save(&event1, &[]).await.unwrap();
    watch_events.save(&event2, &[]).await.unwrap();

    let result = confirm::execute(
        &deps(&watch_events, noop_logger()),
        ConfirmWatchEventsCommand {
            confirmations: vec![
                WatchEventConfirmation {
                    watch_event_id: id1,
                    rating: 3,
                    comment: None,
                },
                WatchEventConfirmation {
                    watch_event_id: id2,
                    rating: 4,
                    comment: None,
                },
            ],
            ..confirm_watch_events_command(uid, id1, 3)
        },
    )
    .await
    .unwrap();

    assert_eq!(result.confirmed, 2);
}

#[tokio::test]
async fn confirms_event_without_year() {
    let watch_events = InMemoryStore::new();
    let uid = Uuid::new_v4();

    let event = WatchEvent::new(
        UserId::from_uuid(uid),
        "No Year Movie".into(),
        None,
        None,
        WatchEventSource::Jellyfin,
        chrono::Utc::now().naive_utc(),
        None,
    );
    let event_id = event.id().value();
    watch_events.save(&event, &[]).await.unwrap();

    let result = confirm::execute(
        &deps(&watch_events, noop_logger()),
        confirm_watch_events_command(uid, event_id, 3),
    )
    .await
    .unwrap();

    assert_eq!(result.confirmed, 1);
}

#[tokio::test]
async fn reports_the_movies_whose_watchlist_entries_were_fulfilled() {
    let watch_events = InMemoryStore::new();
    let movies = InMemoryStore::new();
    let uid = Uuid::new_v4();
    let watchlisted = domain::testing::test_movie_with_year("Notting Hill", 1999);
    let unlisted = domain::testing::test_movie_with_year("Heat", 1995);
    movies.upsert_movie(&watchlisted, &[]).await.unwrap();
    movies.upsert_movie(&unlisted, &[]).await.unwrap();
    domain::ports::WatchlistRepository::add(
        &*movies,
        &domain::models::WatchlistEntry::new(UserId::from_uuid(uid), watchlisted.id().clone()),
        &[],
    )
    .await
    .unwrap();
    let mut confirmations = Vec::new();
    for movie in [&watchlisted, &unlisted] {
        let event = WatchEvent::new(
            UserId::from_uuid(uid),
            movie.title().value().to_string(),
            Some(movie.release_year().value()),
            None,
            WatchEventSource::Jellyfin,
            chrono::Utc::now().naive_utc(),
            Some(movie.id().clone()),
        );
        confirmations.push(WatchEventConfirmation {
            watch_event_id: event.id().value(),
            rating: 4,
            comment: None,
        });
        watch_events.save(&event, &[]).await.unwrap();
    }
    let review_logger: Arc<dyn application::ports::ReviewLogger> =
        Arc::new(application::diary::review_logger::DefaultReviewLogger::new(
            Arc::clone(&movies) as _,
            Arc::clone(&movies) as _,
            Arc::clone(&movies) as _,
            Arc::clone(&movies) as _,
            Arc::new(domain::testing::FakeMetadataClient) as _,
        ));

    let result = confirm::execute(
        &deps(&watch_events, review_logger),
        ConfirmWatchEventsCommand {
            user_id: uid,
            confirmations,
        },
    )
    .await
    .unwrap();

    assert_eq!(result.confirmed, 2);
    let fulfilled: Vec<_> = result
        .watchlist_fulfilled
        .iter()
        .map(|t| t.value())
        .collect();
    assert_eq!(fulfilled, vec!["Notting Hill"]);
}
