//! The federated half of the former `get_profile` (ADR-0004's closed wart).
//! `build_federated_profile_response` (`http-axum/src/api/user_profile.rs`) calls this with a
//! synthetic `user_id` that has no row in the local `users` table — a federated
//! actor's identity is built entirely from the resolved `FederatedProfile`, so
//! this type carries no `identity` field at all: the old `get_profile` computed
//! one for this path anyway, filled with empty-string sentinels for `username`/
//! `handle`, and the handler never read it (see the closed wart paragraph in
//! `docs/adr/0004-instance-identity.md`). No type here can represent that
//! sentinel, because there is nothing to fill in.
//!
//! A federated actor also has no local pending-follow-request concept, so unlike
//! `get_local_profile` this never computes `pending_followers` — it would always
//! be empty here regardless of `is_own_profile`.

use crate::users::{
    deps::GetFederatedProfileStatsDeps,
    diary_page_query::{ProfileBody, load_profile_body},
    queries::GetUserProfileQuery,
};
use domain::{
    errors::DomainError,
    models::{DiaryEntry, UserStats, UserTrends, collections::Paginated},
    value_objects::UserId,
};

pub struct FederatedProfileStats {
    pub stats: UserStats,
    pub entries: Option<Paginated<DiaryEntry>>,
    pub history: Option<Vec<DiaryEntry>>,
    pub trends: Option<UserTrends>,
    pub following_count: usize,
    pub followers_count: usize,
}

pub async fn execute(
    deps: &GetFederatedProfileStatsDeps,
    query: GetUserProfileQuery,
) -> Result<FederatedProfileStats, DomainError> {
    let user_id = UserId::from_uuid(query.user_id);
    let ProfileBody {
        stats,
        entries,
        history,
        trends,
        following_count,
        followers_count,
    } = load_profile_body(
        deps.stats.as_ref(),
        deps.diary.as_ref(),
        deps.social_query.as_ref(),
        &user_id,
        &query,
    )
    .await?;
    Ok(FederatedProfileStats {
        stats,
        entries,
        history,
        trends,
        following_count,
        followers_count,
    })
}
