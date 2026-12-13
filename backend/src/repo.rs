use std::collections::BTreeMap;

use sqlx::{FromRow, MySqlPool};

use crate::error::ApiError;
use crate::models::{
    AnalysisCell, AnalysisConfig, CandidateDetailResponse, CandidateMetrics, CellNightLight,
    CoverRatio, DataSource, Legend, MapLayer, RadiancePoint, RegionOption,
    RegionalStatisticsResponse, SelectionCriterion, YearPair,
};

#[derive(Debug, Clone)]
pub struct ReleaseMeta {
    pub version: String,
    pub updated_at: Option<String>,
    pub extent: [f64; 4],
    pub years: Vec<i64>,
    pub pairs: Vec<YearPair>,
    pub default_pair: String,
    pub land_cover_year: i64,
    pub analysis: Option<AnalysisConfig>,
    pub regions: Vec<RegionOption>,
    pub legends: BTreeMap<String, Legend>,
    pub sources: BTreeMap<String, DataSource>,
}

#[derive(FromRow)]
struct ReleaseRow {
    version: String,
    updated_at: Option<String>,
    extent_json: String,
    years_json: String,
    pairs_json: String,
    default_pair: String,
    land_cover_year: i64,
    analysis_json: Option<String>,
    regions_json: String,
    legends_json: String,
    sources_json: String,
}

impl ReleaseRow {
    fn into_meta(self) -> Result<ReleaseMeta, ApiError> {
        let extent: [f64; 4] = serde_json::from_str(&self.extent_json)?;
        let years: Vec<i64> = serde_json::from_str(&self.years_json)?;
        let pairs: Vec<YearPair> = serde_json::from_str(&self.pairs_json)?;
        let analysis: Option<AnalysisConfig> = match self.analysis_json {
            Some(raw) => Some(serde_json::from_str(&raw)?),
            None => None,
        };
        let regions: Vec<RegionOption> = serde_json::from_str(&self.regions_json)?;
        let legends: BTreeMap<String, Legend> = serde_json::from_str(&self.legends_json)?;
        let sources: BTreeMap<String, DataSource> = serde_json::from_str(&self.sources_json)?;

        Ok(ReleaseMeta {
            version: self.version,
            updated_at: self.updated_at,
            extent,
            years,
            pairs,
            default_pair: self.default_pair,
            land_cover_year: self.land_cover_year,
            analysis,
            regions,
            legends,
            sources,
        })
    }
}

#[derive(FromRow)]
struct LayerRow {
    layer_id: String,
    name: String,
    kind: String,
    asset_key: Option<String>,
    url: String,
    min_zoom: Option<i64>,
    max_zoom: Option<i64>,
    legend_id: String,
    source_ids_json: String,
}

#[derive(FromRow)]
struct CandidateRow {
    version: String,
    candidate_id: String,
    name: String,
    pair: String,
    region_id: Option<String>,
    region_name: Option<String>,
    summary: Option<String>,
    area_km2: f64,
    land_cover_year: i64,
    from_radiance: Option<f64>,
    to_radiance: Option<f64>,
    radiance_change: Option<f64>,
    ecological_cover_ratio: Option<f64>,
    surrounding_radiance_change: Option<f64>,
    selection_criteria_json: String,
    source_ids_json: String,
    radiance_series_json: Option<String>,
}

#[derive(FromRow)]
struct StatisticsRow {
    version: String,
    pair: String,
    region_id: String,
    valid_area_km2: f64,
    mean_radiance_change: Option<f64>,
    brightened_ecological_area_km2: f64,
    candidate_count: i64,
}

#[derive(FromRow)]
struct AnalysisCellRow {
    cell_id: String,
    land_cover_year: i64,
    cover_ratios_json: String,
    ecological_cover_ratio: Option<f64>,
    radiance_series_json: Option<String>,
}

#[derive(FromRow)]
struct NightLightRow {
    from_radiance: Option<f64>,
    to_radiance: Option<f64>,
    radiance_change: Option<f64>,
}

/// 查询当前生效的数据发布元数据；若尚无激活发布则返回 CATALOG_UNAVAILABLE
pub async fn fetch_current_release(pool: &MySqlPool) -> Result<ReleaseMeta, ApiError> {
    let row = sqlx::query_as::<_, ReleaseRow>(
        r#"
        SELECT version, updated_at, extent_json, years_json, pairs_json, default_pair,
               land_cover_year, analysis_json, regions_json, legends_json, sources_json
        FROM dataset_releases
        WHERE is_current = 1
        LIMIT 1
        "#,
    )
    .fetch_optional(pool)
    .await?;

    match row {
        Some(r) => r.into_meta(),
        None => Err(ApiError::CatalogUnavailable),
    }
}

/// 按发布版本号精确查询发布元数据；不存在则返回 RELEASE_NOT_FOUND
pub async fn fetch_release(pool: &MySqlPool, version: &str) -> Result<ReleaseMeta, ApiError> {
    let row = sqlx::query_as::<_, ReleaseRow>(
        r#"
        SELECT version, updated_at, extent_json, years_json, pairs_json, default_pair,
               land_cover_year, analysis_json, regions_json, legends_json, sources_json
        FROM dataset_releases
        WHERE version = ?
        LIMIT 1
        "#,
    )
    .bind(version)
    .fetch_optional(pool)
    .await?;

    match row {
        Some(r) => r.into_meta(),
        None => Err(ApiError::ReleaseNotFound(version.to_string())),
    }
}

/// 读取指定发布的图层清单（按 sort_order 排序）
pub async fn fetch_layers(pool: &MySqlPool, version: &str) -> Result<Vec<MapLayer>, ApiError> {
    let rows = sqlx::query_as::<_, LayerRow>(
        r#"
        SELECT layer_id, name, kind, asset_key, url, min_zoom, max_zoom, legend_id, source_ids_json
        FROM layers
        WHERE version = ?
        ORDER BY sort_order ASC, layer_id ASC
        "#,
    )
    .bind(version)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            let source_ids: Vec<String> = serde_json::from_str(&row.source_ids_json)?;
            Ok(MapLayer {
                id: row.layer_id,
                name: row.name,
                kind: row.kind,
                asset_key: row.asset_key,
                url: row.url,
                min_zoom: row.min_zoom,
                max_zoom: row.max_zoom,
                legend_id: row.legend_id,
                source_ids,
            })
        })
        .collect()
}

/// 读取候选区核查证据详情
pub async fn fetch_candidate(
    pool: &MySqlPool,
    version: &str,
    candidate_id: &str,
) -> Result<CandidateDetailResponse, ApiError> {
    let row = sqlx::query_as::<_, CandidateRow>(
        r#"
        SELECT version, candidate_id, name, pair, region_id, region_name, summary,
               area_km2, land_cover_year, from_radiance, to_radiance, radiance_change,
               ecological_cover_ratio, surrounding_radiance_change,
               selection_criteria_json, source_ids_json, radiance_series_json
        FROM candidates
        WHERE version = ? AND candidate_id = ?
        LIMIT 1
        "#,
    )
    .bind(version)
    .bind(candidate_id)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Err(ApiError::CandidateNotFound(candidate_id.to_string()));
    };

    let selection_criteria: Vec<SelectionCriterion> =
        serde_json::from_str(&row.selection_criteria_json)?;
    let source_ids: Vec<String> = serde_json::from_str(&row.source_ids_json)?;
    let radiance_series: Option<Vec<RadiancePoint>> = match row.radiance_series_json {
        Some(raw) => Some(serde_json::from_str(&raw)?),
        None => None,
    };

    Ok(CandidateDetailResponse {
        version: row.version,
        id: row.candidate_id,
        name: row.name,
        pair: row.pair,
        region_id: row.region_id,
        region_name: row.region_name,
        summary: row.summary,
        area_km2: row.area_km2,
        land_cover_year: row.land_cover_year,
        metrics: CandidateMetrics {
            from_radiance: row.from_radiance,
            to_radiance: row.to_radiance,
            radiance_change: row.radiance_change,
            ecological_cover_ratio: row.ecological_cover_ratio,
            surrounding_radiance_change: row.surrounding_radiance_change,
        },
        selection_criteria,
        source_ids,
        radiance_series,
    })
}

/// 读取预计算的区域汇总统计
pub async fn fetch_statistics(
    pool: &MySqlPool,
    version: &str,
    pair: &str,
    region_id: &str,
) -> Result<RegionalStatisticsResponse, ApiError> {
    let row = sqlx::query_as::<_, StatisticsRow>(
        r#"
        SELECT version, pair, region_id, valid_area_km2, mean_radiance_change,
               brightened_ecological_area_km2, candidate_count
        FROM regional_stats
        WHERE version = ? AND pair = ? AND region_id = ?
        LIMIT 1
        "#,
    )
    .bind(version)
    .bind(pair)
    .bind(region_id)
    .fetch_optional(pool)
    .await?;

    match row {
        Some(r) => Ok(RegionalStatisticsResponse {
            version: r.version,
            pair: r.pair,
            region_id: r.region_id,
            valid_area_km2: r.valid_area_km2,
            mean_radiance_change: r.mean_radiance_change,
            brightened_ecological_area_km2: r.brightened_ecological_area_km2,
            candidate_count: r.candidate_count,
        }),
        None => Err(ApiError::StatisticsNotFound),
    }
}

/// 按点击经纬度定位唯一分析网格，并按需附加对比期夜光差值读数
pub async fn fetch_analysis_cell(
    pool: &MySqlPool,
    version: &str,
    lon: f64,
    lat: f64,
    pair: Option<&str>,
) -> Result<Option<AnalysisCell>, ApiError> {
    let cell_row = sqlx::query_as::<_, AnalysisCellRow>(
        r#"
        SELECT cell_id, land_cover_year, cover_ratios_json, ecological_cover_ratio, radiance_series_json
        FROM analysis_cells
        WHERE version = ?
          AND min_lon <= ? AND max_lon >= ?
          AND min_lat <= ? AND max_lat >= ?
        ORDER BY (max_lon - min_lon) * (max_lat - min_lat) ASC, cell_id ASC
        LIMIT 1
        "#,
    )
    .bind(version)
    .bind(lon)
    .bind(lon)
    .bind(lat)
    .bind(lat)
    .fetch_optional(pool)
    .await?;

    let Some(cell) = cell_row else {
        return Ok(None);
    };

    let cover_ratios: Vec<CoverRatio> = serde_json::from_str(&cell.cover_ratios_json)?;
    let radiance_series: Option<Vec<RadiancePoint>> = match cell.radiance_series_json {
        Some(raw) => Some(serde_json::from_str(&raw)?),
        None => None,
    };

    let night_light = match pair {
        Some(pair_id) => {
            let nl = sqlx::query_as::<_, NightLightRow>(
                r#"
                SELECT from_radiance, to_radiance, radiance_change
                FROM analysis_cell_night_lights
                WHERE version = ? AND cell_id = ? AND pair = ?
                LIMIT 1
                "#,
            )
            .bind(version)
            .bind(&cell.cell_id)
            .bind(pair_id)
            .fetch_optional(pool)
            .await?;

            nl.map(|row| CellNightLight {
                pair: pair_id.to_string(),
                from_radiance: row.from_radiance,
                to_radiance: row.to_radiance,
                radiance_change: row.radiance_change,
            }).or_else(|| {
                let series = radiance_series.as_ref()?;
                let (start, end) = pair_id.split_once('-')?;
                let find = |year: i64| series.iter().find(|point| point.year == year).map(|point| point.radiance);
                let from = find(start.parse().ok()?)?;
                let to = find(end.parse().ok()?)?;
                Some(CellNightLight {
                    pair: pair_id.to_owned(),
                    from_radiance: Some(from),
                    to_radiance: Some(to),
                    radiance_change: Some(to - from),
                })
            })
        }
        None => None,
    };

    Ok(Some(AnalysisCell {
        id: cell.cell_id,
        land_cover_year: cell.land_cover_year,
        cover_ratios,
        ecological_cover_ratio: cell.ecological_cover_ratio,
        night_light,
        radiance_series,
    }))
}
