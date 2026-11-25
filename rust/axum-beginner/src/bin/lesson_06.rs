use core::error;

use axum::{
    Json, Router,
    extract::Path,
    http::StatusCode,
    routing::{post, put},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const URL: &str = "127.0.0.1:5000";

#[derive(Deserialize)]
struct CreateUser {
    username: String,
    email: String,
    age: Option<u8>,
}

#[derive(Serialize)]
struct User {
    id: u64,
    username: String,
    email: String,
    age: Option<u8>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn error::Error>> {
    let app = Router::new()
        .route("/users", post(create_user))
        .route("/users/{id}", put(update_user))
        .route("/echo", post(echo));

    let listener = tokio::net::TcpListener::bind(URL).await?;

    println!("Server running on {URL}");

    axum::serve(listener, app).await?;

    Ok(())
}

async fn create_user(Json(payload): Json<CreateUser>) -> (StatusCode, Json<User>) {
    let user = User {
        id: 1,
        username: payload.username,
        email: payload.email,
        age: payload.age,
    };

    (StatusCode::CREATED, Json(user))
}

async fn update_user(Path(id): Path<u64>, Json(payload): Json<CreateUser>) -> Json<User> {
    Json(User {
        id,
        username: payload.username,
        email: payload.email,
        age: payload.age,
    })
}

async fn echo(Json(body): Json<Value>) -> Json<Value> {
    Json(body)
}
