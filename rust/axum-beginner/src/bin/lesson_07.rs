use std::{
    error,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};

const URL: &str = "127.0.0.1:5000";

struct AppState {
    app_name: String,
    visits: Mutex<u64>,
    messages: Mutex<Vec<String>>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn error::Error>> {
    let state = Arc::new(AppState {
        app_name: String::from("My Axum App"),
        visits: Mutex::new(0),
        messages: Mutex::new(Vec::new()),
    });

    let app = Router::new()
        .route("/", get(welcome))
        .route("/visits", get(visits))
        .route("/messages", get(list_messages).post(add_message))
        .route("/reset", post(reset))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(URL).await?;

    println!("Server running on {URL}");

    axum::serve(listener, app).await?;

    Ok(())
}

async fn welcome(State(state): State<Arc<AppState>>) -> String {
    format!("Welcome to {}\n", state.app_name)
}

async fn visits(State(state): State<Arc<AppState>>) -> String {
    let mut count = state.visits.lock().unwrap();

    *count += 1;

    format!("This page has been visited {} times\n", *count)
}

async fn list_messages(State(state): State<Arc<AppState>>) -> Json<Vec<String>> {
    let messages = state.messages.lock().unwrap();

    Json(messages.clone())
}

async fn add_message(State(state): State<Arc<AppState>>, body: String) -> StatusCode {
    let mut messages = state.messages.lock().unwrap();

    messages.push(body);

    StatusCode::CREATED
}

async fn reset(State(state): State<Arc<AppState>>) -> &'static str {
    *state.visits.lock().unwrap() = 0;
    state.messages.lock().unwrap().clear();

    "Visits and messages are reset"
}
