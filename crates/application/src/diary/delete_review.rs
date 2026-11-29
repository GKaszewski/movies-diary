use crate::diary::{commands::DeleteReviewCommand, deps::DeleteReviewDeps};
use domain::{
    errors::DomainError,
    events::DomainEvent,
    models::{ModerationAction, ModerationActionKind, Movie, Review, UserRole},
    value_objects::{ModerationReason, ReviewId, UserId},
};

pub async fn execute(deps: &DeleteReviewDeps, cmd: DeleteReviewCommand) -> Result<(), DomainError> {
    let review_id = ReviewId::from_uuid(cmd.review_id);
    let requesting_user_id = UserId::from_uuid(cmd.requesting_user_id);

    let review = deps
        .review
        .get_review_by_id(&review_id)
        .await?
        .ok_or_else(|| DomainError::NotFound(format!("review {}", cmd.review_id)))?;

    let movie = deps
        .diary
        .get_review_history(review.movie_id())
        .await?
        .movie()
        .clone();

    let moderation = if review.user_id() == &requesting_user_id {
        None
    } else {
        Some(authorize_removal(deps, &requesting_user_id, &review, &movie, cmd.reason).await?)
    };

    remove(deps, &review, &movie, moderation.as_ref()).await
}

/// Someone other than the author may remove a Review only as an Admin, and only a local one.
async fn authorize_removal(
    deps: &DeleteReviewDeps,
    requesting_user_id: &UserId,
    review: &Review,
    movie: &Movie,
    reason: Option<String>,
) -> Result<ModerationAction, DomainError> {
    let requester = deps.user.find_by_id(requesting_user_id).await?;
    let Some(admin) = requester.filter(|u| matches!(u.role(), UserRole::Admin)) else {
        return Err(DomainError::Forbidden("not your review".into()));
    };
    if review.is_remote() {
        return Err(DomainError::Forbidden(
            "a federated review cannot be removed here".into(),
        ));
    }
    let reason = ModerationReason::new(reason)?;
    let author = deps
        .user
        .find_by_id(review.user_id())
        .await?
        .ok_or_else(|| DomainError::NotFound("review author not found".into()))?;
    ModerationAction::taken_by(
        &admin,
        ModerationActionKind::ReviewRemoved {
            author: author.username().clone(),
            movie_title: movie.title().clone(),
        },
        reason,
    )
}

async fn remove(
    deps: &DeleteReviewDeps,
    review: &Review,
    movie: &Movie,
    moderation: Option<&ModerationAction>,
) -> Result<(), DomainError> {
    deps.review
        .delete_review_and_orphaned_movie(
            review.id(),
            movie.id(),
            &[DomainEvent::ReviewDeleted {
                review_id: review.id().clone(),
                user_id: review.user_id().clone(),
            }],
            &[DomainEvent::MovieDeleted {
                movie_id: movie.id().clone(),
                poster_path: movie.poster_path().cloned(),
            }],
            moderation,
        )
        .await
}
