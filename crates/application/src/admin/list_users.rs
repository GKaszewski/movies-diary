use domain::{
    errors::DomainError,
    models::{
        AdminUserSummary,
        collections::{PageParams, Paginated},
    },
};

use crate::admin::{deps::ListUsersDeps, queries::ListUsersQuery, require_admin::require_admin};

pub async fn execute(
    deps: &ListUsersDeps,
    query: ListUsersQuery,
) -> Result<Paginated<AdminUserSummary>, DomainError> {
    require_admin(deps.user.as_ref(), query.admin_id).await?;
    let page = PageParams::new(query.limit, query.offset)?;
    let search = query
        .search
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty());
    deps.admin_users
        .list_users_for_admin(search.as_deref(), &page)
        .await
}
