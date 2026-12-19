use domain::{
    errors::DomainError,
    models::{
        DiaryEntry, DiaryPageQuery, ReviewSortBy,
        collections::{PageParams, Paginated},
    },
    value_objects::{MovieId, UserId},
};

use crate::diary::deps::GetDiaryDeps;
use crate::diary::queries::GetDiaryQuery;

pub async fn execute(
    deps: &GetDiaryDeps,
    query: GetDiaryQuery,
) -> Result<Paginated<DiaryEntry>, DomainError> {
    let page = PageParams::new(query.limit, query.offset)?;
    let movie_id = query.movie_id.map(MovieId::from_uuid);
    let user_id = query.user_id.map(UserId::from_uuid);

    let filter = DiaryPageQuery {
        sort_by: query.sort_by.unwrap_or(ReviewSortBy::Descending),
        page,
        movie_id,
        user_id: user_id.clone(),
        search: None,
        include_remote: user_id.is_some(),
        filter: query.filter,
    };

    deps.diary.query_diary(&filter).await
}
