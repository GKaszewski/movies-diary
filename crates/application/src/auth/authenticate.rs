use domain::{errors::DomainError, models::User};

use crate::auth::deps::AuthenticateDeps;

/// The token's live account. Returned whole so callers (e.g. admin checks)
/// don't look the same user up again.
pub async fn execute(deps: &AuthenticateDeps, token: &str) -> Result<User, DomainError> {
    let user_id = deps.auth.validate_token(token).await?;
    deps.user
        .find_by_id(&user_id)
        .await?
        .ok_or_else(|| DomainError::Unauthorized("account is not active".into()))
}
