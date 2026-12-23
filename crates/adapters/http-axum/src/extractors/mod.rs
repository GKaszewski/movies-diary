mod json;
pub use json::{Body, MalformedRequest, Params, PathId, Upload};

use application::auth::authenticate;
use axum::{
    extract::{FromRef, FromRequestParts},
    http::{StatusCode, header, header::AUTHORIZATION, request::Parts},
    response::{IntoResponse, Redirect},
};
use domain::{errors::DomainError, models::User, value_objects::UserId};

use crate::{errors::ApiError, state::AppState};

/// The bearer token's live account; the one lookup every API auth extractor shares.
async fn bearer_user(parts: &Parts, state: &AppState) -> Result<User, ApiError> {
    let token = parts
        .headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| {
            ApiError(DomainError::Unauthorized(
                "Missing or invalid auth token".into(),
            ))
        })?;
    Ok(authenticate::execute(&state.app_ctx.deps.auth.authenticate, token).await?)
}

/// The session cookie's live account; the one lookup every HTML auth extractor
/// shares. No cookie or a rejected one redirects to login.
async fn cookie_user(
    parts: &Parts,
    state: &AppState,
) -> Result<User, Box<axum::response::Response>> {
    let token = extract_token_from_cookie(parts)
        .ok_or_else(|| Box::new(Redirect::to("/login").into_response()))?;
    authenticate::execute(&state.app_ctx.deps.auth.authenticate, &token)
        .await
        .map_err(|e| {
            Box::new(match e {
                DomainError::InfrastructureError(_) => {
                    StatusCode::INTERNAL_SERVER_ERROR.into_response()
                }
                _ => Redirect::to("/login").into_response(),
            })
        })
}

pub struct AuthenticatedUser(pub UserId);

impl<S> FromRequestParts<S> for AuthenticatedUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let user = bearer_user(parts, &AppState::from_ref(state)).await?;
        Ok(AuthenticatedUser(user.id().clone()))
    }
}

pub struct OptionalCookieUser(pub Option<UserId>);
pub struct RequiredCookieUser(pub UserId);

fn extract_token_from_cookie(parts: &Parts) -> Option<String> {
    parts
        .headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|cookies| {
            cookies
                .split(';')
                .find_map(|c| c.trim().strip_prefix("token=").map(str::to_string))
        })
}

impl<S> FromRequestParts<S> for OptionalCookieUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);
        let Some(token) = extract_token_from_cookie(parts) else {
            return Ok(OptionalCookieUser(None));
        };
        let user_id =
            match authenticate::execute(&app_state.app_ctx.deps.auth.authenticate, &token).await {
                Ok(user) => Some(user.id().clone()),
                Err(e) => {
                    if e.is_transient() {
                        tracing::warn!("authenticate failed, treating as anonymous: {e:?}");
                    }
                    None
                }
            };
        Ok(OptionalCookieUser(user_id))
    }
}

impl<S> FromRequestParts<S> for RequiredCookieUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = axum::response::Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let user = cookie_user(parts, &AppState::from_ref(state))
            .await
            .map_err(|r| *r)?;
        Ok(RequiredCookieUser(user.id().clone()))
    }
}

pub struct AdminApiUser(pub UserId);

impl<S> FromRequestParts<S> for AdminApiUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let user = bearer_user(parts, &AppState::from_ref(state)).await?;
        if user.is_admin() {
            Ok(AdminApiUser(user.id().clone()))
        } else {
            Err(ApiError(DomainError::Forbidden("admin only".into())))
        }
    }
}

pub struct AdminUser(pub UserId);

impl<S> FromRequestParts<S> for AdminUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = axum::response::Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let user = cookie_user(parts, &AppState::from_ref(state))
            .await
            .map_err(|r| *r)?;
        if user.is_admin() {
            Ok(AdminUser(user.id().clone()))
        } else {
            Err(StatusCode::FORBIDDEN.into_response())
        }
    }
}
