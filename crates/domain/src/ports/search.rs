use async_trait::async_trait;

use crate::{
    errors::DomainError,
    models::{EntityType, IndexableDocument, SearchQuery, SearchResults},
};

#[async_trait]
pub trait SearchPort: Send + Sync {
    async fn search(&self, query: &SearchQuery) -> Result<SearchResults, DomainError>;
}

#[async_trait]
pub trait SearchCommand: Send + Sync {
    async fn index(&self, doc: &IndexableDocument) -> Result<(), DomainError>;
    async fn remove(&self, entity_type: EntityType, id: &str) -> Result<(), DomainError>;

    /// Index several documents. Adapters that can should do it as one unit of
    /// work; the default just indexes them one by one.
    async fn index_many(&self, docs: &[IndexableDocument]) -> Result<(), DomainError> {
        for doc in docs {
            self.index(doc).await?;
        }
        Ok(())
    }

    async fn remove_many(
        &self,
        entity_type: EntityType,
        ids: &[String],
    ) -> Result<(), DomainError> {
        for id in ids {
            self.remove(entity_type, id).await?;
        }
        Ok(())
    }
}
