use domain::{
    errors::DomainError,
    models::{ModerationAction, ModerationActionKind},
    value_objects::{ModerationReason, RemoteDomain},
};

use crate::admin::{
    commands::UnblockDomainCommand, deps::DomainBlocklistDeps, require_admin::require_admin,
};

pub async fn execute(
    deps: &DomainBlocklistDeps,
    cmd: UnblockDomainCommand,
) -> Result<(), DomainError> {
    let admin = require_admin(deps.user.as_ref(), cmd.admin_id).await?;
    let domain = RemoteDomain::new(cmd.domain)?;
    let moderation = ModerationAction::taken_by(
        &admin,
        ModerationActionKind::DomainUnblocked {
            domain: domain.clone(),
        },
        ModerationReason::new(cmd.reason)?,
    )?;
    deps.blocklist
        .remove_blocked_domain(&domain, &moderation)
        .await
}
