use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde_json::json;
use sqlx::{Row, MySqlPool};

use crate::error::ApiError;
use crate::models::{
    AnalysisConfig, CoverRatio, DataSource, Legend, LegendItem, RadiancePoint, RegionOption,
    SelectionCriterion, YearPair,
};

pub const SAMPLE_VERSION: &str = "2026-11-r1";
const UNIT: &str = "nW·cm⁻²·sr⁻¹";

pub(crate) const HANGZHOU_BOUNDARY: &[[f64; 2]] = &[
    [118.88, 30.35],
    [119.16, 30.46],
    [119.48, 30.58],
    [119.78, 30.52],
    [120.06, 30.58],
    [120.38, 30.51],
    [120.68, 30.39],
    [120.72, 30.22],
    [120.46, 30.08],
    [120.35, 29.92],
    [120.05, 29.85],
    [119.84, 29.66],
    [119.56, 29.52],
    [119.35, 29.26],
    [119.04, 29.18],
    [118.72, 29.24],
    [118.42, 29.45],
    [118.38, 29.74],
    [118.58, 29.98],
    [118.76, 30.18],
    [118.88, 30.35],
];

const QIANTANG_RIVER: &[[f64; 2]] = &[
    [118.92, 29.55],
    [119.14, 29.46],
    [119.30, 29.48],
    [119.52, 29.64],
    [119.68, 29.79],
    [119.86, 29.95],
    [119.98, 30.04],
    [120.11, 30.16],
    [120.22, 30.24],
    [120.36, 30.31],
    [120.58, 30.36],
    [120.78, 30.33],
];

const QIANDAO_LAKE: &[[f64; 2]] = &[
    [118.68, 29.62],
    [118.88, 29.68],
    [119.09, 29.61],
    [119.12, 29.49],
    [118.92, 29.45],
    [118.72, 29.52],
    [118.68, 29.62],
];

const WEST_LAKE: &[[f64; 2]] = &[
    [120.132, 30.258],
    [120.156, 30.259],
    [120.159, 30.236],
    [120.134, 30.235],
    [120.132, 30.258],
];

struct UrbanPlume {
    lon: f64,
    lat: f64,
    sx: f64,
    sy: f64,
    angle: f64,
    amp2015: f64,
    g1520: f64,
    g2024: f64,
}

const URBAN_PLUMES: &[UrbanPlume] = &[
    UrbanPlume { lon: 120.176, lat: 30.268, sx: 0.088, sy: 0.068, angle: -0.25, amp2015: 32.0, g1520: 0.06, g2024: 0.04 },
    UrbanPlume { lon: 120.248, lat: 30.188, sx: 0.095, sy: 0.072, angle: 0.35, amp2015: 19.5, g1520: 0.24, g2024: 0.18 },
    UrbanPlume { lon: 120.455, lat: 30.262, sx: 0.135, sy: 0.065, angle: 0.12, amp2015: 11.8, g1520: 0.26, g2024: 0.24 },
    UrbanPlume { lon: 119.992, lat: 30.286, sx: 0.115, sy: 0.048, angle: -0.14, amp2015: 12.2, g1520: 0.42, g2024: 0.22 },
    UrbanPlume { lon: 120.038, lat: 30.382, sx: 0.075, sy: 0.052, angle: 0.20, amp2015: 10.4, g1520: 0.28, g2024: 0.19 },
    UrbanPlume { lon: 120.305, lat: 30.422, sx: 0.085, sy: 0.056, angle: 0.30, amp2015: 14.5, g1520: 0.22, g2024: 0.16 },
    UrbanPlume { lon: 119.738, lat: 30.252, sx: 0.092, sy: 0.046, angle: -0.08, amp2015: 10.2, g1520: 0.25, g2024: 0.32 },
    UrbanPlume { lon: 119.948, lat: 30.064, sx: 0.078, sy: 0.054, angle: 0.45, amp2015: 11.2, g1520: 0.21, g2024: 0.17 },
    UrbanPlume { lon: 120.255, lat: 30.052, sx: 0.072, sy: 0.048, angle: 0.15, amp2015: 7.8, g1520: 0.24, g2024: 0.21 },
    UrbanPlume { lon: 119.692, lat: 29.788, sx: 0.068, sy: 0.044, angle: 0.52, amp2015: 9.2, g1520: 0.19, g2024: 0.15 },
    UrbanPlume { lon: 119.282, lat: 29.476, sx: 0.062, sy: 0.042, angle: 0.22, amp2015: 7.4, g1520: 0.15, g2024: 0.12 },
    UrbanPlume { lon: 119.046, lat: 29.612, sx: 0.052, sy: 0.040, angle: -0.20, amp2015: 7.5, g1520: 0.24, g2024: 0.22 },
];

struct DarkSkySink {
    lon: f64,
    lat: f64,
    rx: f64,
    ry: f64,
    suppress: f64,
    water_weight: f64,
    wetland_weight: f64,
}

const DARK_SKY_SINKS: &[DarkSkySink] = &[
    DarkSkySink { lon: 120.098, lat: 30.192, rx: 0.048, ry: 0.034, suppress: 0.965, water_weight: 0.10, wetland_weight: 0.08 },
    DarkSkySink { lon: 119.935, lat: 30.382, rx: 0.048, ry: 0.032, suppress: 0.92, water_weight: 0.18, wetland_weight: 0.28 },
    DarkSkySink { lon: 120.205, lat: 30.105, rx: 0.048, ry: 0.034, suppress: 0.974, water_weight: 0.30, wetland_weight: 0.14 },
    DarkSkySink { lon: 119.782, lat: 30.210, rx: 0.050, ry: 0.030, suppress: 0.93, water_weight: 0.36, wetland_weight: 0.16 },
    DarkSkySink { lon: 119.992, lat: 30.015, rx: 0.044, ry: 0.028, suppress: 0.92, water_weight: 0.28, wetland_weight: 0.20 },
    DarkSkySink { lon: 120.015, lat: 30.228, rx: 0.044, ry: 0.030, suppress: 0.955, water_weight: 0.12, wetland_weight: 0.22 },
    DarkSkySink { lon: 119.642, lat: 29.825, rx: 0.046, ry: 0.030, suppress: 0.91, water_weight: 0.18, wetland_weight: 0.10 },
    DarkSkySink { lon: 118.960, lat: 29.555, rx: 0.240, ry: 0.130, suppress: 0.93, water_weight: 0.68, wetland_weight: 0.10 },
    DarkSkySink { lon: 120.144, lat: 30.247, rx: 0.020, ry: 0.018, suppress: 0.78, water_weight: 0.74, wetland_weight: 0.08 },
];

struct DimmingZone {
    lon: f64,
    lat: f64,
    rx: f64,
    ry: f64,
    base2015: f64,
    drop1520: f64,
    drop2024: f64,
}

const DIMMING_ZONES: &[DimmingZone] = &[
    DimmingZone { lon: 120.148, lat: 30.365, rx: 0.048, ry: 0.034, base2015: 4.8, drop1520: 1.85, drop2024: 1.15 },
    DimmingZone { lon: 120.055, lat: 30.295, rx: 0.034, ry: 0.025, base2015: 3.8, drop1520: 0.95, drop2024: 1.25 },
    DimmingZone { lon: 119.908, lat: 29.992, rx: 0.042, ry: 0.028, base2015: 4.2, drop1520: 1.55, drop2024: 0.95 },
];

struct SeedCandidateSpec {
    id: &'static str,
    name: &'static str,
    pair: &'static str,
    region_id: &'static str,
    region_name: &'static str,
    summary: &'static str,
    center: [f64; 2],
    ring: &'static [[f64; 2]],
}

const CANDIDATE_SPECS: &[SeedCandidateSpec] = &[
    SeedCandidateSpec {
        id: "cz-westlake-south",
        name: "西湖群山南麓·之江生态缘",
        pair: "2015-2024",
        region_id: "330106",
        region_name: "西湖区",
        summary: "紧邻钱塘江北岸与五云山—之江林区，外围滨江与转塘建设增亮显著，核心山谷仍维持低夜光暗夜基底。",
        center: [120.098, 30.192],
        ring: &[[120.072, 30.204], [120.118, 30.206], [120.124, 30.180], [120.086, 30.174], [120.068, 30.188], [120.072, 30.204]],
    },
    SeedCandidateSpec {
        id: "cz-liangzhu-wetland",
        name: "良渚—瓶窑北部湿林过渡带",
        pair: "2015-2024",
        region_id: "330110",
        region_name: "余杭区",
        summary: "处于良渚组团北缘与北湖草荡林湿交错带，2015–2024 年间南侧城镇路网照明持续扩张，需关注湿地北缘暗夜生境保护。",
        center: [119.935, 30.382],
        ring: &[[119.906, 30.396], [119.958, 30.400], [119.966, 30.370], [119.922, 30.364], [119.900, 30.379], [119.906, 30.396]],
    },
    SeedCandidateSpec {
        id: "cz-xianghu-ridge",
        name: "湘湖—石岩山南翼生态走廊",
        pair: "2015-2024",
        region_id: "330109",
        region_name: "萧山区",
        summary: "湘湖水体与南部石岩山林带交界处，处于萧山主城与南部临浦组团夹击下的暗夜生态微廊道。",
        center: [120.205, 30.105],
        ring: &[[120.182, 30.118], [120.226, 30.120], [120.230, 30.092], [120.192, 30.088], [120.178, 30.103], [120.182, 30.118]],
    },
    SeedCandidateSpec {
        id: "cz-qingshan-edge",
        name: "青山湖西南湿地与林缘带",
        pair: "2015-2024",
        region_id: "330112",
        region_name: "临安区",
        summary: "青山湖水面及南侧浅丘林地，北岸科技城向西延伸带来湖岸夜光抬升梯度，湖湾南侧维持优质暗夜水林空间。",
        center: [119.782, 30.210],
        ring: &[[119.754, 30.223], [119.806, 30.225], [119.812, 30.197], [119.764, 30.195], [119.750, 30.209], [119.754, 30.223]],
    },
    SeedCandidateSpec {
        id: "cz-fuchun-bend",
        name: "富春江东洲湿地南岸山谷",
        pair: "2015-2024",
        region_id: "330111",
        region_name: "富阳区",
        summary: "富春江江心洲与南岸山地森林连接带，沿江交通廊道增亮背景下内部仍保留高比例水林暗夜空间。",
        center: [119.992, 30.015],
        ring: &[[119.966, 30.028], [120.014, 30.030], [120.018, 30.002], [119.974, 29.998], [119.962, 30.014], [119.966, 30.028]],
    },
    SeedCandidateSpec {
        id: "cz-qiandao-east",
        name: "千岛湖东南湖湾暗夜保育单元",
        pair: "2015-2024",
        region_id: "330127",
        region_name: "淳安县",
        summary: "千岛湖东南湖湾与深丘林地交错带，全区暗夜质量极佳，北侧城镇连接线存在微弱外围光梯度。",
        center: [119.065, 29.555],
        ring: &[[119.035, 29.572], [119.092, 29.574], [119.098, 29.538], [119.045, 29.535], [119.030, 29.554], [119.035, 29.572]],
    },
    SeedCandidateSpec {
        id: "cz-yuhang-2015-2020",
        name: "五常—闲林南翼林缘（2015–2020）",
        pair: "2015-2020",
        region_id: "330110",
        region_name: "余杭区",
        summary: "2015–2020 年城西科创大走廊建设高峰期北侧夜光快速攀升，与南翼小和山—闲林山脊暗夜带形成显著梯度。",
        center: [120.015, 30.228],
        ring: &[[119.990, 30.241], [120.036, 30.243], [120.040, 30.215], [119.998, 30.212], [119.988, 30.227], [119.990, 30.241]],
    },
    SeedCandidateSpec {
        id: "cz-tonglu-2015-2020",
        name: "桐庐富春山居北岸绿楔（2015–2020）",
        pair: "2015-2020",
        region_id: "330122",
        region_name: "桐庐县",
        summary: "富春江北岸山林绿楔，南侧河谷县城与沿江走廊增亮明显，绿楔内部保持完整低亮森林生态基底。",
        center: [119.642, 29.825],
        ring: &[[119.614, 29.839], [119.666, 29.841], [119.672, 29.811], [119.622, 29.808], [119.610, 29.824], [119.614, 29.839]],
    },
    SeedCandidateSpec {
        id: "cz-qingshan-2020-2024",
        name: "青山湖科技城南侧水林带（2020–2024）",
        pair: "2020-2024",
        region_id: "330112",
        region_name: "临安区",
        summary: "2020–2024 年北岸产业园区夜间照明持续向湖岸扩展，南侧水林生态带构成关键光污染缓冲屏障。",
        center: [119.782, 30.210],
        ring: &[[119.758, 30.222], [119.804, 30.223], [119.808, 30.197], [119.766, 30.195], [119.755, 30.209], [119.758, 30.222]],
    },
    SeedCandidateSpec {
        id: "cz-westlake-2020-2024",
        name: "云栖—五云山生态保护核心（2020–2024）",
        pair: "2020-2024",
        region_id: "330106",
        region_name: "西湖区",
        summary: "周边滨江与之江组团夜光稳步抬升，五云山—云栖山脊竹林维持稳定低辐亮度暗夜生境。",
        center: [120.098, 30.192],
        ring: &[[120.078, 30.204], [120.118, 30.205], [120.122, 30.181], [120.084, 30.178], [120.075, 30.192], [120.078, 30.204]],
    },
];

fn round2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

fn round1(val: f64) -> f64 {
    (val * 10.0).round() / 10.0
}

pub(crate) fn point_in_ring(lon: f64, lat: f64, ring: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let mut j = ring.len().saturating_sub(1);
    for i in 0..ring.len() {
        let xi = ring[i][0];
        let yi = ring[i][1];
        let xj = ring[j][0];
        let yj = ring[j][1];
        let intersect = (yi > lat) != (yj > lat)
            && lon < ((xj - xi) * (lat - yi)) / (yj - yi + 1e-12) + xi;
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn distance_to_polyline(lon: f64, lat: f64, line: &[[f64; 2]]) -> f64 {
    let cos_lat = 0.867;
    let mut min_dist = f64::INFINITY;
    for win in line.windows(2) {
        let ax = win[0][0] * cos_lat;
        let ay = win[0][1];
        let bx = win[1][0] * cos_lat;
        let by = win[1][1];
        let px = lon * cos_lat;
        let py = lat;
        let dx = bx - ax;
        let dy = by - ay;
        let len_sq = dx * dx + dy * dy;
        let t = if len_sq > 0.0 {
            (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let dist = (px - (ax + t * dx)).hypot(py - (ay + t * dy));
        if dist < min_dist {
            min_dist = dist;
        }
    }
    min_dist
}

fn spatial_texture(lon: f64, lat: f64) -> f64 {
    let u = (lon - 119.5) * 18.0;
    let v = (lat - 29.8) * 20.0;
    let o1 = (u * 0.85 + v.cos() * 0.92).sin() * (v * 0.78 - (u * 0.64).sin()).cos();
    let o2 = 0.5 * (u * 2.3 - v * 1.9 + 1.1).sin() * (u * 1.7 + v * 2.5).cos();
    let o3 = 0.25 * (u * 5.4 + v * 4.7).sin() * (v * 6.1 - u * 3.8).cos();
    (o1 + o2 + o3) / 1.75
}

pub(crate) fn sample_annual_radiance(lon: f64, lat: f64, year: i64) -> f64 {
    let tex = spatial_texture(lon, lat);
    let mod_factor = 1.0 + 0.22 * tex;
    let t1520 = (((year - 2015) as f64) / 5.0).clamp(0.0, 1.0);
    let t2024 = (((year - 2020) as f64) / 4.0).clamp(0.0, 1.0);

    let mut rad = 0.16 + 0.06 * (tex + 1.0);
    for p in URBAN_PLUMES {
        let dx = lon - p.lon;
        let dy = (lat - p.lat) * 1.12;
        let c = p.angle.cos();
        let s = p.angle.sin();
        let rx = (dx * c + dy * s) / p.sx;
        let ry = (-dx * s + dy * c) / p.sy;
        let w = (-0.5 * (rx * rx + ry * ry)).exp();
        if w < 0.002 {
            continue;
        }
        let ring_factor = 1.0 + 0.65 * w * (1.0 - w) * 4.0;
        let g = 1.0 + p.g1520 * t1520 * ring_factor + p.g2024 * t2024 * ring_factor;
        rad += p.amp2015 * w * g * mod_factor;
    }

    let d_river = distance_to_polyline(lon, lat, QIANTANG_RIVER);
    if d_river < 0.055 && lon > 119.25 {
        let river_belt = (-(d_river / 0.028).powi(2)).exp();
        rad += river_belt * (1.25 + 0.55 * t1520 + 0.45 * t2024) * (0.85 + 0.25 * tex);
    }

    for z in DIMMING_ZONES {
        let d2 = ((lon - z.lon) / z.rx).powi(2) + ((lat - z.lat) / z.ry).powi(2);
        if d2 < 6.0 {
            let k = (-0.5 * d2).exp();
            rad += k * (z.base2015 - z.drop1520 * t1520 - z.drop2024 * t2024).max(0.4);
        }
    }

    let mut keep = 1.0;
    for s in DARK_SKY_SINKS {
        let d2 = ((lon - s.lon) / s.rx).powi(2) + ((lat - s.lat) / s.ry).powi(2);
        if d2 < 5.5 {
            keep *= 1.0 - s.suppress * (-0.52 * d2).exp();
        }
    }

    round2((rad * keep).max(0.08))
}

pub(crate) fn sample_cover(lon: f64, lat: f64) -> (Vec<CoverRatio>, f64) {
    let tex = spatial_texture(lon, lat);
    let d_river = distance_to_polyline(lon, lat, QIANTANG_RIVER);
    let in_qiandao = point_in_ring(lon, lat, QIANDAO_LAKE);
    let in_west_lake = point_in_ring(lon, lat, WEST_LAKE);

    let mut sink_water = if in_qiandao {
        0.82
    } else if in_west_lake {
        0.84
    } else if d_river < 0.014 {
        (0.014 - d_river) * 48.0
    } else {
        0.0
    };
    let mut sink_wetland = if d_river < 0.028 {
        (0.028 - d_river) * 6.5
    } else {
        0.03
    };
    let mut sink_boost = 0.0_f64;

    for s in DARK_SKY_SINKS {
        let d2 = ((lon - s.lon) / s.rx).powi(2) + ((lat - s.lat) / s.ry).powi(2);
        if d2 < 4.0 {
            let k = (-0.6 * d2).exp();
            sink_water = sink_water.max(s.water_weight * k);
            sink_wetland = sink_wetland.max(s.wetland_weight * k);
            sink_boost = sink_boost.max(k);
        }
    }

    let rad_2021 = sample_annual_radiance(lon, lat, 2021);
    let urban_intensity = ((rad_2021 / 18.0).min(1.0)).powf(0.72).min(0.92);
    let water_ratio = round2((sink_water + 0.02 * (tex + 1.0)).clamp(0.01, 0.84));
    let wetland_ratio = round2((sink_wetland * (1.0 - urban_intensity * 0.65)).clamp(0.01, 0.88 - water_ratio));
    let max_natural_cap = round2((0.91 - 0.04 * tex.abs()).max(0.12));
    let raw_tree = (0.76 * (1.0 - urban_intensity) + 0.24 * sink_boost + 0.05 * tex)
        * (1.0 - water_ratio * 0.85);
    let tree_ratio = round2(raw_tree.clamp(0.02, (max_natural_cap - water_ratio - wetland_ratio).max(0.02)));

    let mut ratios = Vec::new();
    for (code, ratio) in [(10, tree_ratio), (80, water_ratio), (90, wetland_ratio)] {
        if ratio >= 0.02 {
            ratios.push(CoverRatio { code, ratio });
        }
    }
    let eco_total = round2(ratios.iter().map(|r| r.ratio).sum::<f64>().min(1.0));
    (ratios, eco_total)
}

fn polygon_area_km2(ring: &[[f64; 2]]) -> f64 {
    let mut sum = 0.0;
    let cos_lat = (29.9_f64.to_radians()).cos();
    let km_per_deg_lon = 111.32 * cos_lat;
    let km_per_deg_lat = 110.85;
    for win in ring.windows(2) {
        let x1 = win[0][0] * km_per_deg_lon;
        let y1 = win[0][1] * km_per_deg_lat;
        let x2 = win[1][0] * km_per_deg_lon;
        let y2 = win[1][1] * km_per_deg_lat;
        sum += x1 * y2 - x2 * y1;
    }
    round2((sum * 0.5).abs())
}

fn classify_region(lon: f64, lat: f64) -> &'static str {
    const ANCHORS: &[(&str, f64, f64, f64)] = &[
        ("330106", 120.12, 30.23, 1.25),
        ("330110", 119.98, 30.35, 1.00),
        ("330109", 120.28, 30.14, 0.95),
        ("330111", 119.93, 30.03, 0.95),
        ("330112", 119.56, 30.24, 0.78),
        ("330122", 119.66, 29.79, 0.88),
        ("330127", 118.98, 29.55, 0.72),
    ];
    let mut best_id = "330127";
    let mut best_score = f64::INFINITY;
    for &(id, ax, ay, w) in ANCHORS {
        let score = ((lon - ax) * 0.87).hypot(lat - ay) * w;
        if score < best_score {
            best_score = score;
            best_id = id;
        }
    }
    best_id
}

/// 若数据库中尚无任何数据发布，则在事务中幂等初始化杭州样例发布 `2026-11-r1` 与 GeoJSON 文件
pub async fn seed_sample_release_if_empty(pool: &MySqlPool, data_dir: &Path) -> Result<(), ApiError> {
    let existing = sqlx::query("SELECT COUNT(*) AS cnt FROM dataset_releases")
        .fetch_one(pool)
        .await?;
    let count: i64 = existing.try_get("cnt")?;
    if count > 0 {
        tracing::info!(existing_releases = count, "skipping sample seed; database already initialized");
        return Ok(());
    }

    let years = vec![2015_i64, 2020_i64, 2024_i64];
    let pairs = vec![
        YearPair { id: "2015-2020".to_string(), from_year: 2015, to_year: 2020 },
        YearPair { id: "2015-2024".to_string(), from_year: 2015, to_year: 2024 },
        YearPair { id: "2020-2024".to_string(), from_year: 2020, to_year: 2024 },
    ];
    let extent = [118.31_f64, 29.04_f64, 120.79_f64, 30.62_f64];
    let analysis = AnalysisConfig {
        radiance_unit: UNIT.to_string(),
        ecological_class_codes: vec![10, 80, 90],
        brightening_threshold: 0.5,
        method_summary: "在双期均有效且已对齐的 VIIRS 像元上计算「晚期减早期」，叠置 ESA WorldCover 2021 林地/水体/湿地占比（聚合至夜光分析网格），筛选夜间仍具黑夜基底且周边呈增亮胁迫的生态关注区。".to_string(),
    };

    let regions = vec![
        RegionOption { id: "330100".to_string(), name: "杭州市全域".to_string(), center: Some([119.65, 29.88]), zoom: Some(9.0) },
        RegionOption { id: "330106".to_string(), name: "西湖区 · 钱塘江北岸".to_string(), center: Some([120.11, 30.22]), zoom: Some(11.4) },
        RegionOption { id: "330110".to_string(), name: "余杭区 · 良渚生态带".to_string(), center: Some([119.97, 30.34]), zoom: Some(11.2) },
        RegionOption { id: "330109".to_string(), name: "萧山区 · 湘湖走廊".to_string(), center: Some([120.23, 30.12]), zoom: Some(11.2) },
        RegionOption { id: "330111".to_string(), name: "富阳区 · 富春江沿岸".to_string(), center: Some([119.93, 30.04]), zoom: Some(11.0) },
        RegionOption { id: "330112".to_string(), name: "临安区 · 青山湖与天目山麓".to_string(), center: Some([119.62, 30.25]), zoom: Some(10.6) },
        RegionOption { id: "330122".to_string(), name: "桐庐县 · 富春山水廊道".to_string(), center: Some([119.66, 29.80]), zoom: Some(10.8) },
        RegionOption { id: "330127".to_string(), name: "淳安县 · 千岛湖生态保育区".to_string(), center: Some([119.04, 29.58]), zoom: Some(10.4) },
    ];

    let mut legends: BTreeMap<String, Legend> = BTreeMap::new();
    legends.insert(
        "night-lights".to_string(),
        Legend {
            unit: Some(UNIT.to_string()),
            items: vec![
                LegendItem { label: "极低 / 暗夜基底".to_string(), color: Some("#27364d".to_string()), min: None, max: Some(2.0), code: None },
                LegendItem { label: "较低亮度".to_string(), color: Some("#4f6d82".to_string()), min: Some(2.0), max: Some(8.0), code: None },
                LegendItem { label: "中等亮度".to_string(), color: Some("#ce8951".to_string()), min: Some(8.0), max: Some(20.0), code: None },
                LegendItem { label: "高亮度核心".to_string(), color: Some("#ffdd99".to_string()), min: Some(20.0), max: None, code: None },
                LegendItem { label: "无数据 / 缺测".to_string(), color: None, min: None, max: None, code: None },
            ],
        },
    );
    legends.insert(
        "night-light-change".to_string(),
        Legend {
            unit: Some(UNIT.to_string()),
            items: vec![
                LegendItem { label: "显著减弱".to_string(), color: Some("#4175B7".to_string()), min: None, max: Some(-1.5), code: None },
                LegendItem { label: "轻微减弱".to_string(), color: Some("#5894BA".to_string()), min: Some(-1.5), max: Some(-0.5), code: None },
                LegendItem { label: "基本稳定".to_string(), color: Some("#7D8997".to_string()), min: Some(-0.5), max: Some(0.5), code: None },
                LegendItem { label: "轻微增强".to_string(), color: Some("#D47B46".to_string()), min: Some(0.5), max: Some(1.5), code: None },
                LegendItem { label: "显著增强".to_string(), color: Some("#F49A48".to_string()), min: Some(1.5), max: None, code: None },
                LegendItem { label: "无数据 / 缺测".to_string(), color: None, min: None, max: None, code: None },
            ],
        },
    );
    legends.insert(
        "land-cover".to_string(),
        Legend {
            unit: None,
            items: vec![
                LegendItem { label: "树木覆盖 / 林地".to_string(), color: Some("#43845A".to_string()), min: None, max: None, code: Some(10) },
                LegendItem { label: "永久水体".to_string(), color: Some("#448FA8".to_string()), min: None, max: None, code: Some(80) },
                LegendItem { label: "草本湿地".to_string(), color: Some("#6DA88B".to_string()), min: None, max: None, code: Some(90) },
                LegendItem { label: "非生态 / 无数据".to_string(), color: None, min: None, max: None, code: None },
            ],
        },
    );
    legends.insert(
        "light-ecology-overlap".to_string(),
        Legend {
            unit: None,
            items: vec![
                LegendItem { label: "生态空间内显著增亮（≥1.5）".to_string(), color: Some("#E78E46".to_string()), min: None, max: None, code: None },
                LegendItem { label: "生态空间边缘轻度增亮（0.5–1.5）".to_string(), color: Some("#BCA3DA".to_string()), min: None, max: None, code: None },
                LegendItem { label: "非重叠或无数据".to_string(), color: None, min: None, max: None, code: None },
            ],
        },
    );
    legends.insert(
        "candidate-zones".to_string(),
        Legend {
            unit: None,
            items: vec![
                LegendItem { label: "重点核查候选区边界".to_string(), color: Some("#4FE0C1".to_string()), min: None, max: None, code: None },
                LegendItem { label: "当前选中 / 高亮候选区".to_string(), color: Some("#FFFA00".to_string()), min: None, max: None, code: None },
            ],
        },
    );

    let mut sources: BTreeMap<String, DataSource> = BTreeMap::new();
    sources.insert(
        "viirs".to_string(),
        DataSource {
            name: "NOAA/VIIRS 年度夜间灯光（Annual VNL V2.2）".to_string(),
            product: "Annual VNL V2.2".to_string(),
            url: "https://eogdata.mines.edu/products/vnl/".to_string(),
        },
    );
    sources.insert(
        "worldcover".to_string(),
        DataSource {
            name: "ESA WorldCover 2021 土地覆盖参照".to_string(),
            product: "v200".to_string(),
            url: "https://esa-worldcover.org/en/data-access".to_string(),
        },
    );

    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        INSERT INTO dataset_releases (
            version, is_current, updated_at, extent_json, years_json, pairs_json,
            default_pair, land_cover_year, analysis_json, regions_json, legends_json, sources_json
        ) VALUES (?, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(SAMPLE_VERSION)
    .bind("2026-11-29")
    .bind(serde_json::to_string(&extent)?)
    .bind(serde_json::to_string(&years)?)
    .bind(serde_json::to_string(&pairs)?)
    .bind("2015-2024")
    .bind(2021_i64)
    .bind(Some(serde_json::to_string(&analysis)?))
    .bind(serde_json::to_string(&regions)?)
    .bind(serde_json::to_string(&legends)?)
    .bind(serde_json::to_string(&sources)?)
    .execute(&mut *tx)
    .await?;

    let layers = [
        (0_i64, "night-lights", "夜间灯光分布", "xyz", Some("year"), format!("/tiles/{SAMPLE_VERSION}/night-lights/{{year}}/{{z}}/{{x}}/{{y}}.png"), Some(7_i64), Some(13_i64), "night-lights", vec!["viirs"]),
        (1, "night-light-change", "夜间灯光变化", "xyz", Some("pair"), format!("/tiles/{SAMPLE_VERSION}/night-light-change/{{pair}}/{{z}}/{{x}}/{{y}}.png"), Some(7), Some(13), "night-light-change", vec!["viirs"]),
        (2, "land-cover", "生态空间分布", "xyz", None, format!("/tiles/{SAMPLE_VERSION}/land-cover/{{z}}/{{x}}/{{y}}.png"), Some(7), Some(14), "land-cover", vec!["worldcover"]),
        (3, "light-ecology-overlap", "夜光—生态关系", "xyz", Some("pair"), format!("/tiles/{SAMPLE_VERSION}/light-ecology-overlap/{{pair}}/{{z}}/{{x}}/{{y}}.png"), Some(7), Some(13), "light-ecology-overlap", vec!["viirs", "worldcover"]),
        (4, "candidate-zones", "重点核查候选区", "geojson", None, format!("/data/{SAMPLE_VERSION}/candidates.geojson"), None, None, "candidate-zones", vec!["viirs", "worldcover"]),
    ];

    for (order, id, name, kind, asset_key, url, min_z, max_z, legend_id, src_ids) in layers {
        sqlx::query(
            r#"
            INSERT INTO layers (
                version, layer_id, sort_order, name, kind, asset_key, url,
                min_zoom, max_zoom, legend_id, source_ids_json
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(SAMPLE_VERSION)
        .bind(id)
        .bind(order)
        .bind(name)
        .bind(kind)
        .bind(asset_key)
        .bind(url)
        .bind(min_z)
        .bind(max_z)
        .bind(legend_id)
        .bind(serde_json::to_string(&src_ids)?)
        .execute(&mut *tx)
        .await?;
    }

    let mut geojson_features = Vec::with_capacity(CANDIDATE_SPECS.len());

    for spec in CANDIDATE_SPECS {
        let (from_yr_str, to_yr_str) = spec.pair.split_once('-').unwrap_or(("2015", "2024"));
        let from_year: i64 = from_yr_str.parse().unwrap_or(2015);
        let to_year: i64 = to_yr_str.parse().unwrap_or(2024);

        let min_lon = spec.ring.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        let max_lon = spec.ring.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        let min_lat = spec.ring.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        let max_lat = spec.ring.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);

        let mut inside_from = Vec::new();
        let mut inside_to = Vec::new();
        let mut inside_eco = Vec::new();
        let mut inside_series: Vec<Vec<f64>> = vec![Vec::new(); years.len()];

        for i in 0..=6 {
            for j in 0..=6 {
                let lon = min_lon + (max_lon - min_lon) * (i as f64) / 6.0;
                let lat = min_lat + (max_lat - min_lat) * (j as f64) / 6.0;
                if point_in_ring(lon, lat, spec.ring) {
                    inside_from.push(sample_annual_radiance(lon, lat, from_year));
                    inside_to.push(sample_annual_radiance(lon, lat, to_year));
                    inside_eco.push(sample_cover(lon, lat).1);
                    for (idx, yr) in years.iter().enumerate() {
                        inside_series[idx].push(sample_annual_radiance(lon, lat, *yr));
                    }
                }
            }
        }

        let avg = |vals: &[f64]| -> f64 {
            if vals.is_empty() {
                0.0
            } else {
                round2(vals.iter().sum::<f64>() / (vals.len() as f64))
            }
        };

        let from_rad = avg(&inside_from);
        let to_rad = avg(&inside_to);
        let rad_change = round2(to_rad - from_rad);
        let eco_ratio = avg(&inside_eco);

        let mut ring_changes = Vec::new();
        for deg in (0..360).step_by(24) {
            let rad = (deg as f64).to_radians();
            for radius in [0.046_f64, 0.064_f64] {
                let slon = spec.center[0] + rad.cos() * radius * 1.12;
                let slat = spec.center[1] + rad.sin() * radius;
                if point_in_ring(slon, slat, HANGZHOU_BOUNDARY) {
                    let delta = sample_annual_radiance(slon, slat, to_year)
                        - sample_annual_radiance(slon, slat, from_year);
                    ring_changes.push(delta.min(3.4));
                }
            }
        }
        ring_changes.sort_by(|a, b| b.total_cmp(a));
        let top_len = ((ring_changes.len() as f64) * 0.45).ceil().max(1.0) as usize;
        let surr_change = if ring_changes.is_empty() {
            None
        } else {
            let slice = &ring_changes[..top_len.min(ring_changes.len())];
            Some(round2(slice.iter().sum::<f64>() / (slice.len() as f64)))
        };

        let series: Vec<RadiancePoint> = years
            .iter()
            .enumerate()
            .map(|(idx, &yr)| RadiancePoint {
                year: yr,
                radiance: avg(&inside_series[idx]),
            })
            .collect();

        let criteria = vec![
            SelectionCriterion {
                metric: "toRadiance".to_string(),
                operator: "lte".to_string(),
                threshold: 2.0,
                label: format!("区内维持暗夜低辐亮度基底（当前均值 {to_rad:.2} ≤ 2.0 {UNIT}）"),
            },
            SelectionCriterion {
                metric: "ecologicalCoverRatio".to_string(),
                operator: "gte".to_string(),
                threshold: 0.6,
                label: format!("林地/水体/湿地复合生态占比达 {:.0}%（阈值 ≥ 60%）", eco_ratio * 100.0),
            },
            SelectionCriterion {
                metric: "surroundingRadianceChange".to_string(),
                operator: "gte".to_string(),
                threshold: 0.45,
                label: format!(
                    "外围邻接走廊存在增亮胁迫（缓冲上沿均值 {}{} {UNIT}）",
                    if surr_change.unwrap_or(0.0) >= 0.0 { "+" } else { "" },
                    surr_change.map(|v| format!("{v:.2}")).unwrap_or_else(|| "—".to_string())
                ),
            },
        ];

        let area_km2 = polygon_area_km2(spec.ring);
        let geometry = json!({
            "type": "Polygon",
            "coordinates": [spec.ring],
        });

        sqlx::query(
            r#"
            INSERT INTO candidates (
                version, candidate_id, name, pair, region_id, region_name, summary,
                area_km2, land_cover_year, from_radiance, to_radiance, radiance_change,
                ecological_cover_ratio, surrounding_radiance_change,
                selection_criteria_json, source_ids_json, radiance_series_json, geometry_json
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(SAMPLE_VERSION)
        .bind(spec.id)
        .bind(spec.name)
        .bind(spec.pair)
        .bind(spec.region_id)
        .bind(spec.region_name)
        .bind(spec.summary)
        .bind(area_km2)
        .bind(2021_i64)
        .bind(Some(from_rad))
        .bind(Some(to_rad))
        .bind(Some(rad_change))
        .bind(Some(eco_ratio))
        .bind(surr_change)
        .bind(serde_json::to_string(&criteria)?)
        .bind(serde_json::to_string(&vec!["viirs", "worldcover"])?)
        .bind(Some(serde_json::to_string(&series)?))
        .bind(geometry.to_string())
        .execute(&mut *tx)
        .await?;

        geojson_features.push(json!({
            "type": "Feature",
            "id": spec.id,
            "properties": {
                "id": spec.id,
                "name": spec.name,
                "pair": spec.pair,
                "regionId": spec.region_id,
                "regionName": spec.region_name,
                "summary": spec.summary,
            },
            "geometry": geometry,
        }));
    }

    // 预计算各期 × 各区统计并写入杭州分析网格（约 0.05° 分辨率覆盖全域）
    let d_lon = 0.05_f64;
    let d_lat = 0.045_f64;
    let cell_area_km2 =
        (d_lon * 111.32 * 29.9_f64.to_radians().cos()) * (d_lat * 110.85);

    struct StatAccum {
        valid_cells: usize,
        sum_change: f64,
        eco_bright_cells: usize,
    }
    let mut stats_map: HashMap<(String, String), StatAccum> = HashMap::new();
    for p in &pairs {
        for r in &regions {
            stats_map.insert(
                (p.id.clone(), r.id.clone()),
                StatAccum { valid_cells: 0, sum_change: 0.0, eco_bright_cells: 0 },
            );
        }
    }

    let rows = ((extent[3] - extent[1]) / d_lat).ceil() as usize;
    let cols = ((extent[2] - extent[0]) / d_lon).ceil() as usize;
    let mut seeded_cells = 0_usize;

    for row in 0..rows {
        let min_lat = extent[1] + (row as f64) * d_lat;
        let max_lat = min_lat + d_lat;
        let lat = (min_lat + max_lat) * 0.5;
        for col in 0..cols {
            let min_lon = extent[0] + (col as f64) * d_lon;
            let max_lon = min_lon + d_lon;
            let lon = (min_lon + max_lon) * 0.5;
            if !point_in_ring(lon, lat, HANGZHOU_BOUNDARY) {
                continue;
            }

            let cell_id = format!("HZ-{row:02}-{col:02}");
            let (cover_ratios, eco_ratio) = sample_cover(lon, lat);
            let series: Vec<RadiancePoint> = years
                .iter()
                .map(|&yr| RadiancePoint {
                    year: yr,
                    radiance: sample_annual_radiance(lon, lat, yr),
                })
                .collect();

            sqlx::query(
                r#"
                INSERT INTO analysis_cells (
                    version, cell_id, land_cover_year, min_lon, min_lat, max_lon, max_lat,
                    cover_ratios_json, ecological_cover_ratio, radiance_series_json
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(SAMPLE_VERSION)
            .bind(&cell_id)
            .bind(2021_i64)
            .bind(min_lon)
            .bind(min_lat)
            .bind(max_lon)
            .bind(max_lat)
            .bind(serde_json::to_string(&cover_ratios)?)
            .bind(Some(eco_ratio))
            .bind(Some(serde_json::to_string(&series)?))
            .execute(&mut *tx)
            .await?;
            seeded_cells += 1;

            let reg_id = classify_region(lon, lat);
            for p in &pairs {
                let from_rad = sample_annual_radiance(lon, lat, p.from_year);
                let to_rad = sample_annual_radiance(lon, lat, p.to_year);
                let change = round2(to_rad - from_rad);

                sqlx::query(
                    r#"
                    INSERT INTO analysis_cell_night_lights (
                        version, cell_id, pair, from_radiance, to_radiance, radiance_change
                    ) VALUES (?, ?, ?, ?, ?, ?)
                    "#,
                )
                .bind(SAMPLE_VERSION)
                .bind(&cell_id)
                .bind(&p.id)
                .bind(Some(from_rad))
                .bind(Some(to_rad))
                .bind(Some(change))
                .execute(&mut *tx)
                .await?;

                for target_reg in ["330100", reg_id] {
                    if let Some(acc) = stats_map.get_mut(&(p.id.clone(), target_reg.to_string())) {
                        acc.valid_cells += 1;
                        acc.sum_change += change;
                        if eco_ratio >= 0.6 && change >= 0.5 {
                            acc.eco_bright_cells += 1;
                        }
                    }
                }
            }
        }
    }

    // 补充一个高分辨率缺测对照单元（模拟云雾/低观测遮蔽导致的 NULL 字段，用于校验缺测与零值区分）
    sqlx::query(
        r#"
        INSERT INTO analysis_cells (
            version, cell_id, land_cover_year, min_lon, min_lat, max_lon, max_lat,
            cover_ratios_json, ecological_cover_ratio, radiance_series_json
        ) VALUES (?, ?, ?, ?, ?, ?, ?, '[]', NULL, NULL)
        "#,
    )
    .bind(SAMPLE_VERSION)
    .bind("HZ-CLOUD-MASK")
    .bind(2021_i64)
    .bind(118.44)
    .bind(29.54)
    .bind(118.46)
    .bind(29.56)
    .execute(&mut *tx)
    .await?;

    for p in &pairs {
        sqlx::query(
            r#"
            INSERT INTO analysis_cell_night_lights (
                version, cell_id, pair, from_radiance, to_radiance, radiance_change
            ) VALUES (?, 'HZ-CLOUD-MASK', ?, NULL, NULL, NULL)
            "#,
        )
        .bind(SAMPLE_VERSION)
        .bind(&p.id)
        .execute(&mut *tx)
        .await?;
    }

    for p in &pairs {
        for r in &regions {
            let acc = stats_map.get(&(p.id.clone(), r.id.clone()));
            let (valid_cells, sum_change, eco_bright_cells) = match acc {
                Some(a) => (a.valid_cells, a.sum_change, a.eco_bright_cells),
                None => (0, 0.0, 0),
            };
            let cand_count = CANDIDATE_SPECS
                .iter()
                .filter(|c| c.pair == p.id && (r.id == "330100" || c.region_id == r.id))
                .count() as i64;

            let mean_change = if valid_cells > 0 {
                Some(round2(sum_change / (valid_cells as f64)))
            } else {
                None
            };

            sqlx::query(
                r#"
                INSERT INTO regional_stats (
                    version, pair, region_id, valid_area_km2, mean_radiance_change,
                    brightened_ecological_area_km2, candidate_count
                ) VALUES (?, ?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(SAMPLE_VERSION)
            .bind(&p.id)
            .bind(&r.id)
            .bind(round1((valid_cells as f64) * cell_area_km2))
            .bind(mean_change)
            .bind(round1((eco_bright_cells as f64) * cell_area_km2))
            .bind(cand_count)
            .execute(&mut *tx)
            .await?;
        }
    }

    let _ = data_dir;
    let fc = json!({
        "type": "FeatureCollection",
        "features": geojson_features,
    });
    let serialized = serde_json::to_string_pretty(&fc)?;
    sqlx::query("INSERT INTO map_assets(version,filename,content) VALUES (?, 'candidates.geojson', ?)")
        .bind(SAMPLE_VERSION).bind(serialized).execute(&mut *tx).await?;
    tx.commit().await?;
    tracing::info!(
        version = SAMPLE_VERSION,
        candidates = CANDIDATE_SPECS.len(),
        cells = seeded_cells + 1,

        "seeded sample release"
    );

    Ok(())
}
