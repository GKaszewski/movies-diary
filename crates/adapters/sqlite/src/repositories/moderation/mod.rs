mod admin_users;
mod record;
mod rows;

pub use admin_users::SqliteAdminUserQuery;
pub use record::record_moderation_action;

use async_trait::async_trait;
use domain::{
    errors::DomainError,
    models::{
        ModerationAction,
        collections::{PageParams, Paginated},
    },
    ports::ModerationLogQuery,
};
use sqlx::SqlitePool;

use crate::shared::map_sqlx_error;
use rows::ModerationLogRow;

pub struct SqliteModerationLogQuery {
    pool: SqlitePool,
}

impl SqliteModerationLogQuery {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ModerationLogQuery for SqliteModerationLogQuery {
    async fn list_moderation_actions(
        &self,
        page: &PageParams,
    ) -> Result<Paginated<ModerationAction>, DomainError> {
        let total_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM moderation_log")
            .fetch_one(&self.pool)
            .await
            .map_err(map_sqlx_error)?;
        let items = sqlx::query_as::<_, ModerationLogRow>(
            "SELECT id, taken_at, admin_user_id, admin_username, action,
                    target_username, target_movie_title, target_domain, reason
             FROM moderation_log
             ORDER BY taken_at DESC, rowid DESC
             LIMIT ? OFFSET ?",
        )
        .bind(page.limit as i64)
        .bind(page.offset as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?
        .into_iter()
        .map(ModerationLogRow::into_domain)
        .collect::<Result<_, _>>()?;
        Ok(Paginated {
            items,
            total_count: total_count as u64,
            limit: page.limit,
            offset: page.offset,
        })
    }
}
