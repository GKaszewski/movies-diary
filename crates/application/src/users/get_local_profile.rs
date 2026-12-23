//! The local half of the former `get_profile` (ADR-0004's closed wart). Unlike
//! the old unified function, a user id with no local row is `Err(NotFound)` here
//! — there is no federated fallback inside this function, and no empty-string
//! sentinel for `identity`, because `LocalProfileData::identity` is always fully
//! populated by construction.

use crate::users::{
    deps::GetLocalProfileDeps,
    diary_page_query::{ProfileBody, load_profile_body},
    queries::GetUserProfileQuery,
};
use domain::{
    errors::DomainError,
    models::{DiaryEntry, UserStats, UserTrends, collections::Paginated},
    value_objects::UserId,
};

pub struct PendingFollowerView {
    pub url: String,
    pub handle: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

pub struct ProfileIdentity {
    pub username: String,
    pub display_name: Option<String>,
    pub bio: Option<String>,
    pub handle: String,
    pub actor_url: String,
    pub avatar_url: Option<String>,
    pub banner_url: Option<String>,
    pub email: String,
}

pub struct LocalProfileData {
    pub stats: UserStats,
    pub entries: Option<Paginated<DiaryEntry>>,
    pub history: Option<Vec<DiaryEntry>>,
    pub trends: Option<UserTrends>,
    pub following_count: usize,
    pub followers_count: usize,
    pub pending_followers: Vec<PendingFollowerView>,
    pub identity: ProfileIdentity,
}

pub async fn execute(
    deps: &GetLocalProfileDeps,
    query: GetUserProfileQuery,
) -> Result<LocalProfileData, DomainError> {
    let user_id = UserId::from_uuid(query.user_id);
    let pending = async {
        if query.is_own_profile {
            load_pending_followers(deps, &user_id).await
        } else {
            vec![]
        }
    };
    let (user, body, pending_followers) = tokio::join!(
        deps.user.find_by_id(&user_id),
        load_profile_body(
            deps.stats.as_ref(),
            deps.diary.as_ref(),
            deps.social_query.as_ref(),
            &user_id,
            &query,
        ),
        pending,
    );
    let user = user?.ok_or_else(|| DomainError::NotFound(format!("user {}", query.user_id)))?;
    let ProfileBody {
        stats,
        entries,
        history,
        trends,
        following_count,
        followers_count,
    } = body?;

    let identity = ProfileIdentity {
        username: user.username().value().to_string(),
        display_name: user.display_name().map(str::to_string),
        bio: user.bio().map(str::to_string),
        handle: deps.instance.handle_for(user.username().value()),
        actor_url: deps.instance.actor_url_for(&user_id),
        avatar_url: user.avatar_path().map(|p| deps.instance.image_url_for(p)),
        banner_url: user.banner_path().map(|p| deps.instance.image_url_for(p)),
        email: user.email().value().to_string(),
    };

    Ok(LocalProfileData {
        stats,
        entries,
        history,
        trends,
        following_count,
        followers_count,
        pending_followers,
        identity,
    })
}

/// Follow requests awaiting the owner's answer; degrades to none on error.
async fn load_pending_followers(
    deps: &GetLocalProfileDeps,
    user_id: &UserId,
) -> Vec<PendingFollowerView> {
    deps.social_query
        .get_pending_followers(user_id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|p| PendingFollowerView {
            url: deps.instance.actor_url_of(&p.identity),
            handle: p.handle,
            display_name: p.display_name,
            avatar_url: p.avatar_url,
        })
        .collect()
}
