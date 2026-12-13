-- 杭州夜间灯光时空演变与生态空间交互地图：MySQL 初始化表结构
-- 与《前后端功能与RESTful API设计.md》第 4 节完全对齐

CREATE TABLE IF NOT EXISTS dataset_releases (
  version VARCHAR(96) PRIMARY KEY,
  is_current BIGINT NOT NULL DEFAULT 0 CHECK (is_current IN (0, 1)),
  updated_at TEXT,
  extent_json TEXT NOT NULL,
  years_json TEXT NOT NULL,
  pairs_json TEXT NOT NULL,
  default_pair TEXT NOT NULL,
  land_cover_year BIGINT NOT NULL,
  analysis_json TEXT,
  regions_json TEXT NOT NULL,
  legends_json TEXT NOT NULL,
  sources_json TEXT NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  active_release TINYINT GENERATED ALWAYS AS (IF(is_current = 1, 1, NULL)) STORED UNIQUE
);



CREATE TABLE IF NOT EXISTS layers (
  version VARCHAR(96) NOT NULL,
  layer_id VARCHAR(96) NOT NULL,
  sort_order BIGINT NOT NULL DEFAULT 0,
  name TEXT NOT NULL,
  kind VARCHAR(96) NOT NULL CHECK (kind IN ('xyz', 'geojson', 'image')),
  asset_key VARCHAR(96) CHECK (asset_key IS NULL OR asset_key IN ('year', 'pair')),
  url TEXT NOT NULL,
  min_zoom BIGINT,
  max_zoom BIGINT,
  legend_id TEXT NOT NULL,
  source_ids_json TEXT NOT NULL,
  FOREIGN KEY (version) REFERENCES dataset_releases(version) ON DELETE CASCADE,
  PRIMARY KEY (version, layer_id)
);

CREATE TABLE IF NOT EXISTS candidates (
  version VARCHAR(96) NOT NULL,
  candidate_id VARCHAR(96) NOT NULL,
  name TEXT NOT NULL,
  pair VARCHAR(96) NOT NULL,
  region_id VARCHAR(96),
  region_name TEXT,
  summary TEXT,
  area_km2 DOUBLE NOT NULL,
  land_cover_year BIGINT NOT NULL,
  from_radiance DOUBLE,
  to_radiance DOUBLE,
  radiance_change DOUBLE,
  ecological_cover_ratio DOUBLE,
  surrounding_radiance_change DOUBLE,
  selection_criteria_json TEXT NOT NULL,
  source_ids_json TEXT NOT NULL,
  radiance_series_json TEXT,
  geometry_json TEXT NOT NULL,
  FOREIGN KEY (version) REFERENCES dataset_releases(version) ON DELETE CASCADE,
  PRIMARY KEY (version, candidate_id)
);

CREATE INDEX idx_candidates_version_pair
  ON candidates (version, pair);

CREATE TABLE IF NOT EXISTS regional_stats (
  version VARCHAR(96) NOT NULL,
  pair VARCHAR(96) NOT NULL,
  region_id VARCHAR(96) NOT NULL,
  valid_area_km2 DOUBLE NOT NULL,
  mean_radiance_change DOUBLE,
  brightened_ecological_area_km2 DOUBLE NOT NULL,
  candidate_count BIGINT NOT NULL,
  FOREIGN KEY (version) REFERENCES dataset_releases(version) ON DELETE CASCADE,
  PRIMARY KEY (version, pair, region_id)
);

CREATE TABLE IF NOT EXISTS analysis_cells (
  version VARCHAR(96) NOT NULL,
  cell_id VARCHAR(96) NOT NULL,
  land_cover_year BIGINT NOT NULL,
  min_lon DOUBLE NOT NULL,
  min_lat DOUBLE NOT NULL,
  max_lon DOUBLE NOT NULL,
  max_lat DOUBLE NOT NULL,
  cover_ratios_json TEXT NOT NULL,
  ecological_cover_ratio DOUBLE,
  radiance_series_json TEXT,
  FOREIGN KEY (version) REFERENCES dataset_releases(version) ON DELETE CASCADE,
  PRIMARY KEY (version, cell_id)
);

CREATE INDEX idx_analysis_cells_bbox
  ON analysis_cells (version, min_lon, max_lon, min_lat, max_lat);

CREATE TABLE IF NOT EXISTS analysis_cell_night_lights (
  version VARCHAR(96) NOT NULL,
  cell_id VARCHAR(96) NOT NULL,
  pair VARCHAR(96) NOT NULL,
  from_radiance DOUBLE,
  to_radiance DOUBLE,
  radiance_change DOUBLE,
  PRIMARY KEY (version, cell_id, pair),
  FOREIGN KEY (version, cell_id) REFERENCES analysis_cells(version, cell_id) ON DELETE CASCADE
);
