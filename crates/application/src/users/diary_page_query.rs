//! Shared, pure helpers for turning a `GetUserProfileQuery`'s sort/paging/search
//! fields into a `DiaryPageQuery`. Used by both halves of the former `get_profile`
//! split (`get_local_profile`, `get_federated_profile_stats`) so the query-shaping
//! logic has exactly one definition — and so does `load_profile_body`, the stats,
//! follow counts and selected view both of them show.

use domain::{
    errors::DomainError,
    models::{
        DiaryEntry, DiaryPageQuery, FeedSortBy, ReviewSortBy, UserStats, UserTrends,
        collections::{PageParams, Paginated},
    },
    ports::{DiaryQuery, FollowGraphQuery, StatsRepository},
    value_objects::UserId,
};

use crate::users::queries::{GetUserProfileQuery, ProfileView};

/// What every profile shows regardless of whose it is: stats, follow counts and
/// the one view (`entries`, `history` or `trends`) the query selected.
pub(super) struct ProfileBody {
    pub stats: UserStats,
    pub entries: Option<Paginated<DiaryEntry>>,
    pub history: Option<Vec<DiaryEntry>>,
    pub trends: Option<UserTrends>,
    pub following_count: usize,
    pub followers_count: usize,
}

/// Loads a `ProfileBody`, running its independent queries concurrently.
/// Follow counts degrade to 0 rather than failing the page.
pub(super) async fn load_profile_body(
    stats: &dyn StatsRepository,
    diary: &dyn DiaryQuery,
    social: &dyn FollowGraphQuery,
    user_id: &UserId,
    query: &GetUserProfileQuery,
) -> Result<ProfileBody, DomainError> {
    let view = async {
        match query.view {
            ProfileView::History => Ok((None, Some(diary.get_user_history(user_id).await?), None)),
            ProfileView::Trends => Ok((None, None, Some(stats.get_user_trends(user_id).await?))),
            ProfileView::Ratings | ProfileView::Recent => {
                let filter = paged_user_filter(
                    user_id.clone(),
                    feed_sort_to_direction(query.sort_by),
                    query.limit,
                    query.offset,
                    query.search.clone(),
                    query.include_remote,
                )?;
                Ok((Some(diary.query_diary(&filter).await?), None, None))
            }
        }
    };
    let counts = async {
        let (following, followers) = tokio::join!(
            social.count_following(user_id),
            social.count_followers(user_id)
        );
        Ok::<_, DomainError>((following.unwrap_or(0), followers.unwrap_or(0)))
    };
    let (stats, (entries, history, trends), (following_count, followers_count)) =
        tokio::try_join!(stats.get_user_stats(user_id), view, counts)?;
    Ok(ProfileBody {
        stats,
        entries,
        history,
        trends,
        following_count,
        followers_count,
    })
}

pub(super) fn feed_sort_to_direction(sort_by: FeedSortBy) -> ReviewSortBy {
    match sort_by {
        FeedSortBy::Date => ReviewSortBy::Descending,
        FeedSortBy::DateAsc => ReviewSortBy::Ascending,
        FeedSortBy::Rating => ReviewSortBy::ByRatingDesc,
        FeedSortBy::RatingAsc => ReviewSortBy::ByRatingAsc,
    }
}

pub(super) fn paged_user_filter(
    user_id: UserId,
    sort_by: ReviewSortBy,
    limit: Option<u32>,
    offset: Option<u32>,
    search: Option<String>,
    include_remote: bool,
) -> Result<DiaryPageQuery, DomainError> {
    let page = PageParams::new(limit, offset)?;
    Ok(DiaryPageQuery {
        sort_by,
        page,
        movie_id: None,
        user_id: Some(user_id),
        search,
        include_remote,
        filter: Default::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_sort_to_direction_all_variants() {
        assert!(matches!(
            feed_sort_to_direction(FeedSortBy::Date),
            ReviewSortBy::Descending
        ));
        assert!(matches!(
            feed_sort_to_direction(FeedSortBy::DateAsc),
            ReviewSortBy::Ascending
        ));
        assert!(matches!(
            feed_sort_to_direction(FeedSortBy::Rating),
            ReviewSortBy::ByRatingDesc
        ));
        assert!(matches!(
            feed_sort_to_direction(FeedSortBy::RatingAsc),
            ReviewSortBy::ByRatingAsc
        ));
    }

    #[test]
    fn paged_user_filter_builds_correctly() {
        let uid = UserId::from_uuid(uuid::Uuid::new_v4());
        let filter = paged_user_filter(
            uid.clone(),
            ReviewSortBy::Descending,
            Some(20),
            Some(5),
            Some("blade".into()),
            false,
        )
        .unwrap();

        assert_eq!(filter.user_id.unwrap().value(), uid.value());
        assert_eq!(filter.search.as_deref(), Some("blade"));
    }
}
