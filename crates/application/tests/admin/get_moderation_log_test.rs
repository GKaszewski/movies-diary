use std::sync::Arc;

use application::admin::{
    block_domain,
    commands::BlockDomainCommand,
    deps::{DomainBlocklistDeps, GetModerationLogDeps},
    get_moderation_log,
    queries::GetModerationLogQuery,
};
use domain::{errors::DomainError, models::ModerationActionKind};

use crate::fixture::{Instance, instance};

fn deps(i: &Instance) -> GetModerationLogDeps {
    GetModerationLogDeps {
        user: Arc::clone(&i.store) as _,
        moderation_log: Arc::clone(&i.store) as _,
    }
}

async fn block(i: &Instance, domain: &str) {
    block_domain::execute(
        &DomainBlocklistDeps {
            user: Arc::clone(&i.store) as _,
            blocklist: Arc::clone(&i.store) as _,
        },
        BlockDomainCommand {
            admin_id: i.admin.id().value(),
            domain: domain.into(),
            reason: None,
        },
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn an_admin_reads_the_log_newest_first() {
    let i = instance().await;
    block(&i, "first.example").await;
    block(&i, "second.example").await;

    let page = get_moderation_log::execute(
        &deps(&i),
        GetModerationLogQuery {
            admin_id: i.admin.id().value(),
            limit: Some(10),
            offset: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(page.total_count, 2);
    let domains: Vec<_> = page
        .items
        .iter()
        .map(|a| match a.kind() {
            ModerationActionKind::DomainBlocked { domain } => domain.value().to_string(),
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(domains, vec!["second.example", "first.example"]);
}

#[tokio::test]
async fn a_standard_user_cannot_read_the_log() {
    let i = instance().await;

    let err = get_moderation_log::execute(
        &deps(&i),
        GetModerationLogQuery {
            admin_id: i.member.id().value(),
            limit: None,
            offset: None,
        },
    )
    .await
    .unwrap_err();

    assert!(matches!(err, DomainError::Forbidden(_)), "got {err:?}");
}
