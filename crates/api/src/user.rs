use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub score: i32,
    pub admin: bool,
    pub moderator: bool,
}

impl User {
    #[must_use]
    pub fn roles(&self) -> Vec<Role> {
        let mut roles = Vec::new();
        if self.admin {
            roles.push(Role::Admin);
        }
        if self.moderator {
            roles.push(Role::Moderator);
        }
        roles.append(&mut Role::from_score(self.score));
        roles
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Role {
    Admin,
    Moderator,
    Legend,
    New,
}

impl Role {
    #[must_use]
    pub fn from_score(score: i32) -> Vec<Self> {
        let mut roles = vec![Role::New];
        if score >= 11 {
            roles.push(Role::Legend);
        }
        if score >= 51 {
            roles.push(Role::Moderator);
        }

        roles
    }
}
