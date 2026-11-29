use domain::{errors::DomainError, models::BlockedDomainInfo};

use crate::admin::{
    deps::DomainBlocklistDeps, queries::ListBlockedDomainsQuery, require_admin::require_admin,
};

pub async fn execute(
    deps: &DomainBlocklistDeps,
    query: ListBlockedDomainsQuery,
) -> Result<Vec<BlockedDomainInfo>, DomainError> {
    require_admin(deps.user.as_ref(), query.admin_id).await?;
    deps.blocklist.get_blocked_domains().await
}
