use super::{
    dto::{CreateUserDto, UpdateUserDto, UserDto},
    repository,
};
use crate::domains::shared::validation::{validate_email, validate_password};
use crate::errors::AppError;
use argon2::{
    Argon2, PasswordHasher,
    password_hash::{SaltString, rand_core::OsRng},
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use sqlx::PgPool;

async fn get_users(State(pool): State<PgPool>) -> Result<Json<Vec<UserDto>>, AppError> {
    let users = repository::find_all(&pool).await?;
    let response = users.into_iter().map(UserDto::from).collect();

    Ok(Json(response))
}

async fn get_user_by_id(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<UserDto>, AppError> {
    let user = repository::find_by_id(&pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {id} not found")))?;

    Ok(Json(UserDto::from(user)))
}

async fn create_user(
    State(pool): State<PgPool>,
    Json(dto): Json<CreateUserDto>,
) -> Result<(StatusCode, Json<UserDto>), AppError> {
    validate_email(&dto.email)?;
    validate_password(&dto.password)?;

    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(dto.password.as_bytes(), &salt)
        .map_err(|_| AppError::InternalError)?
        .to_string();

    let user = repository::create(&pool, dto, &password_hash)
        .await
        .map_err(map_database_error)?;

    Ok((StatusCode::CREATED, Json(UserDto::from(user))))
}

async fn edit_user(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(dto): Json<UpdateUserDto>,
) -> Result<Json<UserDto>, AppError> {
    if let Some(email) = &dto.email {
        validate_email(email)?;
    }

    let user = repository::update(&pool, id, &dto)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {id} not found")))?;

    Ok(Json(UserDto::from(user)))
}

async fn delete_user(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let deleted = repository::delete(&pool, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!("User {id} not found")));
    }
    Ok(StatusCode::NO_CONTENT)
}
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_users).post(create_user))
        .route(
            "/{id}",
            get(get_user_by_id).patch(edit_user).delete(delete_user),
        )
}

fn map_database_error(error: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(database_error) = &error
        && database_error.code().as_deref() == Some("23505")
    {
        return AppError::Conflict("Email is already in use".into());
    }

    AppError::from(error)
}
