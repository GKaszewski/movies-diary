use uuid::Uuid;

pub struct BlockDomainCommand {
    pub admin_id: Uuid,
    pub domain: String,
    pub reason: Option<String>,
}

pub struct UnblockDomainCommand {
    pub admin_id: Uuid,
    pub domain: String,
    pub reason: Option<String>,
}
