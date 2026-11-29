use domain::{
    errors::DomainError,
    models::{ModerationAction, ModerationActionKind, PersistedModerationAction},
    value_objects::{
        ModerationActionId, ModerationReason, MovieTitle, RemoteDomain, UserId, Username,
    },
};

use crate::shared::{parse_datetime, parse_uuid};

#[derive(sqlx::FromRow)]
pub(super) struct ModerationLogRow {
    id: String,
    taken_at: String,
    admin_user_id: String,
    admin_username: String,
    action: String,
    target_username: Option<String>,
    target_movie_title: Option<String>,
    target_domain: Option<String>,
    reason: Option<String>,
}

fn required(column: Option<String>, name: &str) -> Result<String, DomainError> {
    column.ok_or_else(|| {
        DomainError::InfrastructureError(format!("moderation_log.{name} is missing"))
    })
}

struct Target {
    username: Option<String>,
    movie_title: Option<String>,
    domain: Option<String>,
}

impl Target {
    fn username(self) -> Result<Username, DomainError> {
        Username::new(required(self.username, "target_username")?)
    }

    fn domain(self) -> Result<RemoteDomain, DomainError> {
        RemoteDomain::new(required(self.domain, "target_domain")?)
    }

    fn into_kind(self, action: &str) -> Result<ModerationActionKind, DomainError> {
        match action {
            "review_removed" => Ok(ModerationActionKind::ReviewRemoved {
                movie_title: MovieTitle::new(required(
                    self.movie_title.clone(),
                    "target_movie_title",
                )?)?,
                author: self.username()?,
            }),
            "account_deleted" => Ok(ModerationActionKind::AccountDeleted {
                username: self.username()?,
            }),
            "domain_blocked" => Ok(ModerationActionKind::DomainBlocked {
                domain: self.domain()?,
            }),
            "domain_unblocked" => Ok(ModerationActionKind::DomainUnblocked {
                domain: self.domain()?,
            }),
            other => Err(DomainError::InfrastructureError(format!(
                "unknown moderation action '{other}'"
            ))),
        }
    }
}

impl ModerationLogRow {
    pub(super) fn into_domain(self) -> Result<ModerationAction, DomainError> {
        let target = Target {
            username: self.target_username,
            movie_title: self.target_movie_title,
            domain: self.target_domain,
        };
        Ok(ModerationAction::from_persistence(
            PersistedModerationAction {
                id: ModerationActionId::from_uuid(parse_uuid(&self.id)?),
                taken_at: parse_datetime(&self.taken_at)?,
                admin_id: UserId::from_uuid(parse_uuid(&self.admin_user_id)?),
                admin_username: Username::new(self.admin_username)?,
                kind: target.into_kind(&self.action)?,
                reason: ModerationReason::new(self.reason)?,
            },
        ))
    }
}
