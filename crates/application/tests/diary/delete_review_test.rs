use domain::testing::{test_movie_with_year, test_review};
use std::sync::Arc;

use domain::{
    errors::DomainError,
    models::{ModerationActionKind, PersistedReview, Review, ReviewSource, User, UserRole},
    ports::{MovieCommand, MovieQuery, ReviewRepository, UserRepository},
    testing::{FakeDiaryQuery, InMemoryStore, test_user},
    value_objects::{Email, MovieId, PasswordHash, ReviewId, UserId, Username},
};

use application::{
    diary::commands::DeleteReviewCommand, diary::delete_review, diary::deps::DeleteReviewDeps,
};

#[tokio::test]
async fn deleting_a_review_removes_it() {
    let movies = InMemoryStore::new();
    let reviews = Arc::clone(&movies);
    let diary = FakeDiaryQuery::new();

    let movie = test_movie_with_year("Terminator", 1984);
    let user_id = UserId::from_uuid(uuid::Uuid::new_v4());
    let review = test_review(movie.id(), &user_id, 4);

    movies.upsert_movie(&movie, &[]).await.unwrap();
    reviews.save_review(&review, &[]).await.unwrap();
    diary.seed_history(movie.clone(), vec![]);

    let deps = DeleteReviewDeps {
        review: Arc::clone(&reviews) as _,
        diary: diary.clone() as _,
        user: InMemoryStore::new() as _,
    };

    delete_review::execute(
        &deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: user_id.value(),
            reason: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(reviews.review_count(), 0, "review should be deleted");
    assert!(
        movies.get_movie_by_id(movie.id()).await.unwrap().is_none(),
        "movie should be deleted when no reviews remain"
    );
}

#[tokio::test]
async fn deleting_another_users_review_is_unauthorized() {
    let reviews = InMemoryStore::new();
    let diary = FakeDiaryQuery::new();

    let movie_id = MovieId::from_uuid(uuid::Uuid::new_v4());
    let owner_id = UserId::from_uuid(uuid::Uuid::new_v4());
    let other_id = uuid::Uuid::new_v4();
    let review = test_review(&movie_id, &owner_id, 4);

    reviews.save_review(&review, &[]).await.unwrap();

    let deps = DeleteReviewDeps {
        review: Arc::clone(&reviews) as _,
        diary: diary as _,
        user: InMemoryStore::new() as _,
    };

    let result = delete_review::execute(
        &deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: other_id,
            reason: None,
        },
    )
    .await;

    assert!(result.is_err(), "wrong user should not be able to delete");
    assert_eq!(reviews.review_count(), 1, "review should still exist");
}

#[tokio::test]
async fn deleting_a_review_removes_it_and_records_its_event_together() {
    let movies = InMemoryStore::new();
    let diary = FakeDiaryQuery::new();
    let movie = test_movie_with_year("Terminator", 1984);
    let user_id = UserId::from_uuid(uuid::Uuid::new_v4());
    let review = test_review(movie.id(), &user_id, 4);
    movies.upsert_movie(&movie, &[]).await.unwrap();
    movies.save_review(&review, &[]).await.unwrap();
    let other = test_review(movie.id(), &UserId::from_uuid(uuid::Uuid::new_v4()), 3);
    movies.save_review(&other, &[]).await.unwrap();
    diary.seed_history(movie.clone(), vec![review.clone()]);
    let deps = DeleteReviewDeps {
        review: Arc::clone(&movies) as _,
        diary: diary.clone() as _,
        user: InMemoryStore::new() as _,
    };

    delete_review::execute(
        &deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: user_id.value(),
            reason: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(movies.review_count(), 1);
    let recorded = movies.recorded_events();
    assert_eq!(recorded.len(), 1);
    assert!(matches!(
        recorded[0],
        domain::events::DomainEvent::ReviewDeleted { .. }
    ));
}

#[tokio::test]
async fn a_refused_delete_propagates_and_records_nothing() {
    let movies = InMemoryStore::new();
    let diary = FakeDiaryQuery::new();
    let user_id = UserId::from_uuid(uuid::Uuid::new_v4());
    let review = test_review(&MovieId::generate(), &user_id, 4);
    movies.save_review(&review, &[]).await.unwrap();
    diary.seed_history(test_movie_with_year("Terminator", 1984), vec![]);
    let deps = DeleteReviewDeps {
        review: Arc::new(crate::edit_review_test::WriteRefusingReviews(Arc::clone(
            &movies,
        ))),
        diary: diary as _,
        user: InMemoryStore::new() as _,
    };

    let result = delete_review::execute(
        &deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: user_id.value(),
            reason: None,
        },
    )
    .await;

    assert!(result.is_err());
    assert_eq!(movies.review_count(), 1);
    assert!(movies.recorded_events().is_empty());
}

#[tokio::test]
async fn deleting_the_last_review_records_movie_deleted_with_the_movie_delete() {
    let movies = InMemoryStore::new();
    let diary = FakeDiaryQuery::new();
    let movie = test_movie_with_year("Terminator", 1984);
    let user_id = UserId::from_uuid(uuid::Uuid::new_v4());
    let review = test_review(movie.id(), &user_id, 4);
    movies.upsert_movie(&movie, &[]).await.unwrap();
    movies.save_review(&review, &[]).await.unwrap();
    diary.seed_history(movie.clone(), vec![]);
    let deps = DeleteReviewDeps {
        review: Arc::clone(&movies) as _,
        diary: diary as _,
        user: InMemoryStore::new() as _,
    };

    delete_review::execute(
        &deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: user_id.value(),
            reason: None,
        },
    )
    .await
    .unwrap();

    assert!(movies.get_movie_by_id(movie.id()).await.unwrap().is_none());
    let recorded = movies.recorded_events();
    assert!(matches!(
        recorded[0],
        domain::events::DomainEvent::ReviewDeleted { .. }
    ));
    assert!(matches!(
        &recorded[1],
        domain::events::DomainEvent::MovieDeleted { movie_id, .. } if movie_id == movie.id()
    ));
    assert_eq!(recorded.len(), 2);
}

#[tokio::test]
async fn deleting_a_review_while_viewings_remain_keeps_the_movie_and_records_no_movie_deleted() {
    let movies = InMemoryStore::new();
    let diary = FakeDiaryQuery::new();
    let movie = test_movie_with_year("Terminator", 1984);
    let user_id = UserId::from_uuid(uuid::Uuid::new_v4());
    let review = test_review(movie.id(), &user_id, 4);
    let other = test_review(movie.id(), &UserId::from_uuid(uuid::Uuid::new_v4()), 3);
    movies.upsert_movie(&movie, &[]).await.unwrap();
    movies.save_review(&review, &[]).await.unwrap();
    movies.save_review(&other, &[]).await.unwrap();
    diary.seed_history(movie.clone(), vec![other.clone()]);
    let deps = DeleteReviewDeps {
        review: Arc::clone(&movies) as _,
        diary: diary as _,
        user: InMemoryStore::new() as _,
    };

    delete_review::execute(
        &deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: user_id.value(),
            reason: None,
        },
    )
    .await
    .unwrap();

    assert!(movies.get_movie_by_id(movie.id()).await.unwrap().is_some());
    assert!(
        !movies
            .recorded_events()
            .iter()
            .any(|e| matches!(e, domain::events::DomainEvent::MovieDeleted { .. }))
    );
}

#[tokio::test]
async fn a_refused_review_and_movie_delete_leaves_review_and_movie_and_records_nothing() {
    let movies = InMemoryStore::new();
    let diary = FakeDiaryQuery::new();
    let movie = test_movie_with_year("Terminator", 1984);
    let user_id = UserId::from_uuid(uuid::Uuid::new_v4());
    let review = test_review(movie.id(), &user_id, 4);
    movies.upsert_movie(&movie, &[]).await.unwrap();
    movies.save_review(&review, &[]).await.unwrap();
    diary.seed_history(movie.clone(), vec![]);
    let deps = DeleteReviewDeps {
        review: Arc::new(crate::edit_review_test::WriteRefusingReviews(Arc::clone(
            &movies,
        ))),
        diary: diary as _,
        user: InMemoryStore::new() as _,
    };

    let result = delete_review::execute(
        &deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: user_id.value(),
            reason: None,
        },
    )
    .await;

    assert!(result.is_err());
    assert_eq!(movies.review_count(), 1);
    assert!(movies.get_movie_by_id(movie.id()).await.unwrap().is_some());
    assert!(movies.recorded_events().is_empty());
}

struct AdminRemoval {
    store: Arc<InMemoryStore>,
    deps: DeleteReviewDeps,
    admin: User,
    author: User,
    movie: domain::models::Movie,
}

async fn admin_removal() -> AdminRemoval {
    let store = InMemoryStore::new();
    let diary = FakeDiaryQuery::new();
    let admin = User::new(
        Email::new("root@example.com".into()).unwrap(),
        Username::new("root".into()).unwrap(),
        PasswordHash::new("hashed-password".into()).unwrap(),
        UserRole::Admin,
    );
    let author = test_user("spammer");
    UserRepository::save(&*store, &admin).await.unwrap();
    UserRepository::save(&*store, &author).await.unwrap();
    let movie = test_movie_with_year("3D XPoint Technology", 2024);
    store.upsert_movie(&movie, &[]).await.unwrap();
    diary.seed_history(movie.clone(), vec![]);
    AdminRemoval {
        deps: DeleteReviewDeps {
            review: Arc::clone(&store) as _,
            diary: diary as _,
            user: Arc::clone(&store) as _,
        },
        store,
        admin,
        author,
        movie,
    }
}

#[tokio::test]
async fn an_admin_removes_another_users_review_and_records_a_moderation_action() {
    let f = admin_removal().await;
    let review = test_review(f.movie.id(), f.author.id(), 2);
    f.store.save_review(&review, &[]).await.unwrap();

    delete_review::execute(
        &f.deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: f.admin.id().value(),
            reason: Some("  advertising  ".into()),
        },
    )
    .await
    .unwrap();

    assert_eq!(f.store.review_count(), 0);
    let actions = f.store.moderation_actions();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].admin_id(), f.admin.id());
    assert_eq!(actions[0].admin_username().value(), "root");
    assert_eq!(
        actions[0].kind(),
        &ModerationActionKind::ReviewRemoved {
            author: f.author.username().clone(),
            movie_title: f.movie.title().clone(),
        }
    );
    assert_eq!(actions[0].reason().map(|r| r.value()), Some("advertising"));
    assert!(matches!(
        f.store.recorded_events().as_slice(),
        [domain::events::DomainEvent::ReviewDeleted { user_id, .. }, ..] if user_id == f.author.id()
    ));
}

#[tokio::test]
async fn an_owner_deleting_their_own_review_records_no_moderation_action() {
    let f = admin_removal().await;
    let review = test_review(f.movie.id(), f.admin.id(), 4);
    f.store.save_review(&review, &[]).await.unwrap();

    delete_review::execute(
        &f.deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: f.admin.id().value(),
            reason: Some("ignored".into()),
        },
    )
    .await
    .unwrap();

    assert_eq!(f.store.review_count(), 0);
    assert!(f.store.moderation_actions().is_empty());
}

#[tokio::test]
async fn a_standard_user_still_cannot_remove_someone_elses_review() {
    let f = admin_removal().await;
    let review = test_review(f.movie.id(), f.admin.id(), 4);
    f.store.save_review(&review, &[]).await.unwrap();

    let err = delete_review::execute(
        &f.deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: f.author.id().value(),
            reason: None,
        },
    )
    .await
    .unwrap_err();

    assert!(matches!(err, DomainError::Forbidden(_)), "got {err:?}");
    assert_eq!(f.store.review_count(), 1);
    assert!(f.store.moderation_actions().is_empty());
}

#[tokio::test]
async fn an_admin_cannot_remove_a_federated_review() {
    let f = admin_removal().await;
    let local = test_review(f.movie.id(), f.author.id(), 2);
    let remote = Review::from_persistence(PersistedReview {
        id: ReviewId::generate(),
        movie_id: f.movie.id().clone(),
        user_id: f.author.id().clone(),
        rating: local.rating().clone(),
        comment: None,
        watched_at: *local.watched_at(),
        created_at: *local.created_at(),
        source: ReviewSource::Remote {
            actor_url: "https://remote.example/users/spammer".into(),
        },
        watch_medium: None,
        spoilers: false,
    });
    f.store.save_review(&remote, &[]).await.unwrap();

    let err = delete_review::execute(
        &f.deps,
        DeleteReviewCommand {
            review_id: remote.id().value(),
            requesting_user_id: f.admin.id().value(),
            reason: None,
        },
    )
    .await
    .unwrap_err();

    assert!(matches!(err, DomainError::Forbidden(_)), "got {err:?}");
    assert_eq!(f.store.review_count(), 1);
    assert!(f.store.moderation_actions().is_empty());
}

#[tokio::test]
async fn an_overlong_reason_is_rejected_and_nothing_is_removed() {
    let f = admin_removal().await;
    let review = test_review(f.movie.id(), f.author.id(), 2);
    f.store.save_review(&review, &[]).await.unwrap();

    let err = delete_review::execute(
        &f.deps,
        DeleteReviewCommand {
            review_id: review.id().value(),
            requesting_user_id: f.admin.id().value(),
            reason: Some("x".repeat(501)),
        },
    )
    .await
    .unwrap_err();

    assert!(
        matches!(err, DomainError::ValidationError(_)),
        "got {err:?}"
    );
    assert_eq!(f.store.review_count(), 1);
}
