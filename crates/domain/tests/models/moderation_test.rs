use domain::{
    errors::DomainError,
    models::{ModerationAction, ModerationActionKind, UserRole},
    testing::test_user_with_role,
    value_objects::{ModerationReason, RemoteDomain, UserId},
};

fn domain_blocked() -> ModerationActionKind {
    ModerationActionKind::DomainBlocked {
        domain: RemoteDomain::new("spam.example".into()).unwrap(),
    }
}

#[test]
fn an_admin_takes_a_moderation_action_in_their_own_name() {
    let admin = test_user_with_role(UserId::generate(), UserRole::Admin);
    let reason = ModerationReason::new(Some("spam".into())).unwrap();

    let action = ModerationAction::taken_by(&admin, domain_blocked(), reason.clone()).unwrap();

    assert_eq!(action.admin_id(), admin.id());
    assert_eq!(action.admin_username(), admin.username());
    assert_eq!(action.kind(), &domain_blocked());
    assert_eq!(action.reason(), reason.as_ref());
}

#[test]
fn a_standard_user_cannot_take_a_moderation_action() {
    let member = test_user_with_role(UserId::generate(), UserRole::Standard);

    let result = ModerationAction::taken_by(&member, domain_blocked(), None);

    assert!(matches!(result, Err(DomainError::Forbidden(_))));
}

#[test]
fn each_kind_has_a_stable_name() {
    assert_eq!(domain_blocked().as_str(), "domain_blocked");
    assert_eq!(
        ModerationActionKind::DomainUnblocked {
            domain: RemoteDomain::new("spam.example".into()).unwrap()
        }
        .as_str(),
        "domain_unblocked"
    );
}
