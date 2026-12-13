use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// 统一 RESTful API 错误枚举（对应设计文档第 3.5 节状态码与错误码）
#[derive(Debug, Clone)]
pub enum ApiError {
    InvalidQuery(String),
    ReleaseNotFound(String),
    PairNotFound(String),
    RegionNotFound(String),
    CandidateNotFound(String),
    StatisticsNotFound,
    CatalogUnavailable,
    Internal(String),
}

#[derive(Serialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: String,
}

impl ApiError {
    fn status_and_code(&self) -> (StatusCode, &'static str, String) {
        match self {
            Self::InvalidQuery(msg) => (StatusCode::BAD_REQUEST, "INVALID_QUERY", msg.clone()),
            Self::ReleaseNotFound(version) => (
                StatusCode::NOT_FOUND,
                "RELEASE_NOT_FOUND",
                format!("数据发布版本 {version} 不存在"),
            ),
            Self::PairNotFound(pair) => (
                StatusCode::NOT_FOUND,
                "PAIR_NOT_FOUND",
                format!("该数据发布中不包含年份对 {pair}"),
            ),
            Self::RegionNotFound(region) => (
                StatusCode::NOT_FOUND,
                "REGION_NOT_FOUND",
                format!("该数据发布中不包含行政区 {region}"),
            ),
            Self::CandidateNotFound(id) => (
                StatusCode::NOT_FOUND,
                "CANDIDATE_NOT_FOUND",
                format!("该数据发布中未找到候选区 {id}"),
            ),
            Self::StatisticsNotFound => (
                StatusCode::NOT_FOUND,
                "STATISTICS_NOT_FOUND",
                "未找到对应对比期与行政区的预计算统计记录".to_string(),
            ),
            Self::CatalogUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "CATALOG_UNAVAILABLE",
                "暂无可用的当前数据发布目录".to_string(),
            ),
            Self::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "服务内部处理异常，请稍后重试".to_string(),
            ),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = self.status_and_code();
        if let Self::Internal(ref detail) = self {
            tracing::error!(status = status.as_u16(), code, detail = %detail, "internal server error while serving API request");
        } else {
            tracing::warn!(status = status.as_u16(), code, message = %message, "api error response");
        }
        (status, Json(ErrorEnvelope { error: ErrorBody { code, message } })).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        Self::Internal(format!("database error: {err}"))
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(err: serde_json::Error) -> Self {
        Self::Internal(format!("json serialization/deserialization error: {err}"))
    }
}
