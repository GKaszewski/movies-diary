use std::sync::Arc;

use application::admin::{deps::ListUsersDeps, list_users, queries::ListUsersQuery};
use domain::{errors::DomainError, models::UserRole};

use crate::fixture::{Instance, instance, user};

fn deps(i: &Instance) -> ListUsersDeps {
    ListUsersDeps {
        user: Arc::clone(&i.store) as _,
        admin_users: Arc::clone(&i.store) as _,
    }
}

fn query(admin_id: uuid::Uuid, search: Option<&str>) -> ListUsersQuery {
    ListUsersQuery {
        admin_id,
        search: search.map(str::to_string),
        limit: Some(50),
        offset: None,
    }
}

#[tokio::test]
async fn an_admin_lists_accounts_with_their_emails() {
    let i = instance().await;

    let page = list_users::execute(&deps(&i), query(i.admin.id().value(), None))
        .await
        .unwrap();

    assert_eq!(page.total_count, 2);
    let member = page
        .items
        .iter()
        .find(|u| u.user_id == *i.member.id())
        .unwrap();
    assert_eq!(member.email.value(), "member@example.com");
}

#[tokio::test]
async fn the_list_can_be_searched_by_username() {
    let i = instance().await;
    user(&i.store, "spammer", UserRole::Standard).await;

    let page = list_users::execute(&deps(&i), query(i.admin.id().value(), Some("  SPAM ")))
        .await
        .unwrap();

    let names: Vec<_> = page.items.iter().map(|u| u.username.value()).collect();
    assert_eq!(names, vec!["spammer"]);
}

#[tokio::test]
async fn a_standard_user_cannot_list_accounts() {
    let i = instance().await;

    let err = list_users::execute(&deps(&i), query(i.member.id().value(), None))
        .await
        .unwrap_err();

    assert!(matches!(err, DomainError::Forbidden(_)), "got {err:?}");
}
