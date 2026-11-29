use domain::{
    events::DomainEvent,
    models::{ModerationAction, ModerationActionKind, User, UserRole, collections::PageParams},
    ports::{
        AccountPurger, AdminUserQuery, ModerationLogQuery, MovieCommand, ReviewRepository,
        UserRepository,
    },
    testing::{test_movie, test_review, test_user},
    value_objects::{
        Email, InstanceIdentity, ModerationReason, PasswordHash, RemoteDomain, UserId, Username,
    },
};
use sqlite::{
    SqliteAccountPurger, SqliteAdminUserQuery, SqliteModerationLogQuery, SqliteMovieRepository,
    SqliteReviewRepository, SqliteUserRepository,
};
use sqlx::SqlitePool;

use super::outbox_support::{count, fail_event_inserts, migrated_pool};

fn admin_user(name: &str) -> User {
    User::new(
        Email::new(format!("{name}@example.com")).unwrap(),
        Username::new(name.into()).unwrap(),
        PasswordHash::new("hashed-password".into()).unwrap(),
        UserRole::Admin,
    )
}

fn page() -> PageParams {
    PageParams::new(Some(50), None).unwrap()
}

async fn saved(pool: &SqlitePool, user: User) -> User {
    SqliteUserRepository::new(pool.clone())
        .save(&user)
        .await
        .unwrap();
    user
}

async fn log(pool: &SqlitePool) -> Vec<ModerationAction> {
    SqliteModerationLogQuery::new(pool.clone())
        .list_moderation_actions(&page())
        .await
        .unwrap()
        .items
}

fn account_deleted(admin: &User, target: &User, reason: Option<&str>) -> ModerationAction {
    ModerationAction::taken_by(
        admin,
        ModerationActionKind::AccountDeleted {
            username: target.username().clone(),
        },
        ModerationReason::new(reason.map(str::to_string)).unwrap(),
    )
    .unwrap()
}

#[tokio::test]
async fn an_admin_review_removal_is_logged_in_the_same_commit() {
    let pool = migrated_pool().await;
    let admin = saved(&pool, admin_user("root")).await;
    let author = saved(&pool, test_user("spammer")).await;
    let movie = test_movie("3D XPoint Technology");
    SqliteMovieRepository::new(pool.clone())
        .upsert_movie(&movie, &[])
        .await
        .unwrap();
    let review = test_review(movie.id(), author.id(), 2);
    let reviews = SqliteReviewRepository::new(pool.clone());
    reviews.save_review(&review, &[]).await.unwrap();
    let removal = ModerationAction::taken_by(
        &admin,
        ModerationActionKind::ReviewRemoved {
            author: author.username().clone(),
            movie_title: movie.title().clone(),
        },
        ModerationReason::new(Some("advertising".into())).unwrap(),
    )
    .unwrap();

    reviews
        .delete_review_and_orphaned_movie(review.id(), movie.id(), &[], &[], Some(&removal))
        .await
        .unwrap();

    let entries = log(&pool).await;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].id(), removal.id());
    assert_eq!(entries[0].admin_id(), admin.id());
    assert_eq!(entries[0].admin_username().value(), "root");
    assert_eq!(entries[0].kind(), removal.kind());
    assert_eq!(entries[0].reason().map(|r| r.value()), Some("advertising"));
}

#[tokio::test]
async fn a_rolled_back_review_removal_leaves_no_log_entry() {
    let pool = migrated_pool().await;
    let admin = saved(&pool, admin_user("root")).await;
    let author = saved(&pool, test_user("spammer")).await;
    let movie = test_movie("Heat");
    SqliteMovieRepository::new(pool.clone())
        .upsert_movie(&movie, &[])
        .await
        .unwrap();
    let review = test_review(movie.id(), author.id(), 2);
    let reviews = SqliteReviewRepository::new(pool.clone());
    reviews.save_review(&review, &[]).await.unwrap();
    fail_event_inserts(&pool).await;
    let removal = ModerationAction::taken_by(
        &admin,
        ModerationActionKind::ReviewRemoved {
            author: author.username().clone(),
            movie_title: movie.title().clone(),
        },
        None,
    )
    .unwrap();

    let result = reviews
        .delete_review_and_orphaned_movie(
            review.id(),
            movie.id(),
            &[DomainEvent::ReviewDeleted {
                review_id: review.id().clone(),
                user_id: author.id().clone(),
            }],
            &[],
            Some(&removal),
        )
        .await;

    assert!(result.is_err());
    assert_eq!(count(&pool, "reviews").await, 1);
    assert_eq!(count(&pool, "moderation_log").await, 0);
}

#[tokio::test]
async fn an_admin_account_deletion_is_logged_and_a_refused_one_is_not() {
    let pool = migrated_pool().await;
    let admin = saved(&pool, admin_user("root")).await;
    let bob = saved(&pool, test_user("bob")).await;
    let users = SqliteUserRepository::new(pool.clone());

    users
        .mark_deleted(bob.id(), &[], Some(&account_deleted(&admin, &bob, None)))
        .await
        .unwrap();
    let refused = users
        .mark_deleted(
            admin.id(),
            &[],
            Some(&account_deleted(&admin, &admin, None)),
        )
        .await;

    assert!(refused.is_err(), "the last admin cannot be deleted");
    let entries = log(&pool).await;
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0].kind(),
        account_deleted(&admin, &bob, None).kind()
    );
}

#[tokio::test]
async fn log_entries_survive_the_purge_of_both_the_admin_and_the_target() {
    let pool = migrated_pool().await;
    let first = saved(&pool, admin_user("root")).await;
    let second = saved(&pool, admin_user("root2")).await;
    let bob = saved(&pool, test_user("bob")).await;
    let users = SqliteUserRepository::new(pool.clone());
    let purger =
        SqliteAccountPurger::new(pool.clone(), InstanceIdentity::new("https://md.example"));
    users
        .mark_deleted(
            bob.id(),
            &[],
            Some(&account_deleted(&first, &bob, Some("spam"))),
        )
        .await
        .unwrap();
    users
        .mark_deleted(
            first.id(),
            &[],
            Some(&account_deleted(&second, &first, None)),
        )
        .await
        .unwrap();

    purger.purge(bob.id()).await.unwrap();
    purger.purge(first.id()).await.unwrap();

    let entries = log(&pool).await;
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().any(|e| e.admin_username().value() == "root"));
}

#[tokio::test]
async fn the_log_is_paginated_newest_first() {
    let pool = migrated_pool().await;
    let admin = saved(&pool, admin_user("root")).await;
    let reviews = SqliteReviewRepository::new(pool.clone());
    for domain in ["one.example", "two.example", "three.example"] {
        let movie = test_movie(domain);
        SqliteMovieRepository::new(pool.clone())
            .upsert_movie(&movie, &[])
            .await
            .unwrap();
        let review = test_review(movie.id(), admin.id(), 3);
        reviews.save_review(&review, &[]).await.unwrap();
        let entry = ModerationAction::taken_by(
            &admin,
            ModerationActionKind::DomainBlocked {
                domain: RemoteDomain::new(domain.into()).unwrap(),
            },
            None,
        )
        .unwrap();
        reviews
            .delete_review_and_orphaned_movie(review.id(), movie.id(), &[], &[], Some(&entry))
            .await
            .unwrap();
    }

    let second_page = SqliteModerationLogQuery::new(pool.clone())
        .list_moderation_actions(&PageParams::new(Some(2), Some(1)).unwrap())
        .await
        .unwrap();

    assert_eq!(second_page.total_count, 3);
    let domains: Vec<_> = second_page
        .items
        .iter()
        .map(|e| match e.kind() {
            ModerationActionKind::DomainBlocked { domain } => domain.value().to_string(),
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(domains, vec!["two.example", "one.example"]);
}

#[tokio::test]
async fn admin_user_list_skips_deleted_accounts_and_the_service_actor() {
    let pool = migrated_pool().await;
    let admin = saved(&pool, admin_user("root")).await;
    let spammer = saved(&pool, test_user("spammer")).await;
    let gone = saved(&pool, test_user("gone")).await;
    let movie = test_movie("Heat");
    SqliteMovieRepository::new(pool.clone())
        .upsert_movie(&movie, &[])
        .await
        .unwrap();
    SqliteReviewRepository::new(pool.clone())
        .save_review(&test_review(movie.id(), spammer.id(), 1), &[])
        .await
        .unwrap();
    SqliteUserRepository::new(pool.clone())
        .mark_deleted(gone.id(), &[], None)
        .await
        .unwrap();
    let query = SqliteAdminUserQuery::new(pool.clone());

    let everyone = query.list_users_for_admin(None, &page()).await.unwrap();
    let searched = query
        .list_users_for_admin(Some("spam"), &page())
        .await
        .unwrap();

    let mut names: Vec<_> = everyone.items.iter().map(|u| u.username.value()).collect();
    names.sort();
    assert_eq!(names, vec!["root", "spammer"]);
    assert_eq!(everyone.total_count, 2);
    assert!(
        everyone
            .items
            .iter()
            .all(|u| u.user_id != UserId::service_actor())
    );
    assert_eq!(searched.items.len(), 1);
    assert_eq!(searched.items[0].user_id, *spammer.id());
    assert_eq!(searched.items[0].email.value(), "spammer@example.com");
    assert_eq!(searched.items[0].review_count, 1);
    let _ = admin;
}
