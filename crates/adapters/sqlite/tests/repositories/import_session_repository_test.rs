use domain::{
    models::{
        AnnotatedRow, DomainField, FieldMapping, ImportRow, ImportSession, Transform,
        import::RowResult,
    },
    ports::ImportSessionRepository,
    value_objects::{UserId, WatchMedium},
};
use sqlite::SqliteImportSessionRepository;
use sqlx::SqlitePool;

#[tokio::test]
async fn watch_medium_survives_a_stored_session() {
    let pool = SqlitePool::connect(":memory:").await.unwrap();
    sqlite::migrate(&pool).await.unwrap();
    let user = UserId::generate();
    sqlx::query("INSERT INTO users (id, email, username, password_hash, created_at) VALUES (?, 'a@example.com', 'a', 'hash', '2024-01-01 00:00:00')")
        .bind(user.value().to_string())
        .execute(&pool)
        .await
        .unwrap();
    let repo = SqliteImportSessionRepository::new(pool);

    let mut session = ImportSession::new(user.clone());
    repo.create(&session).await.unwrap();
    session.field_mappings = Some(vec![FieldMapping {
        source_column: "watch_medium".into(),
        domain_field: DomainField::WatchMedium,
        transform: Transform::Identity,
    }]);
    session.row_results = Some(vec![AnnotatedRow {
        result: RowResult::Valid(ImportRow {
            title: Some("Heat".into()),
            watch_medium: Some(WatchMedium::MediaServer),
            ..Default::default()
        }),
        is_duplicate: false,
    }]);
    repo.update(&session).await.unwrap();

    let stored = repo.get(&session.id, &user).await.unwrap().unwrap();
    assert_eq!(
        stored.field_mappings.unwrap()[0].domain_field,
        DomainField::WatchMedium
    );
    match &stored.row_results.unwrap()[0].result {
        RowResult::Valid(row) => assert_eq!(row.watch_medium, Some(WatchMedium::MediaServer)),
        other => panic!("expected valid row, got {other:?}"),
    }
}
