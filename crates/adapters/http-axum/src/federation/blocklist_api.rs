use crate::extractors::AdminApiUser;
use crate::extractors::{Body, Params, PathId};
use crate::{errors::ApiError, extractors::AuthenticatedUser, state::AppState};
use api_types::ActorUrlRequest;
use api_types::{
    AddBlockedDomainRequest, BlockedActorResponse, BlockedDomainResponse, ModerationReasonParams,
};
use application::admin::{
    block_domain,
    commands::{BlockDomainCommand, UnblockDomainCommand},
    list_blocked_domains,
    queries::ListBlockedDomainsQuery,
    unblock_domain,
};
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use domain::value_objects::{InstanceIdentity, SocialActor};

fn social_actor_to_blocked_dto(
    actor: SocialActor,
    instance: &InstanceIdentity,
) -> BlockedActorResponse {
    BlockedActorResponse {
        url: instance.actor_url_of(&actor.identity),
        handle: actor.handle,
        display_name: actor.display_name,
        avatar_url: actor.avatar_url,
    }
}

#[utoipa::path(
    get, path = "/api/v1/admin/blocked-domains",
    responses(
        (status = 200, body = Vec<BlockedDomainResponse>),
        (status = 401, description = "Unauthorized", body = api_types::ErrorResponse),
        (status = 403, description = "Forbidden - admin only", body = api_types::ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_blocked_domains_admin(
    State(state): State<AppState>,
    AdminApiUser(admin_id): AdminApiUser,
) -> Result<Json<Vec<BlockedDomainResponse>>, ApiError> {
    let domains = list_blocked_domains::execute(
        &state.app_ctx.deps.admin.domain_blocklist,
        ListBlockedDomainsQuery {
            admin_id: admin_id.value(),
        },
    )
    .await?;
    Ok(Json(
        domains
            .into_iter()
            .map(|d| BlockedDomainResponse {
                domain: d.domain,
                reason: d.reason,
                blocked_at: d.blocked_at,
            })
            .collect(),
    ))
}

#[utoipa::path(
    post, path = "/api/v1/admin/blocked-domains",
    request_body = AddBlockedDomainRequest,
    responses(
        (status = 201, description = "Domain blocked"),
        (status = 400, description = "Not a domain name, or reason too long", body = api_types::ErrorResponse),
        (status = 401, description = "Unauthorized", body = api_types::ErrorResponse),
        (status = 403, description = "Forbidden - admin only", body = api_types::ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn add_blocked_domain_admin(
    State(state): State<AppState>,
    AdminApiUser(admin_id): AdminApiUser,
    Body(body): Body<AddBlockedDomainRequest>,
) -> Result<impl IntoResponse, ApiError> {
    block_domain::execute(
        &state.app_ctx.deps.admin.domain_blocklist,
        BlockDomainCommand {
            admin_id: admin_id.value(),
            domain: body.domain,
            reason: body.reason,
        },
    )
    .await?;
    Ok(StatusCode::CREATED)
}

#[utoipa::path(
    delete, path = "/api/v1/admin/blocked-domains/{domain}",
    params(("domain" = String, Path, description = "Domain to unblock"), ModerationReasonParams),
    responses(
        (status = 204, description = "Domain unblocked"),
        (status = 400, description = "Not a domain name, or reason too long", body = api_types::ErrorResponse),
        (status = 401, description = "Unauthorized", body = api_types::ErrorResponse),
        (status = 403, description = "Forbidden - admin only", body = api_types::ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn remove_blocked_domain_admin(
    State(state): State<AppState>,
    AdminApiUser(admin_id): AdminApiUser,
    PathId(domain): PathId<String>,
    Params(params): Params<ModerationReasonParams>,
) -> Result<impl IntoResponse, ApiError> {
    unblock_domain::execute(
        &state.app_ctx.deps.admin.domain_blocklist,
        UnblockDomainCommand {
            admin_id: admin_id.value(),
            domain,
            reason: params.reason,
        },
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post, path = "/api/v1/social/block",
    request_body = ActorUrlRequest,
    responses(
        (status = 204, description = "Actor blocked"),
        (status = 401, description = "Unauthorized", body = api_types::ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn block_actor_api(
    State(state): State<AppState>,
    user: AuthenticatedUser,
    Body(body): Body<ActorUrlRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let instance = state.app_ctx.instance.clone();
    application::social::execute::execute_command(
        &state.app_ctx.deps.social.command,
        application::social::commands::SocialCmd::Block {
            blocker_id: user.0.value(),
            target: instance.identify(&body.actor_url),
        },
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post, path = "/api/v1/social/unblock",
    request_body = ActorUrlRequest,
    responses(
        (status = 204, description = "Actor unblocked"),
        (status = 401, description = "Unauthorized", body = api_types::ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn unblock_actor_api(
    State(state): State<AppState>,
    user: AuthenticatedUser,
    Body(body): Body<ActorUrlRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let instance = state.app_ctx.instance.clone();
    application::social::execute::execute_command(
        &state.app_ctx.deps.social.command,
        application::social::commands::SocialCmd::Unblock {
            blocker_id: user.0.value(),
            target: instance.identify(&body.actor_url),
        },
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get, path = "/api/v1/social/blocked",
    responses(
        (status = 200, body = Vec<BlockedActorResponse>),
        (status = 401, description = "Unauthorized", body = api_types::ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_blocked_actors_api(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<Vec<BlockedActorResponse>>, ApiError> {
    let instance = state.app_ctx.instance.clone();
    let identities =
        application::social::get_blocked::execute(&state.app_ctx.deps.social.query, user.0.value())
            .await?;
    Ok(Json(
        identities
            .into_iter()
            .map(|a| social_actor_to_blocked_dto(a, &instance))
            .collect(),
    ))
}

#[cfg(test)]
mod tests;
