use super::{
    dto::{CreateUserDto, UpdateUserDto},
    model::{AuthenticationUser, User},
};
use sqlx::PgPool;

pub async fn find_all(pool: &PgPool) -> Result<Vec<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT id, email, role, created_at FROM users ORDER BY id")
        .fetch_all(pool)
        .await
}

pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT id, email, role, created_at FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub(crate) async fn find_authentication_user_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<Option<AuthenticationUser>, sqlx::Error> {
    sqlx::query_as::<_, AuthenticationUser>(
        "SELECT id, password_hash, role FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

pub(crate) async fn create_registered_user(
    pool: &PgPool,
    email: &str,
    password_hash: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "INSERT INTO users (email, password_hash, role)
         VALUES ($1, $2, 'user')
         RETURNING id, email, role, created_at",
    )
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await
}

pub async fn create(
    pool: &PgPool,
    dto: CreateUserDto,
    password_hash: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "INSERT INTO users (email, password_hash, role)
         VALUES ($1, $2, COALESCE($3, 'user'::user_role))
         RETURNING id, email, role, created_at",
    )
    .bind(dto.email)
    .bind(password_hash)
    .bind(dto.role)
    .fetch_one(pool)
    .await
}

pub async fn update(
    pool: &PgPool,
    id: i64,
    dto: &UpdateUserDto,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "UPDATE users
         SET email = COALESCE($1, email),
             role = COALESCE($2, role)
         WHERE id = $3
         RETURNING id, email, role, created_at",
    )
    .bind(&dto.email)
    .bind(dto.role)
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn delete(pool: &PgPool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}
