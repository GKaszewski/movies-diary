use domain::value_objects::{MovieTitle, ReviewId};

/// What logging a Review did, for the caller to report back.
#[derive(Clone, Debug)]
pub struct LoggedReview {
    pub review_id: ReviewId,
    pub movie_title: MovieTitle,
    /// The Review was a Watchlist Fulfilment: the movie was on the author's Watchlist.
    pub watchlist_fulfilled: bool,
}
