use domain::{
    errors::DomainError,
    models::WatchEventStatus,
    value_objects::{MovieTitle, UserId, WatchEventId},
};

use crate::{
    diary::commands::{LogReviewCommand, MovieInput},
    integrations::{commands::ConfirmWatchEventsCommand, deps::ConfirmWatchEventsDeps},
};

/// The outcome of confirming watch events: how many became Reviews, and the movies
/// among them that were Watchlist Fulfilments.
#[derive(Debug, Default)]
pub struct ConfirmedWatchEvents {
    pub confirmed: u32,
    pub watchlist_fulfilled: Vec<MovieTitle>,
}

pub async fn execute(
    deps: &ConfirmWatchEventsDeps,
    cmd: ConfirmWatchEventsCommand,
) -> Result<ConfirmedWatchEvents, DomainError> {
    let user_id = UserId::from_uuid(cmd.user_id);
    let mut outcome = ConfirmedWatchEvents::default();

    for c in cmd.confirmations {
        let event_id = WatchEventId::from_uuid(c.watch_event_id);
        let event = deps
            .watch_event_query
            .get_by_id(&event_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("WatchEvent {}", c.watch_event_id)))?;

        if event.user_id() != &user_id {
            return Err(DomainError::Forbidden("not your watch event".into()));
        }

        let input = if let Some(movie_id) = event.movie_id() {
            MovieInput {
                movie_id: Some(movie_id.value()),
                external_metadata_id: None,
                manual_title: None,
                manual_release_year: None,
                manual_director: None,
            }
        } else {
            MovieInput {
                movie_id: None,
                external_metadata_id: event.external_metadata_id().map(String::from),
                manual_title: Some(event.title().to_string()),
                manual_release_year: event.year(),
                manual_director: None,
            }
        };

        let review_cmd = LogReviewCommand {
            user_id: cmd.user_id,
            input,
            rating: c.rating,
            comment: c.comment,
            watched_at: *event.watched_at(),
            watch_medium: Some(domain::value_objects::WatchMedium::MediaServer),
            spoilers: false,
        };

        let logged = deps.review_logger.log_review(review_cmd).await?;
        if logged.watchlist_fulfilled {
            outcome.watchlist_fulfilled.push(logged.movie_title);
        }

        deps.watch_event_command
            .update_status(&event_id, WatchEventStatus::Confirmed)
            .await?;

        outcome.confirmed += 1;
    }

    Ok(outcome)
}
