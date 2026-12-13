use std::fs;

use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use backend::{AppState, init_pool};
use backend::config::AppConfig;
use backend::routes::build_router;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("backend=info,tower_http=info")),
        )
        .init();

    let cfg = AppConfig::from_env();
    tracing::info!(
        host = %cfg.host,
        port = cfg.port,
        data_dir = %cfg.data_dir.display(),
        tiles_dir = %cfg.tiles_dir.display(),
        "loaded backend runtime configuration"
    );
    fs::create_dir_all(&cfg.data_dir)?;
    fs::create_dir_all(&cfg.tiles_dir)?;

    let pool = init_pool(&cfg.database_url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("MySQL pool initialized and database migrations applied");

    let state = AppState {
        pool,
        data_dir: cfg.data_dir.clone(),
        tiles_dir: cfg.tiles_dir.clone(),
    };
    let app = build_router(state)
        .layer(axum::Extension(backend::assets::ImportDatabase(cfg.database_url.clone())));

    let bind_addr = cfg.bind_addr();
    let listener = TcpListener::bind(&bind_addr).await?;
    tracing::info!(
        addr = %format!("http://{bind_addr}"),
        health = %format!("http://{bind_addr}/api/health"),
        catalog = %format!("http://{bind_addr}/api/v1/catalog"),
        "Backend server ready and listening"
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("Shutdown signal received, draining connections");
}
