use sqlx::PgPool;
use super::model::Stop;

pub async fn find_all(pool: &PgPool) -> Result<Vec<Stop>, sqlx::Error> {
    sqlx::query_as::<_, Stop>(
        "SELECT id, name, latitude, longitude FROM stops ORDER BY id"
    )
        .fetch_all(pool)
        .await
}

pub async fn find_by_id() {  }

pub async fn create() {  }

pub async fn update() {  }

pub async fn delete() { }