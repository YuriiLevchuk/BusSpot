use sqlx::PgPool;
use crate::domains::stops::dto::{CreateStopDto, UpdateStopDto};
use super::model::Stop;

pub async fn find_all(pool: &PgPool) -> Result<Vec<Stop>, sqlx::Error> {
    sqlx::query_as::<_, Stop>(
        "SELECT id, name, latitude, longitude FROM stops ORDER BY id"
    )
        .fetch_all(pool)
        .await
}

pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<Stop>, sqlx::Error> {
    sqlx::query_as::<_, Stop>(
        "SELECT id, name, latitude, longitude FROM stops WHERE id = $1"
    )
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn create(pool: &PgPool, dto: CreateStopDto) -> Result<Stop, sqlx::Error> {
    sqlx::query_as::<_, Stop>(
        "INSERT INTO stops (name, latitude, longitude)
            VALUES ($1, $2, $3)
            RETURNING id, name, latitude, longitude"
    )
        .bind(&dto.name)
        .bind(dto.latitude)
        .bind(dto.longitude)
        .fetch_one(pool)
        .await
}

pub async fn update(
    pool: &PgPool,
    id: i64,
    dto: &UpdateStopDto,
) -> Result<Option<Stop>, sqlx::Error> {
    sqlx::query_as::<_, Stop>(
        "UPDATE stops
         SET name = COALESCE($1, name),
             latitude = COALESCE($2, latitude),
             longitude = COALESCE($3, longitude)
         WHERE id = $4
         RETURNING id, name, latitude, longitude"
    )
        .bind(&dto.name)
        .bind(dto.latitude)
        .bind(dto.longitude)
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn delete(
    pool: &PgPool,
    id: i64,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM stops WHERE id = $1"
    )
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}