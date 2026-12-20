use chrono::{Duration, NaiveDate};
use domain::{
    errors::DomainError,
    models::{DiaryFilter, DiaryPageQuery, PersonRole, ReviewSortBy},
};
use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use rows::DiaryRow;

mod query;
mod rows;

pub struct SqliteDiaryRepository {
    pool: SqlitePool,
}

const DIARY_COLUMNS: &str =
    "SELECT m.id, m.external_metadata_id, m.title, m.release_year, m.director, m.poster_path,
            r.id AS review_id, r.movie_id, r.user_id, r.rating, r.comment, r.watched_at, r.created_at, r.remote_actor_url, r.watch_medium, r.spoilers
     FROM reviews r
     INNER JOIN movies m ON m.id = r.movie_id";

/// Start of a calendar day in the stored `watched_at` format, so the Period
/// filter is a plain (index-friendly) string range over whole days.
fn day_start(day: NaiveDate) -> String {
    format!("{} 00:00:00", day.format("%Y-%m-%d"))
}

/// Appends the Diary Filter's Period and Watch Medium conditions.
pub(crate) fn push_diary_filter(qb: &mut QueryBuilder<'_, Sqlite>, filter: &DiaryFilter) {
    if let Some(from) = filter.period.from() {
        qb.push(" AND r.watched_at >= ").push_bind(day_start(from));
    }
    if let Some(to) = filter.period.to() {
        qb.push(" AND r.watched_at < ")
            .push_bind(day_start(to + Duration::days(1)));
    }
    if let Some(genre) = &filter.genre {
        qb.push(" AND EXISTS (SELECT 1 FROM movie_genres mg WHERE mg.movie_id = r.movie_id AND mg.name = ")
            .push_bind(genre.clone())
            .push(")");
    }
    if let Some(person) = &filter.person {
        let credits = match person.role {
            PersonRole::Director => {
                " AND EXISTS (SELECT 1 FROM movie_crew mp WHERE mp.movie_id = r.movie_id AND mp.job = 'Director' AND mp.tmdb_person_id = "
            }
            PersonRole::Cast => {
                " AND EXISTS (SELECT 1 FROM movie_cast mp WHERE mp.movie_id = r.movie_id AND mp.tmdb_person_id = "
            }
        };
        qb.push(credits)
            .push_bind(person.tmdb_person_id as i64)
            .push(")");
    }
    push_medium_condition(qb, &filter.mediums);
}

fn push_medium_condition(
    qb: &mut QueryBuilder<'_, Sqlite>,
    mediums: &[Option<domain::value_objects::WatchMedium>],
) {
    if mediums.is_empty() {
        return;
    }
    let named: Vec<String> = mediums.iter().flatten().map(|m| m.to_string()).collect();
    let unspecified = mediums.contains(&None);
    qb.push(" AND (");
    if !named.is_empty() {
        qb.push("r.watch_medium IN (");
        let mut list = qb.separated(", ");
        for m in named.iter() {
            list.push_bind(m.clone());
        }
        qb.push(")");
        if unspecified {
            qb.push(" OR ");
        }
    }
    if unspecified {
        qb.push("r.watch_medium IS NULL");
    }
    qb.push(")");
}

/// Appends every WHERE condition a diary page carries (after `WHERE 1=1`).
fn push_page_conditions(qb: &mut QueryBuilder<'_, Sqlite>, q: &DiaryPageQuery) {
    if let Some(movie_id) = &q.movie_id {
        qb.push(" AND r.movie_id = ")
            .push_bind(movie_id.value().to_string());
    }
    if let Some(user_id) = &q.user_id {
        qb.push(" AND r.user_id = ")
            .push_bind(user_id.value().to_string());
        if !q.include_remote {
            qb.push(" AND r.remote_actor_url IS NULL");
        }
        if let Some(search) = q.search.as_deref().filter(|s| !s.is_empty()) {
            qb.push(" AND m.title LIKE '%' || ")
                .push_bind(search.to_string())
                .push(" || '%'");
        }
    }
    push_diary_filter(qb, &q.filter);
}

fn order_clause(sort: &ReviewSortBy) -> &'static str {
    match sort {
        ReviewSortBy::ByRatingDesc => "r.rating DESC, r.watched_at DESC",
        ReviewSortBy::ByRatingAsc => "r.rating ASC, r.watched_at ASC",
        ReviewSortBy::Ascending => "r.watched_at ASC",
        ReviewSortBy::Descending => "r.watched_at DESC",
    }
}

impl SqliteDiaryRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    async fn count_diary_entries(&self, q: &DiaryPageQuery) -> Result<i64, DomainError> {
        let mut qb = QueryBuilder::<Sqlite>::new(
            "SELECT COUNT(*) FROM reviews r INNER JOIN movies m ON m.id = r.movie_id WHERE 1=1",
        );
        push_page_conditions(&mut qb, q);
        qb.build_query_scalar::<i64>()
            .fetch_one(&self.pool)
            .await
            .map_err(crate::shared::map_sqlx_error)
    }

    async fn fetch_diary_rows(&self, q: &DiaryPageQuery) -> Result<Vec<DiaryRow>, DomainError> {
        let mut qb = QueryBuilder::<Sqlite>::new(DIARY_COLUMNS);
        qb.push(" WHERE 1=1");
        push_page_conditions(&mut qb, q);
        qb.push(" ORDER BY ")
            .push(order_clause(&q.sort_by))
            .push(" LIMIT ")
            .push_bind(q.page.limit as i64)
            .push(" OFFSET ")
            .push_bind(q.page.offset as i64);
        qb.build_query_as::<DiaryRow>()
            .fetch_all(&self.pool)
            .await
            .map_err(crate::shared::map_sqlx_error)
    }
}
