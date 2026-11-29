use uuid::Uuid;

pub struct ListUsersQuery {
    pub admin_id: Uuid,
    pub search: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

pub struct GetModerationLogQuery {
    pub admin_id: Uuid,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

pub struct ListBlockedDomainsQuery {
    pub admin_id: Uuid,
}
