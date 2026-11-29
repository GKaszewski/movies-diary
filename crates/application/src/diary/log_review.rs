use std::sync::Arc;

use domain::errors::DomainError;

use crate::{
    diary::{commands::LogReviewCommand, logged_review::LoggedReview},
    ports::ReviewLogger,
};

pub async fn execute(
    review_logger: &Arc<dyn ReviewLogger>,
    cmd: LogReviewCommand,
) -> Result<LoggedReview, DomainError> {
    review_logger.log_review(cmd).await
}
