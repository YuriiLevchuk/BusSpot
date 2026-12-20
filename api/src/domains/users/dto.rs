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
pub struct UpdateUserDto {
    pub email: Option<String>,
}