mod background;
mod config;
mod error;
mod handlers;
mod models;
mod state;
mod storage;

use std::net::SocketAddr;

use axum::{ routing::get, Router };
use config::AppConfig;
use handlers::health;
use state::AppState;
use tokio::signal;
use tower_http::{ cors::{ Any, CorsLayer }, trace::TraceLayer };
use tracing::{ info, level_filters::LevelFilter };
use tracing_subscriber::{ fmt, EnvFilter };
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use axum::http::HeaderValue;

#[derive(OpenApi)]
#[openapi(
    paths(health::health),
    components(schemas(health::HealthResponse)),
    tags((name = "GeoDrop", description = "GeoDrop API"))
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_tracing();
    // Load .env for local development and sqlx-cli parity
    let _ = dotenvy::dotenv();

    let config = AppConfig::load()?;
    let state = AppState::new(config.clone()).await?;

    let app = build_router(state);

    let addr: SocketAddr = format!("{}:{}", config.server.host, config.server.port).parse()?;

    info!(%addr, "starting server");

    axum
        ::serve(tokio::net::TcpListener::bind(addr).await?, app.into_make_service())
        .with_graceful_shutdown(shutdown_signal()).await?;

    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_|
        EnvFilter::default().add_directive(LevelFilter::INFO.into())
    );

    fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_timer(fmt::time::UtcTime::rfc_3339())
        .json()
        .init();
}

fn build_router(state: AppState) -> Router {
    let cors = build_cors(&state);

    Router::new()
        .route("/health", get(health::health))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi()))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

fn build_cors(state: &AppState) -> CorsLayer {
    let origins_raw = state.config.server.cors_allow_origins.trim();
    if origins_raw == "*" {
        CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any)
    } else {
        let origins: Vec<HeaderValue> = origins_raw
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().expect("invalid CORS origin"))
            .collect();

        CorsLayer::new().allow_origin(origins).allow_methods(Any).allow_headers(Any)
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("failed to install Ctrl+C handler");
    };

    // Fallback shutdown trigger (useful for container orchestrators)
    let terminate = async {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{ signal, SignalKind };
            let mut sigterm = signal(SignalKind::terminate()).expect(
                "failed to install SIGTERM handler"
            );
            sigterm.recv().await;
        }
        #[cfg(not(unix))]
        tokio::time::sleep(std::time::Duration::from_secs(3600 * 24 * 365)).await;
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
