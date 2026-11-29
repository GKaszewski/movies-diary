use std::str::FromStr;

use domain::{
    models::{ModerationAction, ModerationActionKind, User, UserRole},
    ports::InstanceBlocklistPort,
    value_objects::{Email, ModerationReason, PasswordHash, RemoteDomain, Username},
};
use k_ap::DomainBlocklist;
use sqlite_federation::SqliteFederationRepository;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

async fn migrated_pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(SqliteConnectOptions::from_str("sqlite::memory:").unwrap())
        .await
        .unwrap();
    sqlite::migrate(&pool).await.unwrap();
    pool
}

fn admin() -> User {
    User::new(
        Email::new("root@example.com".into()).unwrap(),
        Username::new("root".into()).unwrap(),
        PasswordHash::new("hashed-password".into()).unwrap(),
        UserRole::Admin,
    )
}

fn spam_domain() -> RemoteDomain {
    RemoteDomain::new("spam.example".into()).unwrap()
}

async fn log_count(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM moderation_log")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn blocking_and_unblocking_are_logged_with_the_change() {
    let pool = migrated_pool().await;
    let repo = SqliteFederationRepository::new(pool.clone());
    let reason = ModerationReason::new(Some("spam wave".into())).unwrap();
    let blocked = ModerationAction::taken_by(
        &admin(),
        ModerationActionKind::DomainBlocked {
            domain: spam_domain(),
        },
        reason.clone(),
    )
    .unwrap();

    InstanceBlocklistPort::add_blocked_domain(&repo, &spam_domain(), reason.as_ref(), &blocked)
        .await
        .unwrap();

    assert!(repo.is_domain_blocked("spam.example").await.unwrap());
    let listed = InstanceBlocklistPort::get_blocked_domains(&repo)
        .await
        .unwrap();
    assert_eq!(listed[0].reason.as_deref(), Some("spam wave"));
    assert_eq!(log_count(&pool).await, 1);

    let unblocked = ModerationAction::taken_by(
        &admin(),
        ModerationActionKind::DomainUnblocked {
            domain: spam_domain(),
        },
        None,
    )
    .unwrap();
    InstanceBlocklistPort::remove_blocked_domain(&repo, &spam_domain(), &unblocked)
        .await
        .unwrap();

    assert!(!repo.is_domain_blocked("spam.example").await.unwrap());
    assert_eq!(log_count(&pool).await, 2);
}

#[tokio::test]
async fn a_failed_log_write_rolls_the_block_back() {
    let pool = migrated_pool().await;
    let repo = SqliteFederationRepository::new(pool.clone());
    let blocked = ModerationAction::taken_by(
        &admin(),
        ModerationActionKind::DomainBlocked {
            domain: spam_domain(),
        },
        None,
    )
    .unwrap();
    sqlx::query(
        "CREATE TRIGGER refuse_log BEFORE INSERT ON moderation_log
         BEGIN SELECT RAISE(ABORT, 'refused'); END",
    )
    .execute(&pool)
    .await
    .unwrap();

    let result =
        InstanceBlocklistPort::add_blocked_domain(&repo, &spam_domain(), None, &blocked).await;

    assert!(result.is_err());
    assert!(!repo.is_domain_blocked("spam.example").await.unwrap());
}
