use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::model::{User, UserRole};

#[derive(Serialize)]
pub struct UserDto {
    pub id: i64,
    pub email: String,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateUserDto {
    pub email: String,
    pub password: String,
    pub role: Option<UserRole>,
}

#[derive(Deserialize)]
pub struct UpdateUserDto {
    pub email: Option<String>,
    pub role: Option<UserRole>,
}

impl From<User> for UserDto {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            email: user.email,
            role: user.role,
            created_at: user.created_at,
        }
    }
}
