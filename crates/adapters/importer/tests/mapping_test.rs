use domain::models::{AnnotatedRow, DomainField, FieldMapping, ParsedFile, RowResult, Transform};
use domain::ports::DocumentParser;
use importer::ImporterDocumentParser;

fn apply_mapping(file: &ParsedFile, mappings: &[FieldMapping]) -> Vec<AnnotatedRow> {
    ImporterDocumentParser.apply_mapping(file, mappings)
}

fn sample_file() -> ParsedFile {
    ParsedFile {
        columns: vec!["Name".into(), "Stars".into(), "Date".into()],
        rows: vec![
            vec!["Inception".into(), "10".into(), "2024-01-15".into()],
            vec!["Dune".into(), "8".into(), "2024-02-20".into()],
            vec!["".into(), "3".into(), "2024-03-01".into()],
        ],
    }
}

fn full_mappings() -> Vec<FieldMapping> {
    vec![
        FieldMapping {
            source_column: "Name".into(),
            domain_field: DomainField::Title,
            transform: Transform::Identity,
        },
        FieldMapping {
            source_column: "Stars".into(),
            domain_field: DomainField::Rating,
            transform: Transform::RatingScale(0.5),
        },
        FieldMapping {
            source_column: "Date".into(),
            domain_field: DomainField::WatchedAt,
            transform: Transform::Identity,
        },
    ]
}

#[test]
fn maps_valid_rows() {
    let results = apply_mapping(&sample_file(), &full_mappings());
    assert_eq!(results.len(), 3);
    assert!(matches!(results[0].result, RowResult::Valid(_)));
    assert!(matches!(results[1].result, RowResult::Valid(_)));
    assert!(!results[0].is_duplicate);
}

#[test]
fn applies_rating_scale_transform() {
    let results = apply_mapping(&sample_file(), &full_mappings());
    if let RowResult::Valid(row) = &results[0].result {
        assert_eq!(row.rating.as_deref(), Some("5"));
    } else {
        panic!("expected Valid");
    }
}

#[test]
fn marks_missing_required_fields_invalid() {
    let results = apply_mapping(&sample_file(), &full_mappings());
    assert!(matches!(results[2].result, RowResult::Invalid { .. }));
}

#[test]
fn ignores_unmapped_columns() {
    let mappings = vec![FieldMapping {
        source_column: "Name".into(),
        domain_field: DomainField::Title,
        transform: Transform::Identity,
    }];
    let file = ParsedFile {
        columns: vec!["Name".into(), "Extra".into()],
        rows: vec![vec!["Inception".into(), "ignored".into()]],
    };
    let results = apply_mapping(&file, &mappings);
    assert_eq!(results.len(), 1);
    assert!(matches!(results[0].result, RowResult::Invalid { .. }));
}

#[test]
fn nonexistent_source_column_skipped() {
    let mappings = vec![FieldMapping {
        source_column: "DoesNotExist".into(),
        domain_field: DomainField::Title,
        transform: Transform::Identity,
    }];
    let file = ParsedFile {
        columns: vec!["Name".into()],
        rows: vec![vec!["Inception".into()]],
    };
    let results = apply_mapping(&file, &mappings);
    assert!(matches!(results[0].result, RowResult::Invalid { .. }));
}

#[test]
fn collects_all_errors_not_just_first() {
    let mappings = vec![
        FieldMapping {
            source_column: "Name".into(),
            domain_field: DomainField::Title,
            transform: Transform::Identity,
        },
        FieldMapping {
            source_column: "Stars".into(),
            domain_field: DomainField::Rating,
            transform: Transform::RatingScale(0.5),
        },
    ];
    let file = ParsedFile {
        columns: vec!["Name".into(), "Stars".into()],
        rows: vec![vec!["Inception".into(), "notanumber".into()]],
    };
    let results = apply_mapping(&file, &mappings);
    if let RowResult::Invalid { errors, .. } = &results[0].result {
        assert!(
            errors.iter().any(|e| e.contains("not a number")),
            "expected rating error, got: {:?}",
            errors
        );
        assert!(
            errors.iter().any(|e| e.contains("watched_at")),
            "expected watched_at error, got: {:?}",
            errors
        );
    } else {
        panic!("expected Invalid");
    }
}

#[test]
fn non_numeric_rating_produces_error_in_row() {
    let mappings = vec![
        FieldMapping {
            source_column: "Name".into(),
            domain_field: DomainField::Title,
            transform: Transform::Identity,
        },
        FieldMapping {
            source_column: "Stars".into(),
            domain_field: DomainField::Rating,
            transform: Transform::RatingScale(0.5),
        },
        FieldMapping {
            source_column: "Date".into(),
            domain_field: DomainField::WatchedAt,
            transform: Transform::Identity,
        },
    ];
    let file = ParsedFile {
        columns: vec!["Name".into(), "Stars".into(), "Date".into()],
        rows: vec![vec!["Inception".into(), "five".into(), "2024-01-15".into()]],
    };
    let results = apply_mapping(&file, &mappings);
    assert!(matches!(results[0].result, RowResult::Invalid { .. }));
}

fn medium_file(medium: &str) -> ParsedFile {
    ParsedFile {
        columns: vec![
            "title".into(),
            "rating".into(),
            "watched_at".into(),
            "watch_medium".into(),
        ],
        rows: vec![vec![
            "Heat".into(),
            "4".into(),
            "2026-03-01".into(),
            medium.into(),
        ]],
    }
}

fn medium_mappings() -> Vec<FieldMapping> {
    [
        ("title", DomainField::Title),
        ("rating", DomainField::Rating),
        ("watched_at", DomainField::WatchedAt),
        ("watch_medium", DomainField::WatchMedium),
    ]
    .into_iter()
    .map(|(c, f)| FieldMapping {
        source_column: c.into(),
        domain_field: f,
        transform: Transform::Identity,
    })
    .collect()
}

fn single(rows: Vec<AnnotatedRow>) -> RowResult {
    rows.into_iter().next().unwrap().result
}

#[test]
fn maps_watch_medium_from_its_export_name() {
    match single(apply_mapping(
        &medium_file("media_server"),
        &medium_mappings(),
    )) {
        RowResult::Valid(row) => {
            assert_eq!(
                row.watch_medium,
                Some(domain::value_objects::WatchMedium::MediaServer)
            )
        }
        other => panic!("expected valid row, got {other:?}"),
    }
}

#[test]
fn empty_or_unspecified_watch_medium_stays_unspecified() {
    for value in ["", "unspecified"] {
        match single(apply_mapping(&medium_file(value), &medium_mappings())) {
            RowResult::Valid(row) => assert_eq!(row.watch_medium, None, "{value:?}"),
            other => panic!("expected valid row for {value:?}, got {other:?}"),
        }
    }
}

#[test]
fn unknown_watch_medium_marks_row_invalid() {
    match single(apply_mapping(&medium_file("vhs"), &medium_mappings())) {
        RowResult::Invalid { errors, .. } => {
            assert!(errors.iter().any(|e| e.contains("vhs")), "{errors:?}")
        }
        other => panic!("expected invalid row, got {other:?}"),
    }
}
