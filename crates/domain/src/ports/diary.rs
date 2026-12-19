use async_trait::async_trait;

use crate::{
    errors::DomainError,
    events::DomainEvent,
    models::{
        DiaryEntry, DiaryFilter, DiaryPageQuery, ExportFormat, FeedEntry, FeedSortBy,
        FollowingFilter, ModerationAction, MovieStats, Review, ReviewHistory, SummaryRow,
        UserStats, UserTrends,
        collections::{PageParams, Paginated},
    },
    value_objects::{MovieId, ReviewId, UserId},
};

#[async_trait]
pub trait DiaryQuery: Send + Sync {
    async fn query_diary(
        &self,
        filter: &DiaryPageQuery,
    ) -> Result<Paginated<DiaryEntry>, DomainError>;
    /// The user's own (local) watchings matching `filter`, oldest first.
    async fn summary_rows(
        &self,
        user_id: &UserId,
        filter: &DiaryFilter,
    ) -> Result<Vec<SummaryRow>, DomainError>;
    async fn query_activity_feed(
        &self,
        page: &PageParams,
    ) -> Result<Paginated<FeedEntry>, DomainError>;
    async fn query_activity_feed_filtered(
        &self,
        page: &PageParams,
        sort_by: &FeedSortBy,
        search: Option<&str>,
        following: Option<&FollowingFilter>,
    ) -> Result<Paginated<FeedEntry>, DomainError>;
    async fn get_review_history(&self, movie_id: &MovieId) -> Result<ReviewHistory, DomainError>;
    async fn get_user_history(&self, user_id: &UserId) -> Result<Vec<DiaryEntry>, DomainError>;
    fn stream_user_history(
        &self,
        user_id: UserId,
    ) -> futures::stream::BoxStream<'static, Result<DiaryEntry, DomainError>>;
    async fn get_movie_stats(&self, movie_id: &MovieId) -> Result<MovieStats, DomainError>;
    async fn get_movie_social_feed(
        &self,
        movie_id: &MovieId,
        page: &PageParams,
    ) -> Result<Paginated<FeedEntry>, DomainError>;
    async fn count_local_posts(&self) -> Result<u64, DomainError>;
}

#[async_trait]
pub trait ReviewRepository: Send + Sync {
    async fn save_review(&self, review: &Review, events: &[DomainEvent])
    -> Result<(), DomainError>;
    async fn get_review_by_id(&self, review_id: &ReviewId) -> Result<Option<Review>, DomainError>;
    async fn update_review(
        &self,
        review: &Review,
        events: &[DomainEvent],
    ) -> Result<(), DomainError>;
    async fn delete_review_and_orphaned_movie(
        &self,
        review_id: &ReviewId,
        movie_id: &MovieId,
        review_events: &[DomainEvent],
        orphan_events: &[DomainEvent],
        moderation: Option<&ModerationAction>,
    ) -> Result<(), DomainError>;
    async fn get_all_reviews_for_user(&self, user_id: &UserId) -> Result<Vec<Review>, DomainError>;
}

#[async_trait]
pub trait StatsRepository: Send + Sync {
    async fn get_user_stats(&self, user_id: &UserId) -> Result<UserStats, DomainError>;
    async fn get_user_trends(&self, user_id: &UserId) -> Result<UserTrends, DomainError>;
    async fn count_reviews_in_year(&self, user_id: &UserId, year: u16) -> Result<u32, DomainError>;
}

pub trait DiaryExporter: Send + Sync {
    fn stream_entries(
        &self,
        stream: futures::stream::BoxStream<'static, Result<DiaryEntry, DomainError>>,
        format: ExportFormat,
    ) -> futures::stream::BoxStream<'static, Result<bytes::Bytes, DomainError>>;
}
