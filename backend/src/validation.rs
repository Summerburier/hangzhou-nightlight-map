use axum::extract::{FromRequestParts, Query};
use axum::http::request::Parts;
use serde::de::DeserializeOwned;

use crate::error::ApiError;

/// 自定义查询参数提取器：将反序列化或缺失参数错误统一转为 JSON `400 INVALID_QUERY`
pub struct ApiQuery<T>(pub T);

impl<S, T> FromRequestParts<S> for ApiQuery<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Send,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        Query::<T>::from_request_parts(parts, state)
            .await
            .map(|Query(value)| Self(value))
            .map_err(|rejection| ApiError::InvalidQuery(format!("请求查询参数无效: {rejection}")))
    }
}

/// 校验数据发布版本号：非空、长度不超过 64、仅允许 `[A-Za-z0-9._-]`
pub fn validate_version(raw: &str) -> Result<&str, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 64
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(ApiError::InvalidQuery("version 参数不能为空且仅允许字母、数字及 ._- 字符".to_string()));
    }
    Ok(trimmed)
}

/// 校验年份对格式 `YYYY-YYYY` 且满足早期年份小于晚期年份
pub fn validate_pair(raw: &str) -> Result<&str, ApiError> {
    let trimmed = raw.trim();
    let Some((from_str, to_str)) = trimmed.split_once('-') else {
        return Err(ApiError::InvalidQuery("pair 参数格式须为 YYYY-YYYY".to_string()));
    };
    if from_str.len() != 4
        || to_str.len() != 4
        || !from_str.bytes().all(|b| b.is_ascii_digit())
        || !to_str.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(ApiError::InvalidQuery("pair 参数格式须为 YYYY-YYYY".to_string()));
    }
    let from_year: i64 = from_str
        .parse()
        .map_err(|_| ApiError::InvalidQuery("pair 起始年份格式无效".to_string()))?;
    let to_year: i64 = to_str
        .parse()
        .map_err(|_| ApiError::InvalidQuery("pair 结束年份格式无效".to_string()))?;
    if from_year >= to_year {
        return Err(ApiError::InvalidQuery("pair 须保证早期年份严格小于晚期年份".to_string()));
    }
    Ok(trimmed)
}

/// 校验非空且安全的资源标识符（如 candidate_id、region_id）
pub fn validate_identifier<'a>(raw: &'a str, field: &str) -> Result<&'a str, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 64
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(ApiError::InvalidQuery(format!("{field} 参数不能为空且仅允许合法标识符字符")));
    }
    Ok(trimmed)
}

/// 校验 WGS84 经纬度坐标（有限数值且在合法经纬度区间内）
pub fn validate_coords(lon: f64, lat: f64) -> Result<(f64, f64), ApiError> {
    if !lon.is_finite() || !(-180.0..=180.0).contains(&lon) {
        return Err(ApiError::InvalidQuery("lon 必须是 [-180, 180] 范围内的有限数值".to_string()));
    }
    if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
        return Err(ApiError::InvalidQuery("lat 必须是 [-90, 90] 范围内的有限数值".to_string()));
    }
    Ok((lon, lat))
}
