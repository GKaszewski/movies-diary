use crate::html::templates::{ImportPreviewRow, ImportRowStatus};
use domain::models::AnnotatedRow;
use domain::models::import::RowResult;

/// Column headers for the preview table, one per cell of a valid row.
pub const PREVIEW_HEADERS: [&str; 7] = [
    "Title",
    "Year",
    "Director",
    "Rating",
    "Watched",
    "Comment",
    "Watched via",
];

pub fn annotated_to_preview_row(idx: usize, annotated: &AnnotatedRow) -> ImportPreviewRow {
    match &annotated.result {
        RowResult::Valid(row) => {
            let cells = vec![
                row.title.clone().unwrap_or_default(),
                row.release_year.clone().unwrap_or_default(),
                row.director.clone().unwrap_or_default(),
                row.rating.clone().unwrap_or_default(),
                row.watched_at.clone().unwrap_or_default(),
                row.comment.clone().unwrap_or_default(),
                row.watch_medium.map(|m| m.to_string()).unwrap_or_default(),
            ];
            ImportPreviewRow {
                index: idx,
                status: if annotated.is_duplicate {
                    ImportRowStatus::Duplicate
                } else {
                    ImportRowStatus::Valid
                },
                cells,
            }
        }
        RowResult::Invalid { errors, raw } => ImportPreviewRow {
            index: idx,
            status: ImportRowStatus::Invalid(errors.join("; ")),
            // Unmappable, so show what was uploaded in a single spanning cell.
            cells: vec![
                raw.iter()
                    .map(|(c, v)| format!("{c}: {v}"))
                    .collect::<Vec<_>>()
                    .join(", "),
            ],
        },
    }
}
