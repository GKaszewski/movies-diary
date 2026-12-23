use std::sync::Arc;

use async_trait::async_trait;
use domain::{
    errors::DomainError,
    events::DomainEvent,
    models::Review,
    ports::{MetadataClient, MovieCommand, MovieQuery, ReviewRepository, WatchlistRepository},
    value_objects::{Comment, Rating, UserId},
};

use crate::diary::{commands::LogReviewCommand, logged_review::LoggedReview};
use crate::movies::resolve::resolve_and_persist_movie;
use crate::ports::ReviewLogger;

pub struct DefaultReviewLogger {
    movie_command: Arc<dyn MovieCommand>,
    movie_query: Arc<dyn MovieQuery>,
    review_repo: Arc<dyn ReviewRepository>,
    watchlist_repo: Arc<dyn WatchlistRepository>,
    metadata_client: Arc<dyn MetadataClient>,
}

impl DefaultReviewLogger {
    pub fn new(
        movie_command: Arc<dyn MovieCommand>,
        movie_query: Arc<dyn MovieQuery>,
        review_repo: Arc<dyn ReviewRepository>,
        watchlist_repo: Arc<dyn WatchlistRepository>,
        metadata_client: Arc<dyn MetadataClient>,
    ) -> Self {
        Self {
            movie_command,
            movie_query,
            review_repo,
            watchlist_repo,
            metadata_client,
        }
    }
}

#[async_trait]
impl ReviewLogger for DefaultReviewLogger {
    async fn log_review(&self, cmd: LogReviewCommand) -> Result<LoggedReview, DomainError> {
        let rating = Rating::new(cmd.rating)?;
        let user_id = UserId::from_uuid(cmd.user_id);
        let comment = cmd.comment.clone().map(Comment::new).transpose()?;

        // New movies are persisted inside the resolver. An existing movie is the
        // row just read back, so writing it again would change nothing — and
        // could clobber a concurrent update (e.g. a poster sync) with a stale copy.
        let (movie, _is_new_movie) = resolve_and_persist_movie(
            &cmd.input,
            self.movie_command.as_ref(),
            self.movie_query.as_ref(),
            self.metadata_client.as_ref(),
        )
        .await?;

        let review = Review::new(
            movie.id().clone(),
            user_id,
            rating,
            comment,
            cmd.watched_at,
            cmd.watch_medium,
            cmd.spoilers,
        )?;
        let review_event = DomainEvent::ReviewLogged {
            review_id: review.id().clone(),
            movie_id: review.movie_id().clone(),
            user_id: review.user_id().clone(),
            rating: review.rating().clone(),
            watched_at: *review.watched_at(),
        };

        let mut events = Vec::with_capacity(2);
        if let Some(ext_id) = movie.external_metadata_id() {
            events.push(DomainEvent::MovieEnrichmentRequested {
                movie_id: movie.id().clone(),
                external_metadata_id: ext_id.clone(),
            });
        }
        events.push(review_event);
        self.review_repo.save_review(&review, &events).await?;

        let watchlist_fulfilled = self
            .watchlist_repo
            .remove_if_present(
                review.user_id(),
                review.movie_id(),
                &[DomainEvent::WatchlistEntryRemoved {
                    user_id: review.user_id().clone(),
                    movie_id: review.movie_id().clone(),
                }],
            )
            .await?;

        Ok(LoggedReview {
            review_id: review.id().clone(),
            movie_title: movie.title().clone(),
            watchlist_fulfilled,
        })
    }
}
