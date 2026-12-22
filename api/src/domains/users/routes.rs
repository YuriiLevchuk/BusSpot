use super::{
    dto::{CreateUserDto, UpdateUserDto, UserDto},
    model::UserRole,
    repository,
};
use crate::{
    domains::{
        auth::AuthenticatedUser,
        shared::validation::{validate_email, validate_password},
    },
    errors::AppError,
    state::AppState,
};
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

async fn get_users(
    State(state): State<AppState>,
    authenticated_user: AuthenticatedUser,
) -> Result<Json<Vec<UserDto>>, AppError> {
    require_admin(&authenticated_user)?;
    let users = repository::find_all(&state.pool).await?;
    let response = users.into_iter().map(UserDto::from).collect();

    Ok(Json(response))
}

async fn get_user_by_id(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    authenticated_user: AuthenticatedUser,
) -> Result<Json<UserDto>, AppError> {
    require_admin(&authenticated_user)?;
    let user = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {id} not found")))?;

    Ok(Json(UserDto::from(user)))
}

async fn create_user(
    State(state): State<AppState>,
    authenticated_user: AuthenticatedUser,
    Json(dto): Json<CreateUserDto>,
) -> Result<(StatusCode, Json<UserDto>), AppError> {
    require_admin(&authenticated_user)?;
    validate_email(&dto.email)?;
    validate_password(&dto.password)?;

    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(dto.password.as_bytes(), &salt)
        .map_err(|_| AppError::InternalError)?
        .to_string();

    let user = repository::create(&state.pool, dto, &password_hash)
        .await
        .map_err(map_database_error)?;

    Ok((StatusCode::CREATED, Json(UserDto::from(user))))
}

async fn edit_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    authenticated_user: AuthenticatedUser,
    Json(dto): Json<UpdateUserDto>,
) -> Result<Json<UserDto>, AppError> {
    require_admin(&authenticated_user)?;
    if let Some(email) = &dto.email {
        validate_email(email)?;
    }

    let user = repository::update(&state.pool, id, &dto)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {id} not found")))?;

    Ok(Json(UserDto::from(user)))
}

async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    authenticated_user: AuthenticatedUser,
) -> Result<StatusCode, AppError> {
    require_admin(&authenticated_user)?;
    let deleted = repository::delete(&state.pool, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!("User {id} not found")));
    }
    Ok(StatusCode::NO_CONTENT)
}
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_users).post(create_user))
        .route(
            "/{id}",
            get(get_user_by_id).patch(edit_user).delete(delete_user),
        )
}

fn require_admin(user: &AuthenticatedUser) -> Result<(), AppError> {
    if user.role != UserRole::Admin {
        return Err(AppError::Forbidden);
    }

    Ok(())
}

fn map_database_error(error: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(database_error) = &error
        && database_error.code().as_deref() == Some("23505")
    {
        return AppError::Conflict("Email is already in use".into());
    }

    AppError::from(error)
}
