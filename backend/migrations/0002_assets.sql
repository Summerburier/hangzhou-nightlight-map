CREATE TABLE map_assets (
  id BIGINT AUTO_INCREMENT PRIMARY KEY,
  version VARCHAR(96) NOT NULL,
  filename VARCHAR(255) NOT NULL,
  original_path TEXT,
  content LONGBLOB NOT NULL,
  UNIQUE KEY asset_name (version,filename),
  FOREIGN KEY (version) REFERENCES dataset_releases(version) ON DELETE CASCADE
);
CREATE TABLE candidate_months (
  version VARCHAR(96) NOT NULL,
  candidate_id VARCHAR(96) NOT NULL,
  observation_month CHAR(7) NOT NULL,
  observation JSON NOT NULL,
  PRIMARY KEY (version,candidate_id,observation_month),
  FOREIGN KEY (version,candidate_id) REFERENCES candidates(version,candidate_id) ON DELETE CASCADE
);
