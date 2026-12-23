use domain::errors::DomainError;

use crate::TmdbHttp;

pub struct TmdbEnrichmentClient {
    pub(crate) http: TmdbHttp,
}

impl TmdbEnrichmentClient {
    pub fn from_config(config: &config::MetadataConfig) -> Result<Self, DomainError> {
        let api_key = config
            .tmdb_api_key
            .clone()
            .ok_or_else(|| DomainError::InfrastructureError("TMDB_API_KEY is not set".into()))?;
        Ok(Self {
            http: TmdbHttp::new(api_key),
        })
    }

    /// Accepts either `tmdb:<id>` or an IMDb id.
    pub(crate) async fn resolve_tmdb_id(&self, external_id: &str) -> Result<u64, DomainError> {
        if let Some(numeric) = external_id.strip_prefix("tmdb:") {
            return numeric.parse::<u64>().map_err(|_| {
                DomainError::InfrastructureError(format!("Invalid tmdb id: {numeric}"))
            });
        }
        self.http.find_movie_by_imdb(external_id).await
    }
}
