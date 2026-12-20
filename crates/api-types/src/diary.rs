use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::movies::{MovieDto, ReviewDto};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct LogReviewRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_metadata_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual_release_year: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual_director: Option<String>,
    pub rating: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    pub watched_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub watch_medium: Option<domain::value_objects::WatchMedium>,
    #[serde(default)]
    pub spoilers: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct LogReviewResponse {
    pub review_id: Uuid,
    /// The movie was on the author's watchlist and logging it took it off.
    pub watchlist_fulfilled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct DiaryEntryDto {
    pub movie: MovieDto,
    pub review: ReviewDto,
}

#[derive(Debug, Clone, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DiaryQueryParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub sort_by: Option<String>,
    pub movie_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    /// First day of the Period (inclusive), `YYYY-MM-DD`.
    pub from: Option<String>,
    /// Last day of the Period (inclusive), `YYYY-MM-DD`.
    pub to: Option<String>,
    /// Comma-separated Watch Mediums; `unspecified` matches Reviews without one.
    #[param(example = "cinema,unspecified")]
    pub medium: Option<String>,
    /// One genre name, e.g. `Science Fiction`.
    pub genre: Option<String>,
    /// TMDB person id; requires `role`.
    pub person: Option<String>,
    /// `director` or `cast`; requires `person`.
    pub role: Option<String>,
}

#[derive(Debug, Clone, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DiarySummaryQueryParams {
    /// First day of the Period (inclusive), `YYYY-MM-DD`.
    pub from: Option<String>,
    /// Last day of the Period (inclusive), `YYYY-MM-DD`.
    pub to: Option<String>,
    /// Comma-separated Watch Mediums; `unspecified` matches Reviews without one.
    #[param(example = "cinema,unspecified")]
    pub medium: Option<String>,
    /// One genre name, e.g. `Science Fiction`.
    pub genre: Option<String>,
    /// TMDB person id; requires `role`.
    pub person: Option<String>,
    /// `director` or `cast`; requires `person`.
    pub role: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PersonFilterDto {
    pub tmdb_person_id: u64,
    /// `director` or `cast`.
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TallyDto {
    pub watchings: u32,
    pub distinct_movies: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct MediumTallyDto {
    /// A Watch Medium, or `unspecified`.
    pub medium: String,
    pub watchings: u32,
    pub distinct_movies: u32,
    /// Fraction (0..=1) of the Period's watchings.
    pub share: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct MediumCountDto {
    pub medium: String,
    pub watchings: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SummaryBucketDto {
    /// First day of the bucket, trimmed to the Period (`YYYY-MM-DD`).
    pub start: String,
    /// Last day of the bucket, trimmed to the Period (`YYYY-MM-DD`).
    pub end: String,
    pub watchings: u32,
    pub by_medium: Vec<MediumCountDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SummaryComparisonDto {
    pub from: String,
    pub to: String,
    pub totals: TallyDto,
    pub by_medium: Vec<MediumTallyDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct DiarySummaryResponse {
    pub from: Option<String>,
    pub to: Option<String>,
    /// The mediums the summary is restricted to; empty means every medium.
    pub mediums: Vec<String>,
    pub genre: Option<String>,
    pub person: Option<PersonFilterDto>,
    pub totals: TallyDto,
    pub by_medium: Vec<MediumTallyDto>,
    /// `day`, `week` (ISO, Monday-first), `month` or `year`; absent when there is nothing to chart.
    pub granularity: Option<String>,
    pub series: Vec<SummaryBucketDto>,
    /// The earlier Period compared against (ADR-0018); absent for open-ended Periods.
    pub comparison: Option<SummaryComparisonDto>,
}

#[derive(Debug, Clone, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ActivityFeedQueryParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub sort_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct FeedEntryDto {
    pub movie: MovieDto,
    pub review: ReviewDto,
    pub user_id: Uuid,
    pub user_display_name: String,
    pub is_federated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ExportQueryParams {
    #[serde(default = "default_export_format")]
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct EditReviewRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watched_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Option<String>>)]
    pub watch_medium: Option<Option<domain::value_objects::WatchMedium>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoilers: Option<bool>,
}

fn default_export_format() -> String {
    "csv".to_string()
}
