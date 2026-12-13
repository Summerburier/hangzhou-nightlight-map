use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YearPair {
    pub id: String,
    pub from_year: i64,
    pub to_year: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegendItem {
    pub label: String,
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Legend {
    pub unit: Option<String>,
    pub items: Vec<LegendItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisConfig {
    pub radiance_unit: String,
    pub ecological_class_codes: Vec<i64>,
    pub brightening_threshold: f64,
    pub method_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegionOption {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub center: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zoom: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapLayer {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub asset_key: Option<String>,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_zoom: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_zoom: Option<i64>,
    pub legend_id: String,
    pub source_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSource {
    pub name: String,
    pub product: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogResponse {
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    pub extent: [f64; 4],
    pub years: Vec<i64>,
    pub pairs: Vec<YearPair>,
    pub default_pair: String,
    pub land_cover_year: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analysis: Option<AnalysisConfig>,
    pub regions: Vec<RegionOption>,
    pub legends: BTreeMap<String, Legend>,
    pub layers: Vec<MapLayer>,
    pub sources: BTreeMap<String, DataSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateMetrics {
    pub from_radiance: Option<f64>,
    pub to_radiance: Option<f64>,
    pub radiance_change: Option<f64>,
    pub ecological_cover_ratio: Option<f64>,
    pub surrounding_radiance_change: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionCriterion {
    pub metric: String,
    pub operator: String,
    pub threshold: f64,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadiancePoint {
    pub year: i64,
    pub radiance: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateDetailResponse {
    pub version: String,
    pub id: String,
    pub name: String,
    pub pair: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub area_km2: f64,
    pub land_cover_year: i64,
    pub metrics: CandidateMetrics,
    pub selection_criteria: Vec<SelectionCriterion>,
    pub source_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radiance_series: Option<Vec<RadiancePoint>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegionalStatisticsResponse {
    pub version: String,
    pub pair: String,
    pub region_id: String,
    pub valid_area_km2: f64,
    pub mean_radiance_change: Option<f64>,
    pub brightened_ecological_area_km2: f64,
    pub candidate_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverRatio {
    pub code: i64,
    pub ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CellNightLight {
    pub pair: String,
    pub from_radiance: Option<f64>,
    pub to_radiance: Option<f64>,
    pub radiance_change: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisCell {
    pub id: String,
    pub land_cover_year: i64,
    pub cover_ratios: Vec<CoverRatio>,
    pub ecological_cover_ratio: Option<f64>,
    pub night_light: Option<CellNightLight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radiance_series: Option<Vec<RadiancePoint>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisCellResponse {
    pub item: Option<AnalysisCell>,
}
