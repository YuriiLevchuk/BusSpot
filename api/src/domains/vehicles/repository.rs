use super::{
    dto::{CreateVehicleDto, UpdateVehicleDto},
    model::Vehicle,
};
use sqlx::PgPool;

pub async fn find_all(pool: &PgPool) -> Result<Vec<Vehicle>, sqlx::Error> {
    sqlx::query_as::<_, Vehicle>(
        "SELECT id, fleet_number, registration_number, model, vehicle_type, created_at
         FROM vehicles
         ORDER BY id",
    )
    .fetch_all(pool)
    .await
}

pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<Vehicle>, sqlx::Error> {
    sqlx::query_as::<_, Vehicle>(
        "SELECT id, fleet_number, registration_number, model, vehicle_type, created_at
         FROM vehicles
         WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn create(pool: &PgPool, dto: CreateVehicleDto) -> Result<Vehicle, sqlx::Error> {
    sqlx::query_as::<_, Vehicle>(
        "INSERT INTO vehicles (fleet_number, registration_number, model, vehicle_type)
         VALUES ($1, $2, $3, $4)
         RETURNING id, fleet_number, registration_number, model, vehicle_type, created_at",
    )
    .bind(dto.fleet_number)
    .bind(dto.registration_number)
    .bind(dto.model)
    .bind(dto.vehicle_type)
    .fetch_one(pool)
    .await
}

pub async fn update(
    pool: &PgPool,
    id: i64,
    dto: &UpdateVehicleDto,
) -> Result<Option<Vehicle>, sqlx::Error> {
    sqlx::query_as::<_, Vehicle>(
        "UPDATE vehicles
         SET fleet_number = COALESCE($1, fleet_number),
             registration_number = CASE WHEN $2 THEN $3 ELSE registration_number END,
             model = COALESCE($4, model),
             vehicle_type = COALESCE($5, vehicle_type)
         WHERE id = $6
         RETURNING id, fleet_number, registration_number, model, vehicle_type, created_at",
    )
    .bind(&dto.fleet_number)
    .bind(dto.registration_number.is_some())
    .bind(
        dto.registration_number
            .as_ref()
            .and_then(|value| value.as_ref()),
    )
    .bind(&dto.model)
    .bind(dto.vehicle_type)
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn delete(pool: &PgPool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM vehicles WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}
