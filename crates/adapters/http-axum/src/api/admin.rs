use api_types::{
    AdminUserDto, AdminUsersQueryParams, AdminUsersResponse, ModerationActionDto,
    ModerationLogQueryParams, ModerationLogResponse,
};
use application::admin::{
    get_moderation_log, list_users,
    queries::{GetModerationLogQuery, ListUsersQuery},
};
use axum::{Json, extract::State};
use domain::models::{AdminUserSummary, ModerationAction, ModerationActionKind};

use crate::extractors::{AdminApiUser, Params};
use crate::{errors::ApiError, state::AppState};

fn admin_user_dto(user: AdminUserSummary) -> AdminUserDto {
    AdminUserDto {
        id: user.user_id.value(),
        username: user.username.value().to_string(),
        email: user.email.value().to_string(),
        role: user.role.as_str().to_string(),
        joined_at: user.joined_at,
        review_count: user.review_count,
    }
}

fn moderation_action_dto(action: ModerationAction) -> ModerationActionDto {
    let (target_username, target_movie_title, target_domain) = match action.kind() {
        ModerationActionKind::ReviewRemoved {
            author,
            movie_title,
        } => (
            Some(author.value().to_string()),
            Some(movie_title.value().to_string()),
            None,
        ),
        ModerationActionKind::AccountDeleted { username } => {
            (Some(username.value().to_string()), None, None)
        }
        ModerationActionKind::DomainBlocked { domain }
        | ModerationActionKind::DomainUnblocked { domain } => {
            (None, None, Some(domain.value().to_string()))
        }
    };
    ModerationActionDto {
        id: action.id().value(),
        taken_at: action.taken_at().and_utc().to_rfc3339(),
        admin_id: action.admin_id().value(),
        admin_username: action.admin_username().value().to_string(),
        action: action.kind().as_str().to_string(),
        target_username,
        target_movie_title,
        target_domain,
        reason: action.reason().map(|r| r.value().to_string()),
    }
}

#[utoipa::path(
    get, path = "/api/v1/admin/users",
    params(AdminUsersQueryParams),
    responses(
        (status = 200, body = AdminUsersResponse),
        (status = 400, description = "Invalid query", body = api_types::ErrorResponse),
        (status = 401, description = "Unauthorized", body = api_types::ErrorResponse),
        (status = 403, description = "Forbidden - admin only", body = api_types::ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_admin_users(
    State(state): State<AppState>,
    AdminApiUser(admin_id): AdminApiUser,
    Params(params): Params<AdminUsersQueryParams>,
) -> Result<Json<AdminUsersResponse>, ApiError> {
    let page = list_users::execute(
        &state.app_ctx.deps.admin.list_users,
        ListUsersQuery {
            admin_id: admin_id.value(),
            search: params.search,
            limit: params.limit,
            offset: params.offset,
        },
    )
    .await?;
    Ok(Json(AdminUsersResponse {
        items: page.items.into_iter().map(admin_user_dto).collect(),
        total_count: page.total_count,
        limit: page.limit,
        offset: page.offset,
    }))
}

#[utoipa::path(
    get, path = "/api/v1/admin/moderation-log",
    params(ModerationLogQueryParams),
    responses(
        (status = 200, body = ModerationLogResponse),
        (status = 400, description = "Invalid query", body = api_types::ErrorResponse),
        (status = 401, description = "Unauthorized", body = api_types::ErrorResponse),
        (status = 403, description = "Forbidden - admin only", body = api_types::ErrorResponse),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_moderation_log(
    State(state): State<AppState>,
    AdminApiUser(admin_id): AdminApiUser,
    Params(params): Params<ModerationLogQueryParams>,
) -> Result<Json<ModerationLogResponse>, ApiError> {
    let page = get_moderation_log::execute(
        &state.app_ctx.deps.admin.get_moderation_log,
        GetModerationLogQuery {
            admin_id: admin_id.value(),
            limit: params.limit,
            offset: params.offset,
        },
    )
    .await?;
    Ok(Json(ModerationLogResponse {
        items: page.items.into_iter().map(moderation_action_dto).collect(),
        total_count: page.total_count,
        limit: page.limit,
        offset: page.offset,
    }))
}
