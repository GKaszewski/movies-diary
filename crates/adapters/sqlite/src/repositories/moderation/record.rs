use domain::{
    errors::DomainError,
    models::{ModerationAction, ModerationActionKind},
};

use crate::shared::{datetime_to_str, map_sqlx_error};

struct Target<'a> {
    username: Option<&'a str>,
    movie_title: Option<&'a str>,
    domain: Option<&'a str>,
}

fn target_of(kind: &ModerationActionKind) -> Target<'_> {
    match kind {
        ModerationActionKind::ReviewRemoved {
            author,
            movie_title,
        } => Target {
            username: Some(author.value()),
            movie_title: Some(movie_title.value()),
            domain: None,
        },
        ModerationActionKind::AccountDeleted { username } => Target {
            username: Some(username.value()),
            movie_title: None,
            domain: None,
        },
        ModerationActionKind::DomainBlocked { domain }
        | ModerationActionKind::DomainUnblocked { domain } => Target {
            username: None,
            movie_title: None,
            domain: Some(domain.value()),
        },
    }
}

/// Appends `action` to the Moderation Log inside the caller's transaction, so the entry
/// commits or rolls back with the action it records (ADR-0017).
pub async fn record_moderation_action(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    action: &ModerationAction,
) -> Result<(), DomainError> {
    let target = target_of(action.kind());
    sqlx::query(
        "INSERT INTO moderation_log
             (id, taken_at, admin_user_id, admin_username, action,
              target_username, target_movie_title, target_domain, reason)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(action.id().value().to_string())
    .bind(datetime_to_str(action.taken_at()))
    .bind(action.admin_id().value().to_string())
    .bind(action.admin_username().value())
    .bind(action.kind().as_str())
    .bind(target.username)
    .bind(target.movie_title)
    .bind(target.domain)
    .bind(action.reason().map(|r| r.value()))
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}
