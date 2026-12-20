use async_trait::async_trait;
use domain::{
    errors::DomainError,
    models::{
        ActorAppearance, DirectorStat, MonthlyRating, UserStats, UserTrends, compute_top_actors,
    },
    ports::StatsRepository,
    value_objects::UserId,
};
use sqlx::SqlitePool;

use rows::{
    ActorAppearanceRow, DirectorCountRow, GenreCountRow, MonthlyRatingRow, RatingDistRow,
    UserTotalsRow, WatchMediumCountRow,
};

mod rows;

pub struct SqliteStatsRepository {
    pool: SqlitePool,
}

impl SqliteStatsRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    async fn fetch_user_totals(&self, user_id: &str) -> Result<UserTotalsRow, DomainError> {
        sqlx::query_as::<_, UserTotalsRow>(
            "SELECT COUNT(DISTINCT movie_id) AS total,
                    AVG(CAST(rating AS REAL)) AS avg_rating
             FROM reviews WHERE user_id = ?",
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(crate::shared::map_sqlx_error)
    }

    async fn fetch_user_favorite_director(
        &self,
        user_id: &str,
    ) -> Result<Option<String>, DomainError> {
        let row: Option<String> = sqlx::query_scalar(
            "SELECT m.director
             FROM reviews r
             INNER JOIN movies m ON m.id = r.movie_id
             WHERE r.user_id = ? AND m.director IS NOT NULL
             GROUP BY m.director
             ORDER BY COUNT(*) DESC
             LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(crate::shared::map_sqlx_error)?;
        Ok(row)
    }

    async fn fetch_user_most_active_month(
        &self,
        user_id: &str,
    ) -> Result<Option<String>, DomainError> {
        let row: Option<String> = sqlx::query_scalar(
            "SELECT strftime('%Y-%m', watched_at)
             FROM reviews
             WHERE user_id = ?
             GROUP BY strftime('%Y-%m', watched_at)
             ORDER BY COUNT(*) DESC
             LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(crate::shared::map_sqlx_error)?;
        Ok(row)
    }
}

#[async_trait]
impl StatsRepository for SqliteStatsRepository {
    async fn get_user_stats(&self, user_id: &UserId) -> Result<UserStats, DomainError> {
        let uid = user_id.value().to_string();

        let (totals, fav_director, most_active) = tokio::try_join!(
            self.fetch_user_totals(&uid),
            self.fetch_user_favorite_director(&uid),
            self.fetch_user_most_active_month(&uid)
        )?;

        let most_active_month = most_active.map(|ym| crate::shared::format_year_month(&ym));

        Ok(UserStats {
            total_movies: totals.total,
            avg_rating: totals.avg_rating,
            favorite_director: fav_director,
            most_active_month,
        })
    }

    async fn count_reviews_in_year(&self, user_id: &UserId, year: u16) -> Result<u32, DomainError> {
        crate::repositories::goals::count_reviews_in_year(&self.pool, user_id, year).await
    }

    async fn get_user_trends(&self, user_id: &UserId) -> Result<UserTrends, DomainError> {
        let uid = user_id.value().to_string();

        let (rating_rows, director_rows, genre_rows, rating_dist_rows, medium_rows, actor_rows) =
            tokio::try_join!(
                sqlx::query_as::<_, MonthlyRatingRow>(
                    "SELECT strftime('%Y-%m', watched_at) AS month,
                        AVG(CAST(rating AS REAL)) AS avg_rating,
                        COUNT(*) AS count
                 FROM reviews
                 WHERE user_id = ? AND watched_at >= datetime('now', '-12 months')
                 GROUP BY month
                 ORDER BY month ASC",
                )
                .bind(&uid)
                .fetch_all(&self.pool),
                sqlx::query_as::<_, DirectorCountRow>(
                    "SELECT mc.tmdb_person_id, MAX(mc.name) AS director,
                        MAX(mc.profile_path) AS profile_path,
                        COUNT(DISTINCT r.movie_id) AS count
                 FROM reviews r
                 INNER JOIN movie_crew mc ON mc.movie_id = r.movie_id AND mc.job = 'Director'
                 WHERE r.user_id = ?
                 GROUP BY mc.tmdb_person_id
                 ORDER BY count DESC, director ASC
                 LIMIT 5",
                )
                .bind(&uid)
                .fetch_all(&self.pool),
                sqlx::query_as::<_, GenreCountRow>(
                    "SELECT mg.name AS genre, COUNT(DISTINCT r.movie_id) AS count
                 FROM reviews r
                 INNER JOIN movie_genres mg ON mg.movie_id = r.movie_id
                 WHERE r.user_id = ?
                 GROUP BY mg.name
                 ORDER BY count DESC, genre ASC
                 LIMIT 5",
                )
                .bind(&uid)
                .fetch_all(&self.pool),
                sqlx::query_as::<_, RatingDistRow>(
                    "SELECT rating, COUNT(*) AS count
                 FROM reviews
                 WHERE user_id = ?
                 GROUP BY rating
                 ORDER BY rating ASC",
                )
                .bind(&uid)
                .fetch_all(&self.pool),
                sqlx::query_as::<_, WatchMediumCountRow>(
                    "SELECT watch_medium, COUNT(DISTINCT movie_id) AS count
                 FROM reviews
                 WHERE user_id = ? AND watch_medium IS NOT NULL
                 GROUP BY watch_medium
                 ORDER BY count DESC, watch_medium ASC",
                )
                .bind(&uid)
                .fetch_all(&self.pool),
                sqlx::query_as::<_, ActorAppearanceRow>(
                    "SELECT mc.tmdb_person_id, mc.name, mc.profile_path,
                            mc.billing_order, mc.movie_id
                     FROM reviews r
                     INNER JOIN movie_cast mc ON mc.movie_id = r.movie_id
                     WHERE r.user_id = ?
                     GROUP BY mc.tmdb_person_id, mc.movie_id",
                )
                .bind(&uid)
                .fetch_all(&self.pool)
            )
            .map_err(crate::shared::map_sqlx_error)?;

        let max_director_count = director_rows.iter().map(|d| d.count).max().unwrap_or(1);

        let monthly_ratings = rating_rows
            .into_iter()
            .map(|r| MonthlyRating {
                month_label: crate::shared::format_year_month(&r.month),
                year_month: r.month,
                avg_rating: r.avg_rating,
                count: r.count,
            })
            .collect();

        let top_directors = director_rows
            .into_iter()
            .map(|d| DirectorStat {
                tmdb_person_id: d.tmdb_person_id as u64,
                director: d.director,
                profile_path: d.profile_path,
                count: d.count,
            })
            .collect();

        let top_genres = genre_rows
            .into_iter()
            .map(|g| domain::models::stats::GenreStat {
                genre: g.genre,
                count: g.count,
            })
            .collect();

        let rating_distribution = {
            let mut dist = [0i64; 5];
            for r in &rating_dist_rows {
                let idx = (r.rating as usize).saturating_sub(1).min(4);
                dist[idx] = r.count;
            }
            dist
        };

        let watch_medium_distribution = medium_rows
            .into_iter()
            .map(|m| domain::models::stats::WatchMediumStat {
                medium: m.watch_medium,
                count: m.count,
            })
            .collect();

        let top_actors = compute_top_actors(
            actor_rows
                .into_iter()
                .map(|r| ActorAppearance {
                    tmdb_person_id: r.tmdb_person_id as u64,
                    name: r.name,
                    profile_path: r.profile_path,
                    billing_order: r.billing_order as u32,
                    movie_id: r.movie_id,
                })
                .collect(),
        );

        Ok(UserTrends {
            monthly_ratings,
            top_directors,
            max_director_count,
            top_genres,
            rating_distribution,
            watch_medium_distribution,
            top_actors,
        })
    }
}
