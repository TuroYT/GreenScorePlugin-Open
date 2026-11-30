use axum::http::{HeaderValue, Method, header};
use backend::cleanup;
use backend::router;
use backend::session_store::MySqlStore;
use sqlx::MySqlPool;
use std::env;
use time::Duration;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tower_sessions::{Expiry, SessionManagerLayer};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    #[cfg(feature = "tokio-console")]
    console_subscriber::init();

    let backend_url = env::var("BACKEND_URL").unwrap_or("localhost:3000".to_string());
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set");

    let pool = MySqlPool::connect(&database_url).await.unwrap();

    tokio::spawn(cleanup::cleanup_expired_sessions(pool.clone()));

    let store = MySqlStore::new(pool.clone());
    let session_layer = SessionManagerLayer::new(store)
        .with_secure(false)
        .with_http_only(true)
        .with_same_site(tower_sessions::cookie::SameSite::Lax)
        .with_name("greenscoreweb_sessions")
        .with_expiry(Expiry::OnInactivity(Duration::days(30)));

    // Liste d'origines séparées par des virgules (défaut : front local).
    let allowed_origins: Vec<HeaderValue> = env::var("CORS_ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:5173,http://127.0.0.1:5173".to_string())
        .split(',')
        .map(str::trim)
        .filter(|o| !o.is_empty())
        .map(|o| {
            o.parse::<HeaderValue>()
                .expect("CORS_ALLOWED_ORIGINS invalide")
        })
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(allowed_origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::DELETE,
            Method::PATCH,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::COOKIE])
        .allow_credentials(true); // obligatoire pour cookies cross-site

    let app = router::create_router(pool)
        .layer(session_layer)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(backend_url.clone())
        .await
        .unwrap();

    println!("Server running at {}", backend_url);

    axum::serve(listener, app).await.unwrap();
}
