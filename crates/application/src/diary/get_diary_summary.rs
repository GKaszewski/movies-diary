use domain::{
    errors::DomainError, models::DiarySummary, services::diary_summary, value_objects::UserId,
};

use crate::diary::deps::GetDiarySummaryDeps;
use crate::diary::queries::GetDiarySummaryQuery;

/// The Diary Summary of the caller's own diary (ADR-0018).
pub async fn execute(
    deps: &GetDiarySummaryDeps,
    query: GetDiarySummaryQuery,
) -> Result<DiarySummary, DomainError> {
    let user_id = UserId::from_uuid(query.user_id);
    let filter = query.filter;
    let comparison_filter = filter.period.comparison().map(|p| filter.with_period(p));

    let (rows, previous) = match &comparison_filter {
        Some(cf) => {
            let (rows, prev) = tokio::try_join!(
                deps.diary.summary_rows(&user_id, &filter),
                deps.diary.summary_rows(&user_id, cf)
            )?;
            (rows, Some((cf.period, prev)))
        }
        None => (deps.diary.summary_rows(&user_id, &filter).await?, None),
    };

    Ok(diary_summary::summarize(
        &filter,
        &rows,
        previous.as_ref().map(|(p, r)| (*p, r.as_slice())),
    ))
}
