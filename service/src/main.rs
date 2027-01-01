use crate::db_utils::utils::{get_database_url, get_db_pool};

pub mod db_utils;

#[tokio::main]
async fn main() {
    let db_url = get_database_url();
    dbg!(db_url);
    println!("Hello, world!");
    read_all_users().await;
}

#[derive(sqlx::FromRow)]
struct User {
    user_id: i64,
    username: String,
}

async fn read_all_users() {
    let pool = get_db_pool().await.unwrap();
    let users: Vec<User> = sqlx::query_as(
        "
        select * from users
        ",
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    for user in users {
        println!("{}: userid, {}: username", user.user_id, user.username);
    }
}
