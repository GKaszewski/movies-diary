use std::sync::Arc;

use application::admin::{block_domain, commands::BlockDomainCommand, deps::DomainBlocklistDeps};
use domain::{
    errors::DomainError, models::ModerationActionKind, ports::InstanceBlocklistPort,
    value_objects::RemoteDomain,
};

use crate::fixture::{Instance, instance};

fn deps(i: &Instance) -> DomainBlocklistDeps {
    DomainBlocklistDeps {
        user: Arc::clone(&i.store) as _,
        blocklist: Arc::clone(&i.store) as _,
    }
}

#[tokio::test]
async fn an_admin_blocks_a_domain_and_the_block_is_logged() {
    let i = instance().await;

    block_domain::execute(
        &deps(&i),
        BlockDomainCommand {
            admin_id: i.admin.id().value(),
            domain: "  Spam.Example ".into(),
            reason: Some("spam wave".into()),
        },
    )
    .await
    .unwrap();

    let blocked = i.store.get_blocked_domains().await.unwrap();
    assert_eq!(blocked.len(), 1);
    assert_eq!(blocked[0].domain, "spam.example");
    assert_eq!(blocked[0].reason.as_deref(), Some("spam wave"));
    let actions = i.store.moderation_actions();
    assert_eq!(actions.len(), 1);
    assert_eq!(
        actions[0].kind(),
        &ModerationActionKind::DomainBlocked {
            domain: RemoteDomain::new("spam.example".into()).unwrap(),
        }
    );
    assert_eq!(actions[0].reason().map(|r| r.value()), Some("spam wave"));
}

#[tokio::test]
async fn a_standard_user_cannot_block_a_domain() {
    let i = instance().await;

    let err = block_domain::execute(
        &deps(&i),
        BlockDomainCommand {
            admin_id: i.member.id().value(),
            domain: "spam.example".into(),
            reason: None,
        },
    )
    .await
    .unwrap_err();

    assert!(matches!(err, DomainError::Forbidden(_)), "got {err:?}");
    assert!(i.store.get_blocked_domains().await.unwrap().is_empty());
    assert!(i.store.moderation_actions().is_empty());
}

#[tokio::test]
async fn a_malformed_domain_is_rejected() {
    let i = instance().await;

    let err = block_domain::execute(
        &deps(&i),
        BlockDomainCommand {
            admin_id: i.admin.id().value(),
            domain: "https://spam.example/users".into(),
            reason: None,
        },
    )
    .await
    .unwrap_err();

    assert!(
        matches!(err, DomainError::ValidationError(_)),
        "got {err:?}"
    );
    assert!(i.store.moderation_actions().is_empty());
}
