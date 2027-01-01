use std::env;

use sqlx::{Pool, postgres::PgPoolOptions};

pub fn get_database_url() -> String {
    env::var("DOCKER_DATABASE_URL")
        .unwrap_or(env::var("DATABASE_URL").expect("Database url must be set"))
}

pub async fn get_db_pool() -> Result<Pool<sqlx::Postgres>, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&get_database_url())
        .await?;
    Ok(pool)
}
