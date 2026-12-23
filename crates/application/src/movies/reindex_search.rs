use async_trait::async_trait;
use domain::{
    errors::DomainError,
    events::DomainEvent,
    models::{IndexableDocument, MovieFilter, collections::PageParams},
    ports::EventHandler,
};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::movies::deps::ReindexSearchDeps;

const BATCH_SIZE: u32 = 500;

pub struct ReindexResult {
    pub movies_indexed: u64,
    pub persons_indexed: u64,
    pub persons_backfilled: u64,
}

pub async fn execute(deps: &ReindexSearchDeps) -> Result<ReindexResult, DomainError> {
    let movies_indexed = reindex_movies(deps).await?;
    let persons_backfilled = backfill_persons(deps).await?;
    let persons_indexed = reindex_persons(deps).await?;

    Ok(ReindexResult {
        movies_indexed,
        persons_indexed,
        persons_backfilled,
    })
}

async fn reindex_movies(deps: &ReindexSearchDeps) -> Result<u64, DomainError> {
    let mut count: u64 = 0;
    let mut offset: u32 = 0;
    loop {
        let page = deps
            .movie_query
            .list_movies(
                &PageParams {
                    limit: BATCH_SIZE,
                    offset,
                },
                &MovieFilter::default(),
            )
            .await?;

        let page_len = page.items.len() as u32;
        let mut docs = Vec::with_capacity(page.items.len());
        for summary in page.items {
            let id = summary.movie.id().clone();
            let profile = deps.movie_profile.get_by_movie_id(&id).await?;
            docs.push(IndexableDocument::Movie {
                id,
                movie: Box::new(summary.movie),
                profile: profile.map(Box::new),
            });
        }
        count += index_page(deps, docs).await;

        if page_len < BATCH_SIZE {
            break;
        }
        offset += BATCH_SIZE;
        tokio::task::yield_now().await;
    }
    Ok(count)
}

async fn backfill_persons(deps: &ReindexSearchDeps) -> Result<u64, DomainError> {
    let mut total = 0u64;
    loop {
        let (count, has_more) = deps
            .person_command
            .backfill_from_credits_batch(BATCH_SIZE)
            .await?;
        total += count;
        if !has_more {
            break;
        }
        tokio::task::yield_now().await;
    }
    Ok(total)
}

async fn reindex_persons(deps: &ReindexSearchDeps) -> Result<u64, DomainError> {
    let mut count: u64 = 0;
    let mut offset: u32 = 0;
    loop {
        let persons = deps.person_query.list_page(BATCH_SIZE, offset).await?;

        let page_len = persons.len() as u32;
        let docs = persons
            .into_iter()
            .map(|person| IndexableDocument::Person {
                id: person.id().clone(),
                person: Box::new(person),
            })
            .collect();
        count += index_page(deps, docs).await;

        if page_len < BATCH_SIZE {
            break;
        }
        offset += BATCH_SIZE;
        tokio::task::yield_now().await;
    }
    Ok(count)
}

/// Indexes a page in one batch. If the batch fails, retries one document at a
/// time so a single bad document is logged and skipped rather than losing the
/// whole page. Returns how many documents were processed.
async fn index_page(deps: &ReindexSearchDeps, docs: Vec<IndexableDocument>) -> u64 {
    let n = docs.len() as u64;
    if let Err(e) = deps.search_command.index_many(&docs).await {
        tracing::warn!("reindex batch failed, retrying documents one by one: {e}");
        for doc in &docs {
            if let Err(e) = deps.search_command.index(doc).await {
                tracing::warn!("reindex document failed: {e}");
            }
        }
    }
    n
}

pub struct SearchReindexHandler {
    deps: ReindexSearchDeps,
    running: AtomicBool,
}

impl SearchReindexHandler {
    pub fn new(deps: ReindexSearchDeps) -> Self {
        Self {
            deps,
            running: AtomicBool::new(false),
        }
    }
}

#[async_trait]
impl EventHandler for SearchReindexHandler {
    fn name(&self) -> &'static str {
        "search_reindex"
    }

    async fn handle(&self, event: &DomainEvent) -> Result<(), DomainError> {
        if !matches!(event, DomainEvent::SearchReindexRequested) {
            return Ok(());
        }

        if self.running.swap(true, Ordering::SeqCst) {
            tracing::info!("search reindex already running, skipping");
            return Ok(());
        }

        tracing::info!("search reindex started");
        let result = execute(&self.deps).await;
        self.running.store(false, Ordering::SeqCst);

        let r = result?;
        if r.persons_backfilled > 0 {
            tracing::info!(
                backfilled = r.persons_backfilled,
                "backfilled missing persons from credits"
            );
        }
        tracing::info!(
            movies_indexed = r.movies_indexed,
            persons_indexed = r.persons_indexed,
            "search reindex completed"
        );
        Ok(())
    }
}
