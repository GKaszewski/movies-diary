use async_trait::async_trait;

use super::store::InMemoryStore;
use crate::{
    errors::DomainError,
    models::{
        AdminUserSummary, BlockedDomainInfo, ModerationAction,
        collections::{PageParams, Paginated},
    },
    ports::{AdminUserQuery, InstanceBlocklistPort, ModerationLogQuery},
    value_objects::{ModerationReason, RemoteDomain},
};

fn paginate<T>(items: Vec<T>, page: &PageParams) -> Paginated<T> {
    let total_count = items.len() as u64;
    Paginated {
        items: items
            .into_iter()
            .skip(page.offset as usize)
            .take(page.limit as usize)
            .collect(),
        total_count,
        limit: page.limit,
        offset: page.offset,
    }
}

#[async_trait]
impl ModerationLogQuery for InMemoryStore {
    async fn list_moderation_actions(
        &self,
        page: &PageParams,
    ) -> Result<Paginated<ModerationAction>, DomainError> {
        let newest_first: Vec<_> = self
            .moderation_log
            .read()
            .unwrap()
            .iter()
            .rev()
            .cloned()
            .collect();
        Ok(paginate(newest_first, page))
    }
}

#[async_trait]
impl AdminUserQuery for InMemoryStore {
    async fn list_users_for_admin(
        &self,
        username_search: Option<&str>,
        page: &PageParams,
    ) -> Result<Paginated<AdminUserSummary>, DomainError> {
        let gone = self.tombstoned.read().unwrap();
        let reviews = self.reviews.read().unwrap();
        let mut users: Vec<_> = self
            .users
            .read()
            .unwrap()
            .values()
            .filter(|u| !gone.contains(&u.id().value()) && !u.id().is_service_actor())
            .filter(|u| username_search.is_none_or(|s| u.username().value().contains(s)))
            .map(|u| AdminUserSummary {
                user_id: u.id().clone(),
                username: u.username().clone(),
                email: u.email().clone(),
                role: u.role().clone(),
                joined_at: String::new(),
                review_count: reviews.values().filter(|r| r.user_id() == u.id()).count() as u64,
            })
            .collect();
        users.sort_by(|a, b| a.username.value().cmp(b.username.value()));
        Ok(paginate(users, page))
    }
}

#[async_trait]
impl InstanceBlocklistPort for InMemoryStore {
    async fn get_blocked_domains(&self) -> Result<Vec<BlockedDomainInfo>, DomainError> {
        Ok(self.blocked_domains.read().unwrap().clone())
    }

    async fn add_blocked_domain(
        &self,
        domain: &RemoteDomain,
        reason: Option<&ModerationReason>,
        moderation: &ModerationAction,
    ) -> Result<(), DomainError> {
        let mut blocked = self.blocked_domains.write().unwrap();
        blocked.retain(|d| d.domain != domain.value());
        blocked.push(BlockedDomainInfo {
            domain: domain.value().to_string(),
            reason: reason.map(|r| r.value().to_string()),
            blocked_at: String::new(),
        });
        drop(blocked);
        self.record_moderation(Some(moderation));
        Ok(())
    }

    async fn remove_blocked_domain(
        &self,
        domain: &RemoteDomain,
        moderation: &ModerationAction,
    ) -> Result<(), DomainError> {
        self.blocked_domains
            .write()
            .unwrap()
            .retain(|d| d.domain != domain.value());
        self.record_moderation(Some(moderation));
        Ok(())
    }
}
