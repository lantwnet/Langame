use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
struct OkResponse {
    result: String,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

fn ok_json() -> HttpResponse {
    HttpResponse::Ok().json(OkResponse {
        result: "ok".into(),
    })
}

fn err_json(msg: &str) -> HttpResponse {
    HttpResponse::Ok().json(ErrorResponse {
        error: msg.into(),
    })
}

pub async fn register(
    pool: web::Data<MySqlPool>,
    body: web::Json<AuthRequest>,
) -> HttpResponse {
    let exists: bool = sqlx::query_scalar("SELECT COUNT(*) > 0 FROM users WHERE username = ?")
        .bind(&body.username)
        .fetch_one(pool.get_ref())
        .await
        .unwrap_or(false);

    if exists {
        return err_json("使用者名稱已被註冊");
    }

    let hashed = match bcrypt::hash(&body.password, 10) {
        Ok(h) => h,
        Err(e) => return err_json(&e.to_string()),
    };

    match sqlx::query("INSERT INTO users (username, password) VALUES (?, ?)")
        .bind(&body.username)
        .bind(&hashed)
        .execute(pool.get_ref())
        .await
    {
        Ok(_) => ok_json(),
        Err(e) => err_json(&e.to_string()),
    }
}

pub async fn login(
    pool: web::Data<MySqlPool>,
    body: web::Json<AuthRequest>,
) -> HttpResponse {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT password FROM users WHERE username = ?")
            .bind(&body.username)
            .fetch_optional(pool.get_ref())
            .await
            .unwrap_or(None);

    let hashed = match row {
        Some((h,)) => h,
        None => return err_json("使用者不存在"),
    };

    match bcrypt::verify(&body.password, &hashed) {
        Ok(true) => ok_json(),
        Ok(false) => err_json("密碼錯誤"),
        Err(e) => err_json(&e.to_string()),
    }
}
