use sqlx::MySqlPool;

pub async fn init(pool: &MySqlPool) {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id       INT AUTO_INCREMENT PRIMARY KEY,
            username VARCHAR(255) NOT NULL UNIQUE,
            password VARCHAR(255) NOT NULL
        )",
    )
    .execute(pool)
    .await
    .expect("Failed to initialize users table");
}
