use chrono::NaiveDateTime;

use crate::{
    errors::DomainError,
    models::{User, UserRole},
    value_objects::{
        ModerationActionId, ModerationReason, MovieTitle, RemoteDomain, UserId, Username,
    },
};

/// What an Admin did and to whom. Targets are kept as text so the record outlives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModerationActionKind {
    ReviewRemoved {
        author: Username,
        movie_title: MovieTitle,
    },
    AccountDeleted {
        username: Username,
    },
    DomainBlocked {
        domain: RemoteDomain,
    },
    DomainUnblocked {
        domain: RemoteDomain,
    },
}

impl ModerationActionKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ReviewRemoved { .. } => "review_removed",
            Self::AccountDeleted { .. } => "account_deleted",
            Self::DomainBlocked { .. } => "domain_blocked",
            Self::DomainUnblocked { .. } => "domain_unblocked",
        }
    }
}

/// One entry of the Moderation Log.
#[derive(Clone, Debug)]
pub struct ModerationAction {
    id: ModerationActionId,
    taken_at: NaiveDateTime,
    admin_id: UserId,
    admin_username: Username,
    kind: ModerationActionKind,
    reason: Option<ModerationReason>,
}

pub struct PersistedModerationAction {
    pub id: ModerationActionId,
    pub taken_at: NaiveDateTime,
    pub admin_id: UserId,
    pub admin_username: Username,
    pub kind: ModerationActionKind,
    pub reason: Option<ModerationReason>,
}

// Construction
impl ModerationAction {
    /// Records an action taken now by `admin`; only an Admin can take one.
    pub fn taken_by(
        admin: &User,
        kind: ModerationActionKind,
        reason: Option<ModerationReason>,
    ) -> Result<Self, DomainError> {
        if !matches!(admin.role(), UserRole::Admin) {
            return Err(DomainError::Forbidden("admin only".into()));
        }
        Ok(Self {
            id: ModerationActionId::generate(),
            taken_at: chrono::Utc::now().naive_utc(),
            admin_id: admin.id().clone(),
            admin_username: admin.username().clone(),
            kind,
            reason,
        })
    }

    pub fn from_persistence(row: PersistedModerationAction) -> Self {
        Self {
            id: row.id,
            taken_at: row.taken_at,
            admin_id: row.admin_id,
            admin_username: row.admin_username,
            kind: row.kind,
            reason: row.reason,
        }
    }
}

// Queries
impl ModerationAction {
    pub fn id(&self) -> &ModerationActionId {
        &self.id
    }
    pub fn taken_at(&self) -> &NaiveDateTime {
        &self.taken_at
    }
    pub fn admin_id(&self) -> &UserId {
        &self.admin_id
    }
    pub fn admin_username(&self) -> &Username {
        &self.admin_username
    }
    pub fn kind(&self) -> &ModerationActionKind {
        &self.kind
    }
    pub fn reason(&self) -> Option<&ModerationReason> {
        self.reason.as_ref()
    }
}
