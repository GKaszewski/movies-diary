use std::sync::Arc;

use domain::ports::{AdminUserQuery, InstanceBlocklistPort, ModerationLogQuery, UserRepository};

pub struct ListUsersDeps {
    pub user: Arc<dyn UserRepository>,
    pub admin_users: Arc<dyn AdminUserQuery>,
}

pub struct GetModerationLogDeps {
    pub user: Arc<dyn UserRepository>,
    pub moderation_log: Arc<dyn ModerationLogQuery>,
}

pub struct DomainBlocklistDeps {
    pub user: Arc<dyn UserRepository>,
    pub blocklist: Arc<dyn InstanceBlocklistPort>,
}
