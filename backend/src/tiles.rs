use std::collections::HashMap;
use std::f64::consts::PI;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock, RwLock};

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::AppState;
use crate::error::ApiError;
use crate::repo;
use crate::seed::{
    HANGZHOU_BOUNDARY, SAMPLE_VERSION, point_in_ring, sample_annual_radiance, sample_cover,
};
use crate::validation::{validate_pair, validate_version};

const TILE_SIZE: usize = 256;
const MAX_ZOOM: u32 = 18;
const MAX_CACHE_ENTRIES: usize = 512;

#[derive(Clone)]
struct CachedTile {
    bytes: Arc<Vec<u8>>,
    etag: String,
}

static TRANSPARENT_TILE: OnceLock<CachedTile> = OnceLock::new();
static TILE_CACHE: OnceLock<RwLock<HashMap<String, CachedTile>>> = OnceLock::new();

#[derive(Debug, Clone, Copy)]
enum TileLayerKind {
    NightLights { year: i64 },
    NightLightChange { from_year: i64, to_year: i64 },
    LandCover,
    LightEcologyOverlap { from_year: i64, to_year: i64 },
}

impl TileLayerKind {
    fn cache_tag(self) -> String {
        match self {
            Self::NightLights { year } => format!("nl-{year}"),
            Self::NightLightChange { from_year, to_year } => format!("nlc-{from_year}-{to_year}"),
            Self::LandCover => "lc".to_string(),
            Self::LightEcologyOverlap { from_year, to_year } => {
                format!("leo-{from_year}-{to_year}")
            }
        }
    }
}

fn tile_cache() -> &'static RwLock<HashMap<String, CachedTile>> {
    TILE_CACHE.get_or_init(|| RwLock::new(HashMap::with_capacity(MAX_CACHE_ENTRIES)))
}

fn fnv1a_etag(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("\"{:016x}-{}\"", hash, bytes.len())
}

fn encode_indexed_png(rgba_indices: &[u8], palette: &[[u8; 4]]) -> Result<Vec<u8>, ApiError> {
    let mut rgb_palette = Vec::with_capacity(palette.len() * 3);
    let mut alpha_palette = Vec::with_capacity(palette.len());
    for &[r, g, b, a] in palette {
        rgb_palette.extend_from_slice(&[r, g, b]);
        alpha_palette.push(a);
    }

    let mut buf = Vec::with_capacity(2048);
    {
        let mut encoder = png::Encoder::new(&mut buf, TILE_SIZE as u32, TILE_SIZE as u32);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Default);
        encoder.set_palette(rgb_palette);
        encoder.set_trns(alpha_palette);
        let mut writer = encoder
            .write_header()
            .map_err(|err| ApiError::Internal(format!("png header write error: {err}")))?;
        writer
            .write_image_data(rgba_indices)
            .map_err(|err| ApiError::Internal(format!("png pixel write error: {err}")))?;
    }
    Ok(buf)
}

fn transparent_tile() -> &'static CachedTile {
    TRANSPARENT_TILE.get_or_init(|| {
        let indices = vec![0_u8; TILE_SIZE * TILE_SIZE];
        let bytes = encode_indexed_png(&indices, &[[0, 0, 0, 0]]).unwrap_or_default();
        let etag = fnv1a_etag(&bytes);
        CachedTile {
            bytes: Arc::new(bytes),
            etag,
        }
    })
}

fn parse_tile_coords(z: u32, x: u32, y_png: &str) -> Result<u32, ApiError> {
    let Some(y_str) = y_png.strip_suffix(".png") else {
        return Err(ApiError::InvalidQuery("瓦片路径须以 .png 结尾".to_string()));
    };
    let y: u32 = y_str
        .parse()
        .map_err(|_| ApiError::InvalidQuery("瓦片 y 坐标格式无效".to_string()))?;
    if z > MAX_ZOOM {
        return Err(ApiError::InvalidQuery("瓦片缩放级别超出允许范围 [0, 18]".to_string()));
    }
    let max_idx = 1_u32 << z;
    if x >= max_idx || y >= max_idx {
        return Err(ApiError::InvalidQuery("瓦片行列号超出当前缩放级别范围".to_string()));
    }
    Ok(y)
}

fn tile_y_to_lat(fy: f64) -> f64 {
    (PI * (1.0 - 2.0 * fy)).sinh().atan().to_degrees()
}

fn build_tile_http_response(req_headers: &HeaderMap, cached: &CachedTile) -> Response {
    if let Some(inm) = req_headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
    {
        let matches = inm == "*" || inm.split(',').any(|tag| tag.trim() == cached.etag);
        if matches {
            return Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header(header::ETAG, cached.etag.as_str())
                .header(header::CACHE_CONTROL, "public, max-age=86400, immutable")
                .body(Body::empty())
                .unwrap();
        }
    }

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .header(header::CACHE_CONTROL, "public, max-age=86400, immutable")
        .header(header::ETAG, cached.etag.as_str())
        .body(Body::from(cached.bytes.as_ref().clone()))
        .unwrap()
}

fn round2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

fn quantize_alpha(alpha: f64, min_a: u8, max_a: u8) -> u8 {
    let clamped = (alpha.round() as i32).clamp(i32::from(min_a), i32::from(max_a));
    ((clamped / 8) * 8).clamp(8, 255) as u8
}

fn render_dynamic_tile(
    kind: TileLayerKind,
    extent: [f64; 4],
    z: u32,
    x: u32,
    y: u32,
) -> Result<CachedTile, ApiError> {
    let n = (1_u32 << z) as f64;
    let lon_min = (x as f64) / n * 360.0 - 180.0;
    let lon_max = ((x + 1) as f64) / n * 360.0 - 180.0;
    let lat_max = tile_y_to_lat((y as f64) / n);
    let lat_min = tile_y_to_lat(((y + 1) as f64) / n);

    if lon_max < extent[0] || lon_min > extent[2] || lat_max < extent[1] || lat_min > extent[3] {
        return Ok(transparent_tile().clone());
    }

    let mut indices = vec![0_u8; TILE_SIZE * TILE_SIZE];
    let mut palette: Vec<[u8; 4]> = vec![[0, 0, 0, 0]];
    let mut color_lookup: HashMap<[u8; 4], u8> = HashMap::with_capacity(64);
    color_lookup.insert([0, 0, 0, 0], 0);

    let step = 2_usize;

    for py in (0..TILE_SIZE).step_by(step) {
        let fy = (y as f64 + (py as f64 + 1.0) / (TILE_SIZE as f64)) / n;
        let lat = tile_y_to_lat(fy);
        if lat < extent[1] || lat > extent[3] {
            continue;
        }
        for px in (0..TILE_SIZE).step_by(step) {
            let fx = (x as f64 + (px as f64 + 1.0) / (TILE_SIZE as f64)) / n;
            let lon = fx * 360.0 - 180.0;
            if lon < extent[0] || lon > extent[2] || !point_in_ring(lon, lat, HANGZHOU_BOUNDARY) {
                continue;
            }

            let pixel: Option<[u8; 4]> = match kind {
                TileLayerKind::NightLights { year } => {
                    let val = sample_annual_radiance(lon, lat, year);
                    if val < 2.0 {
                        let a = quantize_alpha(115.0 + (val / 2.0) * 55.0, 112, 176);
                        Some([39, 54, 77, a])
                    } else if val < 8.0 {
                        Some([79, 109, 130, 205])
                    } else if val < 20.0 {
                        Some([206, 137, 81, 228])
                    } else {
                        Some([255, 221, 153, 244])
                    }
                }
                TileLayerKind::NightLightChange { from_year, to_year } => {
                    let delta = round2(
                        sample_annual_radiance(lon, lat, to_year)
                            - sample_annual_radiance(lon, lat, from_year),
                    );
                    if delta < -1.5 {
                        Some([65, 117, 183, 234])
                    } else if delta < -0.5 {
                        Some([88, 148, 186, 196])
                    } else if delta < 0.5 {
                        Some([125, 137, 151, 58])
                    } else if delta < 1.5 {
                        Some([212, 123, 70, 196])
                    } else {
                        Some([244, 154, 72, 234])
                    }
                }
                TileLayerKind::LandCover => {
                    let (ratios, eco_total) = sample_cover(lon, lat);
                    if eco_total >= 0.32 {
                        ratios
                            .into_iter()
                            .max_by(|a, b| a.ratio.total_cmp(&b.ratio))
                            .and_then(|dom| {
                                let rgb = match dom.code {
                                    10 => Some([67, 132, 90]),
                                    80 => Some([68, 143, 168]),
                                    90 => Some([109, 168, 139]),
                                    _ => None,
                                }?;
                                let alpha = quantize_alpha(130.0 + dom.ratio.min(1.0) * 95.0, 128, 232);
                                Some([rgb[0], rgb[1], rgb[2], alpha])
                            })
                    } else {
                        None
                    }
                }
                TileLayerKind::LightEcologyOverlap { from_year, to_year } => {
                    let eco_total = sample_cover(lon, lat).1;
                    let delta = round2(
                        sample_annual_radiance(lon, lat, to_year)
                            - sample_annual_radiance(lon, lat, from_year),
                    );
                    if eco_total >= 0.6 && delta >= 0.5 {
                        if delta >= 1.5 {
                            Some([231, 142, 70, 236])
                        } else {
                            Some([188, 163, 218, 206])
                        }
                    } else {
                        None
                    }
                }
            };

            if let Some(rgba) = pixel {
                let color_idx = if let Some(&idx) = color_lookup.get(&rgba) {
                    idx
                } else if palette.len() < 256 {
                    let next_idx = palette.len() as u8;
                    palette.push(rgba);
                    color_lookup.insert(rgba, next_idx);
                    next_idx
                } else {
                    1
                };
                for dy in 0..step {
                    for dx in 0..step {
                        indices[(py + dy) * TILE_SIZE + (px + dx)] = color_idx;
                    }
                }
            }
        }
    }

    if palette.len() == 1 {
        return Ok(transparent_tile().clone());
    }

    let bytes = encode_indexed_png(&indices, &palette)?;
    let etag = fnv1a_etag(&bytes);
    Ok(CachedTile {
        bytes: Arc::new(bytes),
        etag,
    })
}

async fn serve_static_or_dynamic(
    version: &str,
    rel_path: PathBuf,
    kind: TileLayerKind,
    extent: [f64; 4],
    z: u32,
    x: u32,
    y: u32,
    req_headers: &HeaderMap,
    state: &AppState,
) -> Result<Response, ApiError> {
    let _ = (state, rel_path);
    if version != SAMPLE_VERSION {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }

    let cache_key = format!("{version}:{}:{z}/{x}/{y}", kind.cache_tag());
    if let Ok(guard) = tile_cache().read()
        && let Some(hit) = guard.get(&cache_key)
    {
        return Ok(build_tile_http_response(req_headers, hit));
    }

    let cached = tokio::task::spawn_blocking(move || render_dynamic_tile(kind, extent, z, x, y))
        .await
        .map_err(|err| ApiError::Internal(format!("tile render task panic: {err}")))??;

    if let Ok(mut guard) = tile_cache().write() {
        if guard.len() >= MAX_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(cache_key, cached.clone());
    }

    Ok(build_tile_http_response(req_headers, &cached))
}

pub async fn get_night_lights_tile(
    State(state): State<AppState>,
    req_headers: HeaderMap,
    Path((version_raw, year, z, x, y_png)): Path<(String, i64, u32, u32, String)>,
) -> Result<Response, ApiError> {
    let version = validate_version(&version_raw)?.to_string();
    let y = parse_tile_coords(z, x, &y_png)?;
    let meta = repo::fetch_release(&state.pool, &version).await?;
    if !meta.years.contains(&year) {
        return Err(ApiError::InvalidQuery(format!("该发布中不包含年份 {year}")));
    }

    let rel = PathBuf::from("night-lights")
        .join(year.to_string())
        .join(z.to_string())
        .join(x.to_string())
        .join(format!("{y}.png"));

    serve_static_or_dynamic(
        &version,
        rel,
        TileLayerKind::NightLights { year },
        meta.extent,
        z,
        x,
        y,
        &req_headers,
        &state,
    )
    .await
}

pub async fn get_night_light_change_tile(
    State(state): State<AppState>,
    req_headers: HeaderMap,
    Path((version_raw, pair_raw, z, x, y_png)): Path<(String, String, u32, u32, String)>,
) -> Result<Response, ApiError> {
    let version = validate_version(&version_raw)?.to_string();
    let pair = validate_pair(&pair_raw)?.to_string();
    let y = parse_tile_coords(z, x, &y_png)?;
    let meta = repo::fetch_release(&state.pool, &version).await?;
    let Some(entry) = meta.pairs.iter().find(|p| p.id == pair) else {
        return Err(ApiError::PairNotFound(pair));
    };

    let rel = PathBuf::from("night-light-change")
        .join(&pair)
        .join(z.to_string())
        .join(x.to_string())
        .join(format!("{y}.png"));

    serve_static_or_dynamic(
        &version,
        rel,
        TileLayerKind::NightLightChange {
            from_year: entry.from_year,
            to_year: entry.to_year,
        },
        meta.extent,
        z,
        x,
        y,
        &req_headers,
        &state,
    )
    .await
}

pub async fn get_land_cover_tile(
    State(state): State<AppState>,
    req_headers: HeaderMap,
    Path((version_raw, z, x, y_png)): Path<(String, u32, u32, String)>,
) -> Result<Response, ApiError> {
    let version = validate_version(&version_raw)?.to_string();
    let y = parse_tile_coords(z, x, &y_png)?;
    let meta = repo::fetch_release(&state.pool, &version).await?;

    let rel = PathBuf::from("land-cover")
        .join(z.to_string())
        .join(x.to_string())
        .join(format!("{y}.png"));

    serve_static_or_dynamic(
        &version,
        rel,
        TileLayerKind::LandCover,
        meta.extent,
        z,
        x,
        y,
        &req_headers,
        &state,
    )
    .await
}

pub async fn get_overlap_tile(
    State(state): State<AppState>,
    req_headers: HeaderMap,
    Path((version_raw, pair_raw, z, x, y_png)): Path<(String, String, u32, u32, String)>,
) -> Result<Response, ApiError> {
    let version = validate_version(&version_raw)?.to_string();
    let pair = validate_pair(&pair_raw)?.to_string();
    let y = parse_tile_coords(z, x, &y_png)?;
    let meta = repo::fetch_release(&state.pool, &version).await?;
    let Some(entry) = meta.pairs.iter().find(|p| p.id == pair) else {
        return Err(ApiError::PairNotFound(pair));
    };

    let rel = PathBuf::from("light-ecology-overlap")
        .join(&pair)
        .join(z.to_string())
        .join(x.to_string())
        .join(format!("{y}.png"));

    serve_static_or_dynamic(
        &version,
        rel,
        TileLayerKind::LightEcologyOverlap {
            from_year: entry.from_year,
            to_year: entry.to_year,
        },
        meta.extent,
        z,
        x,
        y,
        &req_headers,
        &state,
    )
    .await
}
