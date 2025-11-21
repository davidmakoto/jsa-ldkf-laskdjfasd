mod weather;
mod db;

use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse, Json},
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::services::ServeDir;
use tracing_subscriber;

#[derive(Clone)]
struct AppState {
    db: PgPool,
    weather_api_key: String,
    latitude: f64,
    longitude: f64,
    city: String,
}

#[derive(Serialize, Deserialize)]
struct Picture {
    id: i32,
    url: String,
    caption: Option<String>,
}

#[tokio::main]
async fn main() {
    // Load .env file
    dotenv::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Get environment variables
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/idleweather".to_string());
    let weather_api_key = std::env::var("WEATHER_API_KEY")
        .unwrap_or_else(|_| "demo".to_string());
    let latitude = std::env::var("LATITUDE")
        .unwrap_or_else(|_| "37.7749".to_string())
        .parse::<f64>()
        .unwrap_or(37.7749);
    let longitude = std::env::var("LONGITUDE")
        .unwrap_or_else(|_| "-122.4194".to_string())
        .parse::<f64>()
        .unwrap_or(-122.4194);
    let city = std::env::var("CITY")
        .unwrap_or_else(|_| "San Francisco".to_string());
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .unwrap_or(3000);

    // Connect to database with retry
    let db = loop {
        match PgPool::connect(&database_url).await {
            Ok(pool) => break pool,
            Err(e) => {
                tracing::warn!("Failed to connect to database: {}. Retrying in 5 seconds...", e);
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
            }
        }
    };

    tracing::info!("Connected to database");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Failed to run migrations");

    let state = AppState {
        db,
        weather_api_key,
        latitude,
        longitude,
        city,
    };

    // Build our application with routes
    let app = Router::new()
        .route("/", get(index))
        .route("/api/weather", get(get_weather))
        .route("/api/pictures", get(get_pictures))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state);

    // Run the server
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .unwrap();

    tracing::info!("Server running on http://0.0.0.0:{}", port);

    axum::serve(listener, app).await.unwrap();
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn get_weather(State(state): State<AppState>) -> impl IntoResponse {
    match weather::fetch_weather(&state.weather_api_key, state.latitude, state.longitude).await {
        Ok(weather) => Json(weather).into_response(),
        Err(e) => {
            tracing::error!("Failed to fetch weather: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response()
        }
    }
}

async fn get_pictures(State(state): State<AppState>) -> impl IntoResponse {
    match db::get_pictures(&state.db).await {
        Ok(pictures) => Json(pictures).into_response(),
        Err(e) => {
            tracing::error!("Failed to fetch pictures: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response()
        }
    }
}
