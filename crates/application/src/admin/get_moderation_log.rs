use domain::{
    errors::DomainError,
    models::{
        ModerationAction,
        collections::{PageParams, Paginated},
    },
};

use crate::admin::{
    deps::GetModerationLogDeps, queries::GetModerationLogQuery, require_admin::require_admin,
};

pub async fn execute(
    deps: &GetModerationLogDeps,
    query: GetModerationLogQuery,
) -> Result<Paginated<ModerationAction>, DomainError> {
    require_admin(deps.user.as_ref(), query.admin_id).await?;
    let page = PageParams::new(query.limit, query.offset)?;
    deps.moderation_log.list_moderation_actions(&page).await
}
