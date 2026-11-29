use async_trait::async_trait;

use crate::{
    errors::DomainError,
    models::{
        AdminUserSummary, ModerationAction,
        collections::{PageParams, Paginated},
    },
};

/// Reads the Moderation Log. Entries are written by the action they record, never on their own.
#[async_trait]
pub trait ModerationLogQuery: Send + Sync {
    async fn list_moderation_actions(
        &self,
        page: &PageParams,
    ) -> Result<Paginated<ModerationAction>, DomainError>;
}

#[async_trait]
pub trait AdminUserQuery: Send + Sync {
    /// Active local accounts, the service actor excluded, newest first.
    async fn list_users_for_admin(
        &self,
        username_search: Option<&str>,
        page: &PageParams,
    ) -> Result<Paginated<AdminUserSummary>, DomainError>;
}
