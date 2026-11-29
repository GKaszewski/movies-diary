use async_trait::async_trait;
use domain::{
    errors::DomainError,
    models::{
        AdminUserSummary, UserRole,
        collections::{PageParams, Paginated},
    },
    ports::AdminUserQuery,
    value_objects::{Email, SERVICE_ACTOR_UUID, UserId, Username},
};
use sqlx::SqlitePool;

use crate::shared::{map_sqlx_error, parse_uuid};

/// Active local accounts other than the service actor, optionally narrowed by username.
const ADMIN_USERS_FILTER: &str = "u.deleted_at IS NULL AND u.id != ?1
     AND (?2 IS NULL OR instr(lower(u.username), ?2) > 0)";

#[derive(sqlx::FromRow)]
struct AdminUserRow {
    id: String,
    username: String,
    email: String,
    role: String,
    created_at: String,
    review_count: i64,
}

impl AdminUserRow {
    fn into_domain(self) -> Result<AdminUserSummary, DomainError> {
        Ok(AdminUserSummary {
            user_id: UserId::from_uuid(parse_uuid(&self.id)?),
            username: Username::new(self.username)?,
            email: Email::new(self.email)?,
            role: match self.role.as_str() {
                "admin" => UserRole::Admin,
                _ => UserRole::Standard,
            },
            joined_at: self.created_at,
            review_count: self.review_count as u64,
        })
    }
}

pub struct SqliteAdminUserQuery {
    pool: SqlitePool,
}

impl SqliteAdminUserQuery {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AdminUserQuery for SqliteAdminUserQuery {
    async fn list_users_for_admin(
        &self,
        username_search: Option<&str>,
        page: &PageParams,
    ) -> Result<Paginated<AdminUserSummary>, DomainError> {
        let service_actor = SERVICE_ACTOR_UUID.to_string();
        let total_count: i64 = sqlx::query_scalar(&format!(
            "SELECT COUNT(*) FROM users u WHERE {ADMIN_USERS_FILTER}"
        ))
        .bind(&service_actor)
        .bind(username_search)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_error)?;
        let items = sqlx::query_as::<_, AdminUserRow>(&format!(
            "SELECT u.id, u.username, u.email, u.role, u.created_at,
                    (SELECT COUNT(*) FROM reviews r
                     WHERE r.user_id = u.id AND r.remote_actor_url IS NULL) AS review_count
             FROM users u
             WHERE {ADMIN_USERS_FILTER}
             ORDER BY u.created_at DESC
             LIMIT ?3 OFFSET ?4"
        ))
        .bind(&service_actor)
        .bind(username_search)
        .bind(page.limit as i64)
        .bind(page.offset as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?
        .into_iter()
        .map(AdminUserRow::into_domain)
        .collect::<Result<_, _>>()?;
        Ok(Paginated {
            items,
            total_count: total_count as u64,
            limit: page.limit,
            offset: page.offset,
        })
    }
}
