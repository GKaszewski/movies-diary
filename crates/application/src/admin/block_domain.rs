use domain::{
    errors::DomainError,
    models::{ModerationAction, ModerationActionKind},
    value_objects::{ModerationReason, RemoteDomain},
};

use crate::admin::{
    commands::BlockDomainCommand, deps::DomainBlocklistDeps, require_admin::require_admin,
};

pub async fn execute(
    deps: &DomainBlocklistDeps,
    cmd: BlockDomainCommand,
) -> Result<(), DomainError> {
    let admin = require_admin(deps.user.as_ref(), cmd.admin_id).await?;
    let domain = RemoteDomain::new(cmd.domain)?;
    let reason = ModerationReason::new(cmd.reason)?;
    let moderation = ModerationAction::taken_by(
        &admin,
        ModerationActionKind::DomainBlocked {
            domain: domain.clone(),
        },
        reason.clone(),
    )?;
    deps.blocklist
        .add_blocked_domain(&domain, reason.as_ref(), &moderation)
        .await
}
