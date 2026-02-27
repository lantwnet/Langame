use actix_cors::Cors;
use actix_web::{web, App, HttpServer};
use sqlx::MySqlPool;

mod db;
mod handlers;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");

    let pool = MySqlPool::connect(&database_url)
        .await
        .expect("Failed to connect to MySQL");

    db::init(&pool).await;

    println!("Server running at http://0.0.0.0:8080");

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .app_data(web::Data::new(pool.clone()))
            .route("/api/register", web::post().to(handlers::register))
            .route("/api/login", web::post().to(handlers::login))
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
