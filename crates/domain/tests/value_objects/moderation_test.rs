use domain::{
    errors::DomainError,
    value_objects::{ModerationReason, RemoteDomain},
};

#[test]
fn a_blank_reason_is_no_reason() {
    assert_eq!(ModerationReason::new(None).unwrap(), None);
    assert_eq!(ModerationReason::new(Some("   ".into())).unwrap(), None);
}

#[test]
fn a_reason_is_trimmed() {
    let reason = ModerationReason::new(Some("  spam  ".into()))
        .unwrap()
        .unwrap();
    assert_eq!(reason.value(), "spam");
}

#[test]
fn a_reason_longer_than_500_characters_is_rejected() {
    assert!(
        ModerationReason::new(Some("ł".repeat(500)))
            .unwrap()
            .is_some()
    );
    assert!(matches!(
        ModerationReason::new(Some("x".repeat(501))),
        Err(DomainError::ValidationError(_))
    ));
}

#[test]
fn a_remote_domain_is_trimmed_and_lowercased() {
    let domain = RemoteDomain::new("  Mastodon.Social ".into()).unwrap();
    assert_eq!(domain.value(), "mastodon.social");
}

#[test]
fn a_remote_domain_may_carry_a_port() {
    assert_eq!(
        RemoteDomain::new("localhost:8080".into()).unwrap().value(),
        "localhost:8080"
    );
}

#[test]
fn urls_and_blanks_are_not_remote_domains() {
    for raw in [
        "",
        "   ",
        "https://spam.example",
        "spam.example/users",
        "spam example",
    ] {
        assert!(
            matches!(
                RemoteDomain::new(raw.into()),
                Err(DomainError::ValidationError(_))
            ),
            "{raw:?} should be rejected"
        );
    }
}
