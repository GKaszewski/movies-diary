mod support;

use axum::{
    body::Body,
    http::{Method, Request, header},
};
use support::{PASSWORD, Session, json_request, send};

async fn promote(pool: &sqlx::SqlitePool, user_id: &str) {
    sqlx::query("UPDATE users SET role = 'admin' WHERE id = ?")
        .bind(user_id)
        .execute(pool)
        .await
        .unwrap();
}

fn authed(method: Method, uri: &str, token: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap()
}

/// An admin (`root`) and a spammer who has posted one Review; returns the Review's id.
async fn spammed_instance() -> (axum::Router, Session, Session, String) {
    let (router, pool) = support::server().await;
    let admin = support::register(&router, "root", "root@example.com").await;
    promote(&pool, &admin.user_id).await;
    let spammer = support::register(&router, "spammer", "spammer@example.com").await;
    let (status, _, body) = send(
        &router,
        json_request(
            Method::POST,
            "/api/v1/reviews",
            Some(&spammer.token),
            serde_json::json!({
                "manual_title": "3D XPoint Technology",
                "manual_release_year": 2024,
                "rating": 2,
                "comment": "Market Size, Share and Research Report",
                "watched_at": "2026-11-01",
            }),
        ),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let review_id: String = sqlx::query_scalar("SELECT id FROM reviews WHERE user_id = ?")
        .bind(&spammer.user_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    (router, admin, spammer, review_id)
}

async fn moderation_log(router: &axum::Router, token: &str) -> serde_json::Value {
    let (status, _, body) = send(
        router,
        authed(Method::GET, "/api/v1/admin/moderation-log", token),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

#[tokio::test]
async fn an_admin_removes_a_spam_review_and_the_log_says_why() {
    let (router, admin, _spammer, review_id) = spammed_instance().await;

    let (status, _, body) = send(
        &router,
        authed(
            Method::DELETE,
            &format!("/api/v1/reviews/{review_id}?reason=advertising"),
            &admin.token,
        ),
    )
    .await;
    assert_eq!(status, 204, "{body}");

    let log = moderation_log(&router, &admin.token).await;
    assert_eq!(log["total_count"], 1);
    let entry = &log["items"][0];
    assert_eq!(entry["action"], "review_removed");
    assert_eq!(entry["admin_username"], "root");
    assert_eq!(entry["target_username"], "spammer");
    assert_eq!(entry["target_movie_title"], "3D XPoint Technology");
    assert_eq!(entry["reason"], "advertising");
}

#[tokio::test]
async fn a_standard_user_can_neither_remove_others_reviews_nor_read_admin_data() {
    let (router, admin, spammer, _review_id) = spammed_instance().await;
    let (status, _, _) = send(
        &router,
        json_request(
            Method::POST,
            "/api/v1/reviews",
            Some(&admin.token),
            serde_json::json!({
                "manual_title": "Notting Hill",
                "manual_release_year": 1999,
                "rating": 4,
                "watched_at": "2026-10-01",
            }),
        ),
    )
    .await;
    assert_eq!(status, 201);

    for uri in ["/api/v1/admin/users", "/api/v1/admin/moderation-log"] {
        let (status, _, body) = send(&router, authed(Method::GET, uri, &spammer.token)).await;
        assert_eq!(status, 403, "{uri}: {body}");
    }
    let log = moderation_log(&router, &admin.token).await;
    assert_eq!(log["total_count"], 0);
}

#[tokio::test]
async fn an_admin_account_deletion_with_a_reason_is_logged() {
    let (router, admin, spammer, _review_id) = spammed_instance().await;

    let (status, _, body) = send(
        &router,
        json_request(
            Method::DELETE,
            &format!("/api/v1/users/{}", spammer.user_id),
            Some(&admin.token),
            serde_json::json!({ "password": PASSWORD, "reason": "spam account" }),
        ),
    )
    .await;
    assert_eq!(status, 204, "{body}");

    let log = moderation_log(&router, &admin.token).await;
    let entry = &log["items"][0];
    assert_eq!(entry["action"], "account_deleted");
    assert_eq!(entry["target_username"], "spammer");
    assert_eq!(entry["reason"], "spam account");
}

#[tokio::test]
async fn the_admin_user_list_shows_emails_and_can_be_searched() {
    let (router, admin, spammer, _review_id) = spammed_instance().await;

    let (status, _, body) = send(
        &router,
        authed(Method::GET, "/api/v1/admin/users?search=spam", &admin.token),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let page: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(page["total_count"], 1);
    let user = &page["items"][0];
    assert_eq!(user["id"], spammer.user_id);
    assert_eq!(user["email"], "spammer@example.com");
    assert_eq!(user["role"], "standard");
    assert_eq!(user["review_count"], 1);
}

#[cfg(feature = "federation")]
#[tokio::test]
async fn domain_blocks_and_unblocks_are_logged() {
    let (router, admin, _spammer, _review_id) = spammed_instance().await;

    let (status, _, body) = send(
        &router,
        json_request(
            Method::POST,
            "/api/v1/admin/blocked-domains",
            Some(&admin.token),
            serde_json::json!({ "domain": "Spam.Example", "reason": "spam wave" }),
        ),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let (status, _, body) = send(
        &router,
        authed(
            Method::DELETE,
            "/api/v1/admin/blocked-domains/spam.example?reason=mistake",
            &admin.token,
        ),
    )
    .await;
    assert_eq!(status, 204, "{body}");

    let log = moderation_log(&router, &admin.token).await;
    assert_eq!(log["items"][0]["action"], "domain_unblocked");
    assert_eq!(log["items"][0]["reason"], "mistake");
    assert_eq!(log["items"][1]["action"], "domain_blocked");
    assert_eq!(log["items"][1]["target_domain"], "spam.example");
}

#[cfg(feature = "federation")]
#[tokio::test]
async fn a_malformed_domain_is_a_bad_request() {
    let (router, admin, _spammer, _review_id) = spammed_instance().await;

    let (status, _, body) = send(
        &router,
        json_request(
            Method::POST,
            "/api/v1/admin/blocked-domains",
            Some(&admin.token),
            serde_json::json!({ "domain": "https://spam.example/users" }),
        ),
    )
    .await;
    assert_eq!(status, 400, "{body}");
}
