use api_types::{AdminUserDto, AdminUsersResponse, ModerationActionDto, ModerationLogResponse};
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::api::admin::list_admin_users,
        crate::api::admin::get_moderation_log,
    ),
    components(schemas(
        AdminUserDto,
        AdminUsersResponse,
        ModerationActionDto,
        ModerationLogResponse
    ))
)]
pub struct AdminDoc;
