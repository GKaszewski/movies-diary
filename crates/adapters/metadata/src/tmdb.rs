use async_trait::async_trait;
use domain::{
    errors::DomainError,
    models::MetadataSearchCriteria,
    value_objects::{ExternalMetadataId, MovieTitle, PosterUrl, ReleaseYear},
};
use serde::Deserialize;

use crate::{MetadataProvider, ProviderMovie};

pub(crate) struct TmdbProvider {
    http: tmdb_enrichment::TmdbHttp,
}

impl TmdbProvider {
    pub(crate) fn new(api_key: String) -> Self {
        Self {
            http: tmdb_enrichment::TmdbHttp::new(api_key),
        }
    }

    fn poster_url(&self, path: &str) -> Option<PosterUrl> {
        if path.is_empty() || path == "null" {
            return None;
        }
        PosterUrl::new(format!("https://image.tmdb.org/t/p/w500{}", path)).ok()
    }

    async fn fetch_details(&self, tmdb_id: u64) -> Result<ProviderMovie, DomainError> {
        #[derive(Deserialize)]
        struct CrewMember {
            job: String,
            name: String,
        }
        #[derive(Deserialize)]
        struct Credits {
            crew: Vec<CrewMember>,
        }
        #[derive(Deserialize)]
        struct Details {
            imdb_id: Option<String>,
            title: String,
            release_date: String,
            poster_path: Option<String>,
            credits: Credits,
        }

        let d: Details = self
            .http
            .get(
                &format!("/movie/{tmdb_id}"),
                &[("append_to_response", "credits")],
            )
            .await?;

        let year: u16 = d
            .release_date
            .split('-')
            .next()
            .and_then(|y| y.parse().ok())
            .ok_or_else(|| {
                DomainError::InfrastructureError(format!(
                    "Unparseable release_date: {}",
                    d.release_date
                ))
            })?;

        let raw_id = d
            .imdb_id
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("tmdb:{}", tmdb_id));

        let imdb_id = ExternalMetadataId::new(raw_id)
            .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;
        let title = MovieTitle::new(d.title)
            .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;
        let release_year =
            ReleaseYear::new(year).map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        let director = d
            .credits
            .crew
            .into_iter()
            .find(|c| c.job == "Director")
            .map(|c| c.name);

        let poster_url = d.poster_path.as_deref().and_then(|p| self.poster_url(p));

        Ok(ProviderMovie {
            imdb_id,
            title,
            release_year,
            director,
            poster_url,
        })
    }
}

#[async_trait]
impl MetadataProvider for TmdbProvider {
    async fn fetch(&self, criteria: &MetadataSearchCriteria) -> Result<ProviderMovie, DomainError> {
        let tmdb_id: u64 = match criteria {
            MetadataSearchCriteria::ImdbId(id) => self.http.find_movie_by_imdb(id.value()).await?,
            MetadataSearchCriteria::Title { title, year } => {
                #[derive(Deserialize)]
                struct SearchResult {
                    id: u64,
                }
                #[derive(Deserialize)]
                struct SearchResponse {
                    results: Vec<SearchResult>,
                }
                let mut extra = vec![("query", title.value())];
                let year_str;
                if let Some(y) = year {
                    year_str = y.value().to_string();
                    extra.push(("year", year_str.as_str()));
                }
                let resp: SearchResponse = self.http.get("/search/movie", &extra).await?;
                resp.results
                    .into_iter()
                    .next()
                    .ok_or_else(|| {
                        DomainError::NotFound(format!("TMDB: no results for '{}'", title.value()))
                    })?
                    .id
            }
        };

        self.fetch_details(tmdb_id).await
    }
}
