use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::MySqlPool;
use tower::ServiceExt;

use backend::AppState;
use backend::routes::build_router;
use backend::seed::{SAMPLE_VERSION, seed_sample_release_if_empty};

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time before epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("hz_atlas_{name}_{}_{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

async fn setup_empty_app(pool: MySqlPool) -> (axum::Router, PathBuf, MySqlPool) {
    let temp = unique_temp_dir("empty");
    let data_dir = temp.join("data");
    let tiles_dir = temp.join("tiles");
    std::fs::create_dir_all(&data_dir).unwrap();
    std::fs::create_dir_all(&tiles_dir).unwrap();



    let app = build_router(AppState {
        pool: pool.clone(),
        data_dir,
        tiles_dir,
    });
    (app, temp, pool)
}

async fn setup_seeded_app(pool: MySqlPool) -> (axum::Router, PathBuf) {
    let temp = unique_temp_dir("seeded");
    let data_dir = temp.join("data");
    let tiles_dir = temp.join("tiles");
    std::fs::create_dir_all(&data_dir).unwrap();
    std::fs::create_dir_all(&tiles_dir).unwrap();


    seed_sample_release_if_empty(&pool, &data_dir).await.unwrap();

    let app = build_router(AppState {
        pool,
        data_dir,
        tiles_dir,
    });
    (app, temp)
}

async fn request_json(app: &axum::Router, uri: &str) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&bytes).expect("valid json response");
    (status, json)
}

#[sqlx::test]
async fn health_check_returns_ok(pool: MySqlPool) {
    let (app, temp, _pool) = setup_empty_app(pool).await;
    let response = app
        .oneshot(Request::builder().uri("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(body.as_ref(), b"ok");
    let _ = std::fs::remove_dir_all(temp);
}

#[sqlx::test]
async fn empty_database_returns_catalog_unavailable(pool: MySqlPool) {
    let (app, temp, _pool) = setup_empty_app(pool).await;
    let (status, json) = request_json(&app, "/api/v1/catalog").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(json["error"]["code"], "CATALOG_UNAVAILABLE");
    let _ = std::fs::remove_dir_all(temp);
}

#[sqlx::test]
async fn seeded_catalog_returns_complete_metadata(pool: MySqlPool) {
    let (app, temp) = setup_seeded_app(pool).await;
    let (status, json) = request_json(&app, "/api/v1/catalog").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["version"], SAMPLE_VERSION);
    assert_eq!(json["defaultPair"], "2015-2024");
    assert_eq!(json["landCoverYear"], 2021);
    assert_eq!(json["extent"].as_array().unwrap().len(), 4);
    assert_eq!(json["years"].as_array().unwrap().len(), 3);
    assert_eq!(json["pairs"].as_array().unwrap().len(), 3);
    assert_eq!(json["regions"].as_array().unwrap().len(), 8);
    assert_eq!(json["layers"].as_array().unwrap().len(), 5);
    assert!(json["legends"]["night-light-change"]["items"].is_array());
    assert!(json["sources"]["viirs"]["product"].is_string());
    let _ = std::fs::remove_dir_all(temp);
}

#[sqlx::test]
async fn candidates_endpoint_covers_success_and_error_cases(pool: MySqlPool) {
    let (app, temp) = setup_seeded_app(pool).await;

    // 正常详情
    let (status, json) = request_json(
        &app,
        "/api/v1/candidates/cz-westlake-south?version=2026-11-r1",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["version"], SAMPLE_VERSION);
    assert_eq!(json["id"], "cz-westlake-south");
    assert!(json["metrics"]["fromRadiance"].is_f64());
    assert!(json["selectionCriteria"].as_array().unwrap().len() >= 2);
    assert_eq!(json["radianceSeries"].as_array().unwrap().len(), 3);

    // 缺失 version
    let (status, json) = request_json(&app, "/api/v1/candidates/cz-westlake-south").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "INVALID_QUERY");

    // 未知发布版本
    let (status, json) =
        request_json(&app, "/api/v1/candidates/cz-westlake-south?version=2099-01").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json["error"]["code"], "RELEASE_NOT_FOUND");

    // 未知候选区 ID
    let (status, json) =
        request_json(&app, "/api/v1/candidates/cz-unknown?version=2026-11-r1").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json["error"]["code"], "CANDIDATE_NOT_FOUND");

    let _ = std::fs::remove_dir_all(temp);
}

#[sqlx::test]
async fn statistics_endpoint_validates_defaults_pairs_and_regions(pool: MySqlPool) {
    let (app, temp) = setup_seeded_app(pool).await;

    // 显式指定 regionId
    let (status, json) = request_json(
        &app,
        "/api/v1/statistics?version=2026-11-r1&pair=2015-2024&regionId=330106",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["regionId"], "330106");
    assert!(json["validAreaKm2"].as_f64().unwrap() > 0.0);

    // 省略 regionId 默认返回杭州市全域 330100
    let (status, json) =
        request_json(&app, "/api/v1/statistics?version=2026-11-r1&pair=2015-2024").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["regionId"], "330100");
    assert_eq!(json["candidateCount"], 6);

    // 年份顺序错误
    let (status, json) =
        request_json(&app, "/api/v1/statistics?version=2026-11-r1&pair=2024-2015").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "INVALID_QUERY");

    // 未知年份对
    let (status, json) =
        request_json(&app, "/api/v1/statistics?version=2026-11-r1&pair=2012-2024").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json["error"]["code"], "PAIR_NOT_FOUND");

    // 未知行政区
    let (status, json) = request_json(
        &app,
        "/api/v1/statistics?version=2026-11-r1&pair=2015-2024&regionId=999999",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json["error"]["code"], "REGION_NOT_FOUND");

    let _ = std::fs::remove_dir_all(temp);
}

#[sqlx::test]
async fn analysis_cells_handles_hits_optional_pair_null_masks_and_out_of_bounds(pool: MySqlPool) {
    let (app, temp) = setup_seeded_app(pool).await;

    // 正常命中 + 带 pair
    let (status, json) = request_json(
        &app,
        "/api/v1/analysis-cells?version=2026-11-r1&lon=120.098&lat=30.192&pair=2015-2024",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!json["item"].is_null());
    assert_eq!(json["item"]["nightLight"]["pair"], "2015-2024");
    assert!(!json["item"]["coverRatios"].as_array().unwrap().is_empty());

    // 省略 pair 时 nightLight 为 null
    let (status, json) = request_json(
        &app,
        "/api/v1/analysis-cells?version=2026-11-r1&lon=120.098&lat=30.192",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!json["item"].is_null());
    assert!(json["item"]["nightLight"].is_null());

    // 缺测对照单元保留 null 字段
    let (status, json) = request_json(
        &app,
        "/api/v1/analysis-cells?version=2026-11-r1&lon=118.45&lat=29.55&pair=2015-2024",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["item"]["id"], "HZ-CLOUD-MASK");
    assert_eq!(json["item"]["coverRatios"].as_array().unwrap().len(), 0);
    assert!(json["item"]["ecologicalCoverRatio"].is_null());
    assert!(json["item"]["nightLight"]["fromRadiance"].is_null());
    assert!(json["item"]["nightLight"]["radianceChange"].is_null());

    // 研究区外坐标返回 200 { "item": null }
    let (status, json) = request_json(
        &app,
        "/api/v1/analysis-cells?version=2026-11-r1&lon=110.0&lat=20.0",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(json["item"].is_null());

    // 非法坐标范围或类型
    let (status, json) = request_json(
        &app,
        "/api/v1/analysis-cells?version=2026-11-r1&lon=200&lat=30",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "INVALID_QUERY");

    let (status, json) = request_json(
        &app,
        "/api/v1/analysis-cells?version=2026-11-r1&lon=abc&lat=30",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "INVALID_QUERY");

    let _ = std::fs::remove_dir_all(temp);
}

#[sqlx::test]
async fn static_geojson_is_served_for_seeded_release(pool: MySqlPool) {
    let (app, temp) = setup_seeded_app(pool).await;
    let (status, json) = request_json(&app, "/data/2026-11-r1/candidates.geojson").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["type"], "FeatureCollection");
    assert_eq!(json["features"].as_array().unwrap().len(), 10);
    let _ = std::fs::remove_dir_all(temp);
}

#[sqlx::test]
async fn xyz_tiles_serve_all_layers_and_validate_params(pool: MySqlPool) {
    let (app, temp) = setup_seeded_app(pool).await;
    const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";

    // 4 类专题瓦片命中杭州核心区 (z=9, x=426, y=210)：检查 Indexed PNG 体积与 ETag/304 缓存协商
    for uri in [
        "/tiles/2026-11-r1/night-lights/2024/9/426/210.png",
        "/tiles/2026-11-r1/night-light-change/2015-2024/9/426/210.png",
        "/tiles/2026-11-r1/land-cover/9/426/210.png",
        "/tiles/2026-11-r1/light-ecology-overlap/2015-2024/9/426/210.png",
    ] {
        let resp = app
            .clone()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "failed uri: {uri}");
        assert_eq!(resp.headers().get("content-type").unwrap(), "image/png");
        let etag = resp
            .headers()
            .get("etag")
            .expect("missing etag header")
            .to_str()
            .unwrap()
            .to_string();
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.starts_with(PNG_MAGIC), "not a PNG for {uri}");
        assert!(
            bytes.len() < 4096,
            "expected compact Indexed PNG (<4KB) for {uri}, got {} bytes",
            bytes.len()
        );

        let resp_304 = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .header("if-none-match", etag)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_304.status(), StatusCode::NOT_MODIFIED);
    }

    // 杭州范围外瓦片返回透明 PNG (200 OK)
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/tiles/2026-11-r1/night-lights/2024/9/10/10.png")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    assert!(bytes.starts_with(PNG_MAGIC));

    // 无效后缀 / 越界坐标 -> 400 INVALID_QUERY
    let (status, json) = request_json(
        &app,
        "/tiles/2026-11-r1/land-cover/9/426/210.jpg",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "INVALID_QUERY");

    let (status, json) = request_json(
        &app,
        "/tiles/2026-11-r1/land-cover/9/999/210.png",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "INVALID_QUERY");

    // 未知版本 -> 404 RELEASE_NOT_FOUND
    let (status, json) = request_json(
        &app,
        "/tiles/9999-01/land-cover/9/426/210.png",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json["error"]["code"], "RELEASE_NOT_FOUND");

    // 未知年份 -> 400 INVALID_QUERY
    let (status, json) = request_json(
        &app,
        "/tiles/2026-11-r1/night-lights/2099/9/426/210.png",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "INVALID_QUERY");

    let _ = std::fs::remove_dir_all(temp);
}
