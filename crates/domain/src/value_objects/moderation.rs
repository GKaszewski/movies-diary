use crate::errors::DomainError;

/// An Admin's free-text explanation of a Moderation Action. Blank input means no reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModerationReason(String);

impl ModerationReason {
    const MAX_LENGTH: usize = 500;

    pub fn new(raw: Option<String>) -> Result<Option<Self>, DomainError> {
        let Some(raw) = raw else { return Ok(None) };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        if trimmed.chars().count() > Self::MAX_LENGTH {
            return Err(DomainError::ValidationError(format!(
                "Reason exceeds {} characters",
                Self::MAX_LENGTH
            )));
        }
        Ok(Some(Self(trimmed.to_string())))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

/// A remote server's host name, as blocked instance-wide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteDomain(String);

impl RemoteDomain {
    const MAX_LENGTH: usize = 253;

    pub fn new(raw: String) -> Result<Self, DomainError> {
        let domain = raw.trim().to_lowercase();
        let is_host_name = !domain.is_empty()
            && domain.len() <= Self::MAX_LENGTH
            && domain
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == ':');
        if !is_host_name {
            return Err(DomainError::ValidationError(format!(
                "'{}' is not a domain name",
                raw.trim()
            )));
        }
        Ok(Self(domain))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}
