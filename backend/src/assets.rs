use crate::{AppState, error::ApiError};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/data/{version}/{name}", get(asset))
        .route("/api/v1/files", get(files))
        .route("/api/v1/months/{id}", get(months))
        .route("/api/v1/manage/candidates/{id}", put(edit))
        .route(
            "/api/v1/manage/import",
            post(upload).layer(DefaultBodyLimit::max(100_000_000)),
        )
}

async fn asset(
    State(state): State<AppState>,
    Path((version, name)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    let data: Option<Vec<u8>> =
        sqlx::query_scalar("SELECT content FROM map_assets WHERE version=? AND filename=?")
            .bind(version)
            .bind(&name)
            .fetch_optional(&state.pool)
            .await?;
    let Some(bytes) = data else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    let mime = if name.starts_with("raw-") {
        "application/octet-stream"
    } else if name.ends_with(".png") {
        "image/png"
    } else {
        "application/json"
    };
    Ok((
        [
            ("content-type", mime),
            ("x-content-type-options", "nosniff"),
            ("cache-control", "no-store"),
        ],
        bytes,
    )
        .into_response())
}

async fn files(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let entries: Vec<(String,String,i64)> = sqlx::query_as("SELECT filename,original_path,CAST(OCTET_LENGTH(content) AS SIGNED) FROM map_assets JOIN dataset_releases USING(version) WHERE is_current=1 AND original_path IS NOT NULL ORDER BY original_path")
        .fetch_all(&state.pool).await?;
    Ok(Json(json!(entries)))
}

async fn months(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<Value>>, ApiError> {
    let records = sqlx::query_scalar("SELECT observation FROM candidate_months JOIN dataset_releases USING(version) WHERE is_current=1 AND candidate_id=? ORDER BY observation_month")
        .bind(id).fetch_all(&state.pool).await?;
    Ok(Json(records))
}

fn authorize(headers: &HeaderMap) -> Result<(), StatusCode> {
    let token = crate::config::import_token()
        .filter(|value| value.len() >= 24)
        .ok_or(StatusCode::FORBIDDEN)?;
    if headers
        .get("authorization")
        .and_then(|header| header.to_str().ok())
        != Some(&format!("Bearer {token}"))
    {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(())
}

#[derive(Deserialize)]
struct Edit {
    name: String,
    summary: String,
    version: String,
}

async fn edit(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(input): Json<Edit>,
) -> Result<StatusCode, StatusCode> {
    authorize(&headers)?;
    save(state, id, input).await.map_err(|err| {
        tracing::error!(?err, "candidate edit failed");
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

async fn save(state: AppState, id: String, input: Edit) -> Result<StatusCode, ApiError> {
    if input.name.trim().is_empty() || input.name.len() > 500 || input.summary.len() > 10000 {
        return Ok(StatusCode::BAD_REQUEST);
    }
    let mut tx = state.pool.begin().await?;
    let bytes: Option<Vec<u8>> = sqlx::query_scalar(
        "SELECT content FROM map_assets WHERE version=? AND filename='zones.geojson' FOR UPDATE",
    )
    .bind(&input.version)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(bytes) = bytes else {
        return Ok(StatusCode::NOT_FOUND);
    };
    let mut zones: Value = serde_json::from_slice(&bytes)?;
    let Some(feature) = zones["features"]
        .as_array_mut()
        .and_then(|items| items.iter_mut().find(|item| item["properties"]["id"] == id))
    else {
        return Ok(StatusCode::NOT_FOUND);
    };
    feature["properties"]["name"] = json!(input.name);
    feature["properties"]["summary"] = json!(input.summary);
    sqlx::query("UPDATE candidates SET name=?,summary=? WHERE version=? AND candidate_id=?")
        .bind(input.name)
        .bind(input.summary)
        .bind(&input.version)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE map_assets SET content=? WHERE version=? AND filename='zones.geojson'")
        .bind(serde_json::to_vec(&zones)?)
        .bind(input.version)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

static IMPORT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Clone)]
pub struct ImportDatabase(pub String);

async fn upload(
    axum::Extension(database): axum::Extension<ImportDatabase>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, StatusCode> {
    authorize(&headers)?;
    let guard = IMPORT.try_lock().map_err(|_| StatusCode::CONFLICT)?;
    let result = tokio::task::spawn_blocking(move || -> std::io::Result<bool> {
        let _guard = guard;
        let mut child = Command::new("python")
            .env("DATABASE_URL", database.0)
            .args(["-I", "import_data.py", "--upload"])
            .stdin(Stdio::piped())
            .spawn()?;
        let sent = child.stdin.take().unwrap().write_all(&body);
        let status = child.wait()?;
        Ok(sent.is_ok() && status.success())
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if result {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    }
}
