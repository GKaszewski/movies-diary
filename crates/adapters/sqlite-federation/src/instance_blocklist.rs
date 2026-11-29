use async_trait::async_trait;
use chrono::Utc;
use domain::{
    errors::DomainError,
    models::{BlockedDomainInfo, ModerationAction},
    ports::InstanceBlocklistPort,
    value_objects::{ModerationReason, RemoteDomain},
};
use k_ap::DomainBlocklist;
use sqlite::persistence::{datetime_to_str, record_moderation_action};

use super::SqliteFederationRepository;
use crate::blocklist::{BLOCK_DOMAIN_SQL, UNBLOCK_DOMAIN_SQL};

fn db_err(e: impl std::fmt::Display) -> DomainError {
    tracing::error!("blocklist database error: {e}");
    DomainError::InfrastructureError("Database operation failed".into())
}

/// The Admin-facing side of the instance blocklist: every change commits together with
/// its Moderation Log entry (ADR-0017). k-ap reads the same table through `DomainBlocklist`.
#[async_trait]
impl InstanceBlocklistPort for SqliteFederationRepository {
    async fn get_blocked_domains(&self) -> Result<Vec<BlockedDomainInfo>, DomainError> {
        let domains = DomainBlocklist::get_blocked_domains(self)
            .await
            .map_err(db_err)?;
        Ok(domains
            .into_iter()
            .map(|d| BlockedDomainInfo {
                domain: d.domain,
                reason: d.reason,
                blocked_at: d.blocked_at,
            })
            .collect())
    }

    async fn add_blocked_domain(
        &self,
        domain: &RemoteDomain,
        reason: Option<&ModerationReason>,
        moderation: &ModerationAction,
    ) -> Result<(), DomainError> {
        let mut tx = self.pool.begin().await.map_err(db_err)?;
        sqlx::query(BLOCK_DOMAIN_SQL)
            .bind(domain.value())
            .bind(reason.map(|r| r.value()))
            .bind(datetime_to_str(&Utc::now().naive_utc()))
            .execute(&mut *tx)
            .await
            .map_err(db_err)?;
        record_moderation_action(&mut tx, moderation).await?;
        tx.commit().await.map_err(db_err)
    }

    async fn remove_blocked_domain(
        &self,
        domain: &RemoteDomain,
        moderation: &ModerationAction,
    ) -> Result<(), DomainError> {
        let mut tx = self.pool.begin().await.map_err(db_err)?;
        sqlx::query(UNBLOCK_DOMAIN_SQL)
            .bind(domain.value())
            .execute(&mut *tx)
            .await
            .map_err(db_err)?;
        record_moderation_action(&mut tx, moderation).await?;
        tx.commit().await.map_err(db_err)
    }
}
