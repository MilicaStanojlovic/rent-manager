mod audit;
mod handlers;
mod models;
mod pdf;

use axum::Router;
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub notifier: shared::NotificationClient,
    //pub jwt_secret: String,
    pub http_client: reqwest::Client,
    pub auth_service_url: String,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into())))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5434/rent_property".into());

    let pool = PgPoolOptions::new().max_connections(10).connect(&database_url).await.expect("Failed to connect to database");
    sqlx::migrate!("./migrations").run(&pool).await.expect("Failed to run migrations");

    let notifier = shared::NotificationClient::from_env();
    
    let state = AppState {
        db: pool,
        notifier: notifier,
        http_client: reqwest::Client::new(),
        auth_service_url: std::env::var("AUTH_SERVICE_URL")
            .unwrap_or_else(|_| "http://auth-service:8001".into()),
    };
    let cors = CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any);

    let app = Router::new()
        .nest("/api/properties", handlers::property_routes())
        .nest("/api/contracts", handlers::contract_routes())
        .nest("/api/contracts/{contract_id}/versions", audit::version_routes())
        .nest("/api/audit", audit::audit_routes())
        .nest_service("/uploads/contracts", tower_http::services::ServeDir::new("./uploads/contracts"))
        .with_state(state)
        .layer(cors);

    let addr = "0.0.0.0:8002";
    tracing::info!("Property service listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
