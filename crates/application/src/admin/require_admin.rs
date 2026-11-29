use domain::{
    errors::DomainError,
    models::{User, UserRole},
    ports::UserRepository,
    value_objects::UserId,
};
use uuid::Uuid;

/// The single policy point for the admin use cases: the actor must be an active Admin.
pub(crate) async fn require_admin(
    users: &dyn UserRepository,
    actor_id: Uuid,
) -> Result<User, DomainError> {
    let actor = users
        .find_by_id(&UserId::from_uuid(actor_id))
        .await?
        .ok_or_else(|| DomainError::Unauthorized("account is not active".into()))?;
    if !matches!(actor.role(), UserRole::Admin) {
        return Err(DomainError::Forbidden("admin only".into()));
    }
    Ok(actor)
}
