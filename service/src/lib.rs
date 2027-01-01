use sqlx::PgPool;

use crate::db_utils::utils::get_db_pool;

pub mod db_utils;

#[derive(sqlx::FromRow)]
pub struct User {
    pub user_id: i64,
    pub username: String,
}

pub async fn run_migrations() {
    let pool = get_db_pool().await.unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
}

pub async fn read_all_users_from_db() -> Vec<User> {
    let pool = get_db_pool().await.unwrap();
    read_all_users_from_db_internal(pool).await
}

pub async fn add_user(username: String) {
    let pool = get_db_pool().await.unwrap();
    add_user_internal(pool, username).await
}

pub async fn add_user_internal(pool: PgPool, username: String) {
    sqlx::query(
        "
    INSERT INTO users (username) VALUES ($1)
    ",
    )
    .bind(username)
    .execute(&pool)
    .await
    .unwrap();
}

async fn read_all_users_from_db_internal(pool: PgPool) -> Vec<User> {
    let users: Vec<User> = sqlx::query_as(
        "
        select * from users
        ",
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    users
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use crate::{User, add_user_internal, read_all_users_from_db_internal};

    #[sqlx::test]
    async fn can_read_all_users(pool: PgPool) -> sqlx::Result<()> {
        sqlx::query(
            "
            INSERT INTO users (username) VALUES ('b1')
            ",
        )
        .execute(&pool)
        .await
        .unwrap();

        let users = read_all_users_from_db_internal(pool).await;

        assert_eq!(users.len(), 1);
        assert_eq!(users[0].username, "b1");

        Ok(())
    }

    #[sqlx::test]
    async fn can_add_a_user(pool: PgPool) -> sqlx::Result<()> {
        add_user_internal(pool.clone(), String::from("b1")).await;

        let users: Vec<User> = sqlx::query_as(
            "
            select * from users
            ",
        )
        .fetch_all(&pool)
        .await
        .unwrap();

        assert_eq!(users.len(), 1);
        assert_eq!(users[0].username, "b1");

        Ok(())
    }
}
