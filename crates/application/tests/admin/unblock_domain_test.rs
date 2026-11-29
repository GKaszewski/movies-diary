use std::sync::Arc;

use application::admin::{
    block_domain,
    commands::{BlockDomainCommand, UnblockDomainCommand},
    deps::DomainBlocklistDeps,
    unblock_domain,
};
use domain::{errors::DomainError, models::ModerationActionKind, ports::InstanceBlocklistPort};

use crate::fixture::{Instance, instance};

fn deps(i: &Instance) -> DomainBlocklistDeps {
    DomainBlocklistDeps {
        user: Arc::clone(&i.store) as _,
        blocklist: Arc::clone(&i.store) as _,
    }
}

async fn blocked(i: &Instance) {
    block_domain::execute(
        &deps(i),
        BlockDomainCommand {
            admin_id: i.admin.id().value(),
            domain: "spam.example".into(),
            reason: None,
        },
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn an_admin_unblocks_a_domain_and_the_unblock_is_logged() {
    let i = instance().await;
    blocked(&i).await;

    unblock_domain::execute(
        &deps(&i),
        UnblockDomainCommand {
            admin_id: i.admin.id().value(),
            domain: "spam.example".into(),
            reason: Some("blocked by mistake".into()),
        },
    )
    .await
    .unwrap();

    assert!(i.store.get_blocked_domains().await.unwrap().is_empty());
    let actions = i.store.moderation_actions();
    assert_eq!(actions.len(), 2);
    assert!(matches!(
        actions[1].kind(),
        ModerationActionKind::DomainUnblocked { domain } if domain.value() == "spam.example"
    ));
    assert_eq!(
        actions[1].reason().map(|r| r.value()),
        Some("blocked by mistake")
    );
}

#[tokio::test]
async fn a_standard_user_cannot_unblock_a_domain() {
    let i = instance().await;
    blocked(&i).await;

    let err = unblock_domain::execute(
        &deps(&i),
        UnblockDomainCommand {
            admin_id: i.member.id().value(),
            domain: "spam.example".into(),
            reason: None,
        },
    )
    .await
    .unwrap_err();

    assert!(matches!(err, DomainError::Forbidden(_)), "got {err:?}");
    assert_eq!(i.store.get_blocked_domains().await.unwrap().len(), 1);
}
