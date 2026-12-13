pub mod assets;
pub mod config;
pub mod error;
pub mod models;
pub mod repo;
pub mod routes;
pub mod seed;
pub mod tiles;
pub mod validation;

use std::path::PathBuf;
use sqlx::MySqlPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub data_dir: PathBuf,
    pub tiles_dir: PathBuf,
}

pub async fn init_pool(database_url: &str) -> Result<MySqlPool, sqlx::Error> {
    sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(8)
        .connect(database_url)
        .await
}
