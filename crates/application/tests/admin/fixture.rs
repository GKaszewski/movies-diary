use std::sync::Arc;

use domain::{
    models::{User, UserRole},
    ports::UserRepository,
    testing::InMemoryStore,
    value_objects::{Email, PasswordHash, Username},
};

pub struct Instance {
    pub store: Arc<InMemoryStore>,
    pub admin: User,
    pub member: User,
}

pub async fn user(store: &InMemoryStore, name: &str, role: UserRole) -> User {
    let user = User::new(
        Email::new(format!("{name}@example.com")).unwrap(),
        Username::new(name.to_string()).unwrap(),
        PasswordHash::new("hashed-password".into()).unwrap(),
        role,
    );
    UserRepository::save(store, &user).await.unwrap();
    user
}

pub async fn instance() -> Instance {
    let store = InMemoryStore::new();
    Instance {
        admin: user(&store, "root", UserRole::Admin).await,
        member: user(&store, "member", UserRole::Standard).await,
        store,
    }
}
