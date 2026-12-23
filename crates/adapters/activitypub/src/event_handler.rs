use async_trait::async_trait;
use chrono::Datelike;
use domain::ports::EventHandler;
use domain::{
    errors::DomainError,
    events::DomainEvent,
    models::{FederationFlags, Review},
    ports::{
        GoalQuery, LocalApContentQuery, MovieQuery, ReviewRepository, StatsRepository,
        UserFederationSettingsQuery, UserRepository,
    },
    value_objects::{InstanceIdentity, MovieId, ReviewId, UserId},
};
use std::sync::Arc;

use k_ap::{ActivityPubService, ApVisibility};

use crate::objects::{ReviewApInput, goal_to_ap_object, review_to_ap_object};
use crate::urls::{actor_url, goal_url, review_url, watchlist_entry_url};

pub struct ActivityPubEventHandler {
    ap_service: Arc<ActivityPubService>,
    content_query: Arc<dyn LocalApContentQuery>,
    review_repo: Arc<dyn ReviewRepository>,
    movie_repo: Arc<dyn MovieQuery>,
    goal_repo: Arc<dyn GoalQuery>,
    stats_repo: Arc<dyn StatsRepository>,
    federation_settings: Arc<dyn UserFederationSettingsQuery>,
    user_repo: Arc<dyn UserRepository>,
    instance: InstanceIdentity,
}

impl ActivityPubEventHandler {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        ap_service: Arc<ActivityPubService>,
        content_query: Arc<dyn LocalApContentQuery>,
        review_repo: Arc<dyn ReviewRepository>,
        movie_repo: Arc<dyn MovieQuery>,
        goal_repo: Arc<dyn GoalQuery>,
        stats_repo: Arc<dyn StatsRepository>,
        federation_settings: Arc<dyn UserFederationSettingsQuery>,
        user_repo: Arc<dyn UserRepository>,
        instance: InstanceIdentity,
    ) -> Self {
        Self {
            ap_service,
            content_query,
            review_repo,
            movie_repo,
            goal_repo,
            stats_repo,
            federation_settings,
            user_repo,
            instance,
        }
    }
}

#[async_trait]
impl EventHandler for ActivityPubEventHandler {
    fn name(&self) -> &'static str {
        "activitypub"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<(), DomainError> {
        if let Some(author) = self.outbound_author(event)
            && self.is_tombstoned(&author).await
        {
            tracing::debug!(user = %author.value(), "skipping federation event of a deleted account");
            return Ok(());
        }
        self.dispatch(event)
            .await
            .map_err(|e| DomainError::InfrastructureError(e.to_string()))
    }
}

/// Create or Update: the activity a broadcast object is wrapped in.
#[derive(Clone, Copy)]
enum Verb {
    Create,
    Update,
}

impl ActivityPubEventHandler {
    fn outbound_author(&self, event: &DomainEvent) -> Option<UserId> {
        match event {
            DomainEvent::ReviewLogged { user_id, .. }
            | DomainEvent::ReviewUpdated { user_id, .. }
            | DomainEvent::ReviewDeleted { user_id, .. }
            | DomainEvent::UserUpdated { user_id }
            | DomainEvent::WatchlistEntryAdded { user_id, .. }
            | DomainEvent::WatchlistEntryRemoved { user_id, .. }
            | DomainEvent::GoalCreated { user_id, .. }
            | DomainEvent::GoalUpdated { user_id, .. }
            | DomainEvent::GoalDeleted { user_id, .. }
            | DomainEvent::UserAccountMoved { user_id, .. } => Some(user_id.clone()),
            DomainEvent::FederationDeliveryRequested {
                activity_json,
                signing_actor_id,
                ..
            } if activity_json.get("type").and_then(|t| t.as_str()) != Some("Delete") => {
                Some(UserId::from_uuid(*signing_actor_id))
            }
            _ => None,
        }
    }

    async fn is_tombstoned(&self, user: &UserId) -> bool {
        matches!(
            self.user_repo.find_tombstoned_by_id(user).await,
            Ok(Some(_))
        )
    }

    async fn dispatch(&self, event: &DomainEvent) -> anyhow::Result<()> {
        match event {
            DomainEvent::ReviewLogged {
                review_id, user_id, ..
            } => self.on_review_logged(user_id, review_id).await,
            DomainEvent::ReviewUpdated {
                review_id, user_id, ..
            } => self.on_review_updated(user_id, review_id).await,
            DomainEvent::ReviewDeleted { review_id, user_id } => {
                self.broadcast_delete(user_id, review_url(&self.instance, review_id))
                    .await
            }
            DomainEvent::UserUpdated { user_id } => {
                self.ap_service
                    .broadcast_actor_update(user_id.value())
                    .await
            }
            DomainEvent::WatchlistEntryAdded {
                user_id,
                movie_id,
                movie_title,
                release_year,
                external_metadata_id,
                added_at,
            } => {
                self.on_watchlist_added(
                    user_id,
                    movie_id,
                    movie_title,
                    *release_year,
                    external_metadata_id,
                    added_at,
                )
                .await
            }
            DomainEvent::WatchlistEntryRemoved { user_id, movie_id } => {
                let ap_id = watchlist_entry_url(&self.instance, user_id.value(), movie_id.value());
                self.broadcast_delete(user_id, ap_id).await
            }
            DomainEvent::FederationDeliveryRequested {
                inbox_url,
                activity_json,
                signing_actor_id,
            } => {
                let inbox: url::Url = inbox_url
                    .parse()
                    .map_err(|e| anyhow::anyhow!("bad inbox URL: {e}"))?;
                self.ap_service
                    .deliver_to_inbox(inbox, activity_json.clone(), *signing_actor_id)
                    .await
            }
            DomainEvent::PosterSynced { movie_id } => self.on_poster_synced(movie_id).await,
            DomainEvent::GoalCreated {
                user_id,
                year,
                target_count,
                ..
            } => {
                self.on_goal_changed(user_id, *year, *target_count, Verb::Create)
                    .await
            }
            DomainEvent::GoalUpdated {
                user_id,
                year,
                target_count,
                ..
            } => {
                self.on_goal_changed(user_id, *year, *target_count, Verb::Update)
                    .await
            }
            DomainEvent::GoalDeleted { user_id, year, .. } => {
                if !self.flags(user_id).await.goals {
                    return Ok(());
                }
                self.broadcast_delete(user_id, goal_url(&self.instance, user_id.value(), *year))
                    .await
            }
            DomainEvent::UserAccountMoved {
                user_id,
                new_actor_url,
            } => {
                let target = new_actor_url
                    .parse::<url::Url>()
                    .map_err(|e| anyhow::anyhow!("invalid new_actor_url: {e}"))?;
                self.ap_service
                    .broadcast_move(user_id.value(), target)
                    .await
            }
            _ => Ok(()),
        }
    }

    /// The user's federation opt-ins; unreadable settings fall back to the defaults.
    async fn flags(&self, user_id: &UserId) -> FederationFlags {
        self.federation_settings
            .get_federation_flags(user_id)
            .await
            .unwrap_or_default()
    }

    /// Wraps `object` in a public Create or Update to the user's followers.
    async fn broadcast(
        &self,
        user_id: &UserId,
        object: impl serde::Serialize,
        verb: Verb,
    ) -> anyhow::Result<()> {
        let json = serde_json::to_value(object)?;
        let user = user_id.value();
        match verb {
            Verb::Create => {
                self.ap_service
                    .broadcast_create(user, json, ApVisibility::Public, vec![])
                    .await
            }
            Verb::Update => {
                self.ap_service
                    .broadcast_update(user, json, ApVisibility::Public, vec![])
                    .await
            }
        }
    }

    async fn broadcast_delete(&self, user_id: &UserId, ap_id: url::Url) -> anyhow::Result<()> {
        self.ap_service
            .broadcast_delete_to_followers(user_id.value(), ap_id)
            .await
    }

    async fn on_review_logged(&self, user_id: &UserId, review_id: &ReviewId) -> anyhow::Result<()> {
        let flags = self.flags(user_id).await;
        if !flags.reviews {
            return Ok(());
        }
        let Some(review) = self.publish_review(review_id, Verb::Create).await? else {
            return Ok(());
        };
        // A new review moves that year's goal progress.
        if flags.goals {
            self.publish_goal_progress(user_id, review.watched_at().year() as u16)
                .await?;
        }
        Ok(())
    }

    async fn on_review_updated(
        &self,
        user_id: &UserId,
        review_id: &ReviewId,
    ) -> anyhow::Result<()> {
        if !self.flags(user_id).await.reviews {
            return Ok(());
        }
        self.publish_review(review_id, Verb::Update).await?;
        Ok(())
    }

    /// Broadcasts the review as `verb`; returns it, or `None` if it no longer exists.
    async fn publish_review(
        &self,
        review_id: &ReviewId,
        verb: Verb,
    ) -> anyhow::Result<Option<Review>> {
        let Some(review) = self.review_repo.get_review_by_id(review_id).await? else {
            return Ok(None);
        };
        let movie = self
            .movie_repo
            .get_movie_by_id(review.movie_id())
            .await
            .ok()
            .flatten();
        let obj = review_to_ap_object(
            &review,
            ReviewApInput::for_local(&self.instance, &review, movie.as_ref()),
        );
        self.broadcast(review.user_id(), obj, verb).await?;
        Ok(Some(review))
    }

    async fn on_watchlist_added(
        &self,
        user_id: &UserId,
        movie_id: &MovieId,
        movie_title: &str,
        release_year: u16,
        external_metadata_id: &Option<String>,
        added_at: &chrono::NaiveDateTime,
    ) -> anyhow::Result<()> {
        if !self.flags(user_id).await.watchlist {
            return Ok(());
        }
        let poster_url = self
            .movie_repo
            .get_movie_by_id(movie_id)
            .await
            .ok()
            .flatten()
            .and_then(|m| {
                m.poster_path()
                    .map(|p| self.instance.image_url_for(p.value()))
            });
        let obj = crate::objects::watchlist_to_ap_object(crate::objects::WatchlistApInput {
            ap_id: watchlist_entry_url(&self.instance, user_id.value(), movie_id.value()),
            actor_url: actor_url(&self.instance, user_id.value()),
            movie_title: movie_title.to_string(),
            release_year,
            external_metadata_id: external_metadata_id.clone(),
            poster_url,
            added_at: chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                *added_at,
                chrono::Utc,
            ),
            base_url: self.instance.base_url().to_string(),
        });
        self.broadcast(user_id, obj, Verb::Create).await
    }

    /// A new poster changes every local review of the movie: re-send each as an
    /// Update, for authors who federate reviews.
    async fn on_poster_synced(&self, movie_id: &MovieId) -> anyhow::Result<()> {
        let entries = self
            .content_query
            .get_local_reviews_for_movie(movie_id)
            .await?;
        let Some(movie) = self.movie_repo.get_movie_by_id(movie_id).await? else {
            return Ok(());
        };

        // One settings read per author, not per review.
        let mut federates_reviews = std::collections::HashMap::new();
        for entry in entries {
            let review = entry.review();
            let user_id = review.user_id();
            let allowed = match federates_reviews.get(&user_id.value()) {
                Some(&allowed) => allowed,
                None => {
                    let allowed = self.flags(user_id).await.reviews;
                    federates_reviews.insert(user_id.value(), allowed);
                    allowed
                }
            };
            if !allowed {
                continue;
            }
            let obj = review_to_ap_object(
                review,
                ReviewApInput::for_local(&self.instance, review, Some(&movie)),
            );
            self.broadcast(user_id, obj, Verb::Update).await?;
        }
        Ok(())
    }

    async fn on_goal_changed(
        &self,
        user_id: &UserId,
        year: u16,
        target_count: u32,
        verb: Verb,
    ) -> anyhow::Result<()> {
        if !self.flags(user_id).await.goals {
            return Ok(());
        }
        self.publish_goal(user_id, year, target_count, verb).await
    }

    /// Re-sends the year's goal (if the user has one) with its current count.
    /// The caller has already checked the goals opt-in.
    async fn publish_goal_progress(&self, user_id: &UserId, year: u16) -> anyhow::Result<()> {
        let Some(goal) = self
            .goal_repo
            .find_by_user_and_year(user_id, year)
            .await
            .ok()
            .flatten()
        else {
            return Ok(());
        };
        self.publish_goal(user_id, year, goal.target_count(), Verb::Update)
            .await
    }

    async fn publish_goal(
        &self,
        user_id: &UserId,
        year: u16,
        target_count: u32,
        verb: Verb,
    ) -> anyhow::Result<()> {
        let current = self
            .stats_repo
            .count_reviews_in_year(user_id, year)
            .await
            .unwrap_or(0);
        let obj = goal_to_ap_object(
            goal_url(&self.instance, user_id.value(), year),
            actor_url(&self.instance, user_id.value()),
            year,
            target_count,
            current,
            self.instance.base_url(),
        );
        self.broadcast(user_id, obj, verb).await
    }
}
