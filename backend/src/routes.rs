use axum::extract::{Path, State};
use axum::http::Method;
use axum::{Json, Router, routing::get};
use serde::Deserialize;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{Any, CorsLayer};

use tower_http::LatencyUnit;
use tower_http::trace::{
    DefaultMakeSpan, DefaultOnFailure, DefaultOnRequest, DefaultOnResponse, TraceLayer,
};
use tracing::Level;

use crate::AppState;
use crate::error::ApiError;
use crate::models::{
    AnalysisCellResponse, CandidateDetailResponse, CatalogResponse, RegionalStatisticsResponse,
};
use crate::repo;
use crate::tiles;
use crate::validation::{
    ApiQuery, validate_coords, validate_identifier, validate_pair, validate_version,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionQuery {
    pub version: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatisticsQuery {
    pub version: String,
    pub pair: String,
    #[serde(default)]
    pub region_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisCellQuery {
    pub version: String,
    pub lon: f64,
    pub lat: f64,
    #[serde(default)]
    pub pair: Option<String>,
}

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::HEAD, Method::OPTIONS])
        .allow_origin(Any);

    let api_router = Router::new()
        .route("/api/health", get(health))
        .route("/api/v1/catalog", get(get_catalog))
        .route("/api/v1/candidates/{id}", get(get_candidate))
        .route("/api/v1/statistics", get(get_statistics))
        .route("/api/v1/analysis-cells", get(get_analysis_cells))
        .route("/tiles/{version}/night-lights/{year}/{z}/{x}/{y_png}", get(tiles::get_night_lights_tile))
        .route("/tiles/{version}/night-light-change/{pair}/{z}/{x}/{y_png}", get(tiles::get_night_light_change_tile))
        .route("/tiles/{version}/land-cover/{z}/{x}/{y_png}", get(tiles::get_land_cover_tile))
        .route("/tiles/{version}/light-ecology-overlap/{pair}/{z}/{x}/{y_png}", get(tiles::get_overlap_tile));

    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
        .on_request(DefaultOnRequest::new().level(Level::INFO))
        .on_response(
            DefaultOnResponse::new()
                .level(Level::INFO)
                .latency_unit(LatencyUnit::Millis),
        )
        .on_failure(DefaultOnFailure::new().level(Level::ERROR));

    api_router
        .merge(crate::assets::router())
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(trace_layer)
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}

async fn get_catalog(State(state): State<AppState>) -> Result<Json<CatalogResponse>, ApiError> {
    let meta = repo::fetch_current_release(&state.pool).await?;
    let layers = repo::fetch_layers(&state.pool, &meta.version).await?;

    tracing::info!(
        version = %meta.version,
        layers = layers.len(),
        pairs = meta.pairs.len(),
        "served map catalog"
    );

    Ok(Json(CatalogResponse {
        version: meta.version,
        updated_at: meta.updated_at,
        extent: meta.extent,
        years: meta.years,
        pairs: meta.pairs,
        default_pair: meta.default_pair,
        land_cover_year: meta.land_cover_year,
        analysis: meta.analysis,
        regions: meta.regions,
        legends: meta.legends,
        layers,
        sources: meta.sources,
    }))
}

async fn get_candidate(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiQuery(query): ApiQuery<VersionQuery>,
) -> Result<Json<CandidateDetailResponse>, ApiError> {
    let version = validate_version(&query.version)?;
    let candidate_id = validate_identifier(&id, "id")?;

    let _meta = repo::fetch_release(&state.pool, version).await?;
    let detail = repo::fetch_candidate(&state.pool, version, candidate_id).await?;
    tracing::info!(
        version = %detail.version,
        candidate_id = %detail.id,
        name = %detail.name,
        "served candidate detail"
    );
    Ok(Json(detail))
}

async fn get_statistics(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<StatisticsQuery>,
) -> Result<Json<RegionalStatisticsResponse>, ApiError> {
    let version = validate_version(&query.version)?;
    let pair = validate_pair(&query.pair)?;
    let region_id = match query.region_id.as_deref() {
        Some(raw) => validate_identifier(raw, "regionId")?,
        None => "330100",
    };

    let meta = repo::fetch_release(&state.pool, version).await?;
    if !meta.pairs.iter().any(|entry| entry.id == pair) {
        return Err(ApiError::PairNotFound(pair.to_string()));
    }
    if !meta.regions.iter().any(|entry| entry.id == region_id) {
        return Err(ApiError::RegionNotFound(region_id.to_string()));
    }

    let stats = repo::fetch_statistics(&state.pool, version, pair, region_id).await?;
    tracing::info!(
        version = %stats.version,
        pair = %stats.pair,
        region_id = %stats.region_id,
        candidate_count = stats.candidate_count,
        "served regional statistics"
    );
    Ok(Json(stats))
}

async fn get_analysis_cells(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<AnalysisCellQuery>,
) -> Result<Json<AnalysisCellResponse>, ApiError> {
    let version = validate_version(&query.version)?;
    let (lon, lat) = validate_coords(query.lon, query.lat)?;
    let pair = match query.pair.as_deref() {
        Some(raw) if !raw.trim().is_empty() => Some(validate_pair(raw)?),
        _ => None,
    };

    let meta = repo::fetch_release(&state.pool, version).await?;
    if let Some(pair_id) = pair
        && !meta.pairs.iter().any(|entry| entry.id == pair_id)
    {
        return Err(ApiError::PairNotFound(pair_id.to_string()));
    }

    let item = repo::fetch_analysis_cell(&state.pool, version, lon, lat, pair).await?;
    tracing::info!(
        version = %version,
        lon,
        lat,
        pair = pair.unwrap_or("none"),
        cell_id = item.as_ref().map(|c| c.id.as_str()).unwrap_or("none"),
        "served analysis cell query"
    );
    Ok(Json(AnalysisCellResponse { item }))
}
