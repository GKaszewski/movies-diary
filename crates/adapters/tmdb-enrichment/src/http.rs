use std::time::Duration;

use domain::errors::DomainError;
use serde::de::DeserializeOwned;

/// The one TMDB API client: auth, timeouts and the IMDb→TMDB lookup. Both the
/// enrichment worker and the review-time metadata provider build on it.
pub struct TmdbHttp {
    api_key: String,
    client: reqwest::Client,
}

impl TmdbHttp {
    pub fn new(api_key: String) -> Self {
        let _ = rustls::crypto::ring::default_provider().install_default();
        Self {
            api_key,
            // A stalled TMDB connection must not hang the request or job
            // waiting on it.
            client: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(5))
                .timeout(Duration::from_secs(15))
                .build()
                .expect("reqwest client with static configuration"),
        }
    }

    /// GET `https://api.themoviedb.org/3{path}` with the API key and `extra`
    /// query parameters.
    pub async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        extra: &[(&str, &str)],
    ) -> Result<T, DomainError> {
        let infra = |e: reqwest::Error| DomainError::InfrastructureError(e.to_string());
        self.client
            .get(format!("https://api.themoviedb.org/3{path}"))
            .query(&[("api_key", self.api_key.as_str())])
            .query(extra)
            .send()
            .await
            .map_err(infra)?
            .error_for_status()
            .map_err(infra)?
            .json::<T>()
            .await
            .map_err(infra)
    }

    /// The TMDB movie id for an IMDb id (`tt…`).
    pub async fn find_movie_by_imdb(&self, imdb_id: &str) -> Result<u64, DomainError> {
        #[derive(serde::Deserialize)]
        struct FindResult {
            id: u64,
        }
        #[derive(serde::Deserialize)]
        struct FindResponse {
            movie_results: Vec<FindResult>,
        }
        let resp: FindResponse = self
            .get(
                &format!("/find/{imdb_id}"),
                &[("external_source", "imdb_id")],
            )
            .await?;
        resp.movie_results
            .into_iter()
            .next()
            .map(|r| r.id)
            .ok_or_else(|| DomainError::NotFound(format!("TMDB: no movie for {imdb_id}")))
    }
}
