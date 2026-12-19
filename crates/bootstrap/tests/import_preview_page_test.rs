//! The server-rendered import preview must label each cell with the field it
//! shows, whatever order the uploaded file's columns are in.

mod support;

use axum::body::Body;
use axum::http::{Method, Request, header};

const BOUNDARY: &str = "previewboundary";

fn upload(token: &str, csv: &str) -> Request<Body> {
    let body = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"format\"\r\n\r\ncsv\r\n\
         --{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"d.csv\"\r\n\
         Content-Type: text/csv\r\n\r\n{csv}\r\n--{BOUNDARY}--\r\n"
    );
    Request::builder()
        .method(Method::POST)
        .uri("/api/v1/import/sessions")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(body))
        .unwrap()
}

/// Text of every `<th>` / `<td>` in the first table row matching `selector`.
fn cells(html: &str, tag: &str, row: usize) -> Vec<String> {
    let rows: Vec<&str> = html.split("<tr").skip(1).collect();
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    rows[row]
        .split(&open)
        .skip(1)
        .map(|c| {
            let inner = &c[c.find('>').unwrap() + 1..c.find(&close).unwrap()];
            inner.split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .collect()
}

#[tokio::test]
async fn preview_headers_name_the_fields_each_cell_shows() {
    let (router, _pool) = support::server().await;
    let user = support::register(&router, "previewer", "previewer@example.com").await;
    // Columns deliberately not in the preview's field order, plus an unmapped one.
    let csv = "watched,medium,notes,stars,name\n\
               2026-03-01,cinema,ignored,4,Heat\n\
               2026-03-02,vhs,ignored,5,Alien";
    let (status, _, body) = support::send(&router, upload(&user.token, csv)).await;
    assert_eq!(status, 200, "{body}");
    let sid = serde_json::from_str::<serde_json::Value>(&body).unwrap()["session_id"]
        .as_str()
        .unwrap()
        .to_string();
    let mapping = serde_json::json!({ "mappings": [
        { "source_column": "name", "domain_field": "title" },
        { "source_column": "stars", "domain_field": "rating" },
        { "source_column": "watched", "domain_field": "watched_at" },
        { "source_column": "medium", "domain_field": "watch_medium" },
    ]});
    let (status, _, body) = support::send(
        &router,
        support::json_request(
            Method::PUT,
            &format!("/api/v1/import/sessions/{sid}/mapping"),
            Some(&user.token),
            mapping,
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    let (status, _, html) = support::send(
        &router,
        support::get(&format!("/import/{sid}/preview"), Some(&user.cookie)),
    )
    .await;
    assert_eq!(status, 200, "{html}");

    let headers = cells(&html, "th", 0);
    let heat = cells(&html, "td", 1);
    let at = |name: &str| {
        headers
            .iter()
            .position(|h| h == name)
            .unwrap_or_else(|| panic!("no {name:?} header in {headers:?}"))
    };
    assert_eq!(heat.len(), headers.len(), "{headers:?} vs {heat:?}");
    assert_eq!(heat[at("Title")], "Heat");
    assert_eq!(heat[at("Rating")], "4");
    assert_eq!(heat[at("Watched")], "2026-03-01");
    assert_eq!(heat[at("Watched via")], "cinema");

    // The invalid row still fills the table width and names the bad value.
    let alien = cells(&html, "td", 2);
    assert!(alien.iter().any(|c| c.contains("Alien")), "{alien:?}");
    assert!(alien.last().unwrap().contains("vhs"), "{alien:?}");
}
