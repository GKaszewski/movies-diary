use crate::{
    models::UserRole,
    value_objects::{Email, UserId, Username},
};

/// A local account as an Admin sees it, private fields included.
#[derive(Clone, Debug)]
pub struct AdminUserSummary {
    pub user_id: UserId,
    pub username: Username,
    pub email: Email,
    pub role: UserRole,
    pub joined_at: String,
    pub review_count: u64,
}
