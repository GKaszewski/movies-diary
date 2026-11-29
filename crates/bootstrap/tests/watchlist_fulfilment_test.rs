mod support;

use axum::http::Method;
use support::{json_request, send};

fn notting_hill_review() -> serde_json::Value {
    serde_json::json!({
        "manual_title": "Notting Hill",
        "manual_release_year": 1999,
        "rating": 4,
        "watched_at": "2026-11-29",
    })
}

#[tokio::test]
async fn logging_a_watchlisted_movie_reports_a_watchlist_fulfilment() {
    let (router, _pool) = support::server().await;
    let alice = support::register(&router, "alice", "alice@example.com").await;
    let (status, _, body) = send(
        &router,
        json_request(
            Method::POST,
            "/api/v1/watchlist",
            Some(&alice.token),
            serde_json::json!({ "manual_title": "Notting Hill", "manual_release_year": 1999 }),
        ),
    )
    .await;
    assert!(
        status == 200 || status == 201,
        "add to watchlist: {status} {body}"
    );

    let (status, _, body) = send(
        &router,
        json_request(
            Method::POST,
            "/api/v1/reviews",
            Some(&alice.token),
            notting_hill_review(),
        ),
    )
    .await;

    assert_eq!(status, 201, "{body}");
    let logged: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(logged["watchlist_fulfilled"], true);
    assert!(logged["review_id"].is_string());
}

#[tokio::test]
async fn logging_an_unlisted_movie_reports_no_fulfilment() {
    let (router, _pool) = support::server().await;
    let alice = support::register(&router, "alice", "alice@example.com").await;

    let (status, _, body) = send(
        &router,
        json_request(
            Method::POST,
            "/api/v1/reviews",
            Some(&alice.token),
            notting_hill_review(),
        ),
    )
    .await;

    assert_eq!(status, 201, "{body}");
    let logged: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(logged["watchlist_fulfilled"], false);
}
