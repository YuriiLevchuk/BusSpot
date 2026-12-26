use super::{
    dto::{CreateVehicleDto, UpdateVehicleDto, VehicleDto},
    repository,
};
use crate::{
    domains::{auth::AuthenticatedUser, shared::validation::validate_not_empty, users::UserRole},
    errors::AppError,
    state::AppState,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};

async fn get_vehicles(
    State(state): State<AppState>,
    authenticated_user: AuthenticatedUser,
) -> Result<Json<Vec<VehicleDto>>, AppError> {
    require_admin(&authenticated_user)?;
    let vehicles = repository::find_all(&state.pool).await?;

    Ok(Json(vehicles.into_iter().map(VehicleDto::from).collect()))
}

async fn get_vehicle_by_id(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    authenticated_user: AuthenticatedUser,
) -> Result<Json<VehicleDto>, AppError> {
    require_admin(&authenticated_user)?;
    let vehicle = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Vehicle {id} not found")))?;

    Ok(Json(VehicleDto::from(vehicle)))
}

async fn create_vehicle(
    State(state): State<AppState>,
    authenticated_user: AuthenticatedUser,
    Json(dto): Json<CreateVehicleDto>,
) -> Result<(StatusCode, Json<VehicleDto>), AppError> {
    require_admin(&authenticated_user)?;
    validate_create(&dto)?;

    let vehicle = repository::create(&state.pool, dto)
        .await
        .map_err(map_database_error)?;

    Ok((StatusCode::CREATED, Json(VehicleDto::from(vehicle))))
}

async fn edit_vehicle(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    authenticated_user: AuthenticatedUser,
    Json(dto): Json<UpdateVehicleDto>,
) -> Result<Json<VehicleDto>, AppError> {
    require_admin(&authenticated_user)?;
    validate_update(&dto)?;

    let vehicle = repository::update(&state.pool, id, &dto)
        .await
        .map_err(map_database_error)?
        .ok_or_else(|| AppError::NotFound(format!("Vehicle {id} not found")))?;

    Ok(Json(VehicleDto::from(vehicle)))
}

async fn delete_vehicle(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    authenticated_user: AuthenticatedUser,
) -> Result<StatusCode, AppError> {
    require_admin(&authenticated_user)?;
    let deleted = repository::delete(&state.pool, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!("Vehicle {id} not found")));
    }

    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_vehicles).post(create_vehicle))
        .route(
            "/{id}",
            get(get_vehicle_by_id)
                .patch(edit_vehicle)
                .delete(delete_vehicle),
        )
}

fn require_admin(user: &AuthenticatedUser) -> Result<(), AppError> {
    if user.role != UserRole::Admin {
        return Err(AppError::Forbidden);
    }

    Ok(())
}

fn validate_create(dto: &CreateVehicleDto) -> Result<(), AppError> {
    validate_not_empty(&dto.fleet_number, "Fleet number")?;
    validate_not_empty(&dto.model, "Model")?;

    if let Some(registration_number) = &dto.registration_number {
        validate_not_empty(registration_number, "Registration number")?;
    }

    Ok(())
}

fn validate_update(dto: &UpdateVehicleDto) -> Result<(), AppError> {
    if let Some(fleet_number) = &dto.fleet_number {
        validate_not_empty(fleet_number, "Fleet number")?;
    }
    if let Some(Some(registration_number)) = &dto.registration_number {
        validate_not_empty(registration_number, "Registration number")?;
    }
    if let Some(model) = &dto.model {
        validate_not_empty(model, "Model")?;
    }

    Ok(())
}

fn map_database_error(error: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(database_error) = &error
        && database_error.code().as_deref() == Some("23505")
    {
        return AppError::Conflict("Fleet number or registration number is already in use".into());
    }

    AppError::from(error)
}
