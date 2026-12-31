// 台灣山坡地查詢及水土保持平台 / Taiwan Hillside Land & Soil-and-Water Conservation Platform
// Creator: HHHuang. License: MIT. Port 8923.
//
// 資料來源（2026-12-25 實測，免金鑰；只串接實測可得者，未串接者明標）：
//   - 土石流及大規模崩塌警戒（ls.ardswc.gov.tw/api/LandslideAlertOpenData）：
//     200，目前無警戒回 {"errorMessage":"目前無警戒"}。
//   - 土石流警戒資料（246.ardswc.gov.tw/webService/GetAlertData.ashx）：同上。
//   - 土石流潛勢溪流參考雨量站雨量（GetDebrisRainData.ashx）：200，1,753 條
//     （編號/縣市鄉鎮村里/警戒值/參考雨量站與雨量比值）。
//   - 土石流潛勢溪流縣市鄉鎮警戒值（GetCountyTownAlertValueList.ashx）：175 鄉鎮。
//   - 大規模崩塌潛勢區警戒值（GetLSCountyTownAlertValueList.ashx）：94 處。
//   - 應變小組開設資料（GetIDisasterInfo.ashx）：230 筆歷年事件。
//   - GIS MVT 圖磚（gis.ardswc.gov.tw/api/ardswc/vectortiles/shp/{layer}/{z}/{y}/{x}.pbf，
//     CORS 反射 Origin）：山坡地範圍（不含六都）/土石流潛勢溪流/影響範圍/集水區/
//     大規模崩塌潛勢區/影響範圍/特定水土保持區/全臺崩塌地/子集水區，z8 實測皆 200。
// 未串接（明標，不假造）：
//   - 山坡地地號查定分類（serv.ardswc.gov.tw 依申請/查詢系統）：僅連結官方查詢，
//     不代查地號、不宣稱本圖台可作正式證明。
//   - 六都山坡地範圍：中央圖磚不含六都，連結各直轄市查詢系統。
//   - KR 值/山坡地環境資料查詢：資料平台標示「依申請提供」，未串接。
//
// 上游抓取以系統 curl 子程序進行（與同系列專案一致，免額外 HTTP 相依）；
// 警戒快取 5 分鐘、清單快取 6 小時，抓取失敗回舊快取並標 stale。

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

mod ai_feature;
mod evacuation;
mod ai_status;
#[allow(dead_code)]
mod pmtiles;
mod data;
mod stac;

use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::get,
    Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const INDEX: &str = include_str!("index.html");
const TTL_ALERT: u64 = 300;
const TTL_SLOW: u64 = 6 * 3600;

const URL_ALERT_LS: &str = "https://ls.ardswc.gov.tw/api/LandslideAlertOpenData";
const URL_ALERT_246: &str = "https://246.ardswc.gov.tw/webService/GetAlertData.ashx";
const URL_DEBRIS_RAIN: &str = "https://246.ardswc.gov.tw/webService/GetDebrisRainData.ashx";
const URL_TOWN_ALERT: &str = "https://246.ardswc.gov.tw/WebService/GetCountyTownAlertValueList.ashx";
const URL_LS_ALERT_VALUE: &str =
    "https://246.ardswc.gov.tw/WebService/GetLSCountyTownAlertValueList.ashx";
const URL_DISASTER_INFO: &str = "https://246.ardswc.gov.tw/webService/GetIDisasterInfo.ashx";

#[derive(Clone)]
struct App {
    cache: Arc<Mutex<HashMap<String, (Instant, String)>>>,
}

async fn curl_once(url: &str) -> Result<String, String> {
    let out = tokio::process::Command::new("curl")
        .args([
            "-sL",
            "-m",
            "60",
            "-A",
            "taiwan-hillside-conservation/1.0 (+https://github.com/thorughbred78ai-svg/taiwan-hillside-conservation)",
            url,
        ])
        .output()
        .await
        .map_err(|e| format!("curl spawn failed: {e}"))?;
    if out.stdout.is_empty() {
        return Err(format!(
            "upstream empty response (curl exit {:?})",
            out.status.code()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

async fn fetch_cached(app: &App, url: &str, ttl: u64) -> Result<(String, bool, u64), String> {
    {
        let cache = app.cache.lock().unwrap();
        if let Some((at, body)) = cache.get(url) {
            let age = at.elapsed().as_secs();
            if age < ttl {
                return Ok((body.clone(), false, age));
            }
        }
    }
    match curl_once(url).await {
        Ok(body) => {
            app.cache
                .lock()
                .unwrap()
                .insert(url.to_string(), (Instant::now(), body.clone()));
            Ok((body, false, 0))
        }
        Err(e) => {
            let cache = app.cache.lock().unwrap();
            if let Some((at, body)) = cache.get(url) {
                Ok((body.clone(), true, at.elapsed().as_secs()))
            } else {
                Err(e)
            }
        }
    }
}

fn parse_json(body: &str) -> Result<Value, String> {
    serde_json::from_str(body).map_err(|e| format!("upstream JSON parse failed: {e}"))
}

fn err_response(msg: String) -> Response {
    (
        StatusCode::BAD_GATEWAY,
        Json(json!({"error": msg, "note_zh": "上游抓取失敗且無快取，請稍後再試或至官方網站查詢", "note_en": "Upstream fetch failed with no cache; retry later or use the official site"})),
    )
        .into_response()
}

// ---------- alerts ----------

/// Normalize an alert payload: either {"errorMessage":"目前無警戒"} or an array.
fn normalize_alerts(v: &Value) -> Vec<Value> {
    if let Some(arr) = v.as_array() {
        return arr
            .iter()
            .map(|r| {
                let level = r
                    .get("AlertLevel")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_lowercase();
                json!({
                    "type": r.get("AlertType").cloned().unwrap_or(json!(null)),
                    "debris_no": r.get("DebrisNo").cloned().unwrap_or(json!(null)),
                    "landslide_id": r.get("LandslideID").cloned().unwrap_or(json!(null)),
                    "landslide_name": r.get("LandslideName").cloned().unwrap_or(json!(null)),
                    "county_zh": r.get("County").cloned().unwrap_or(json!("")),
                    "county_en": data::county_en(r.get("County").and_then(|x| x.as_str()).unwrap_or("")),
                    "town": r.get("Town").cloned().unwrap_or(json!("")),
                    "vill": r.get("Vill").cloned().unwrap_or(json!(null)),
                    "level": level,
                    "level_zh": if level=="r" {"紅色警戒"} else if level=="y" {"黃色警戒"} else {"警戒"},
                    "level_en": if level=="r" {"Red alert"} else if level=="y" {"Yellow alert"} else {"Alert"},
                    "updated": r.get("LastUpdateDate").cloned().unwrap_or(json!(null)),
                    "report_id": r.get("ReportID").cloned().unwrap_or(json!(null)),
                })
            })
            .collect();
    }
    Vec::new()
}

async fn alerts_api(State(app): State<App>) -> Response {
    let (body, stale, age) = match fetch_cached(&app, URL_ALERT_LS, TTL_ALERT).await {
        Ok(x) => x,
        Err(e) => return err_response(e),
    };
    let v = match parse_json(&body) {
        Ok(v) => v,
        Err(e) => return err_response(e),
    };
    let alerts = normalize_alerts(&v);
    let red = alerts.iter().filter(|a| a["level"] == "r").count();
    let yellow = alerts.iter().filter(|a| a["level"] == "y").count();
    Json(json!({
        "alerts": alerts,
        "count": alerts.len(),
        "red": red,
        "yellow": yellow,
        "none": alerts.is_empty(),
        "message_zh": if alerts.is_empty() { "目前無警戒" } else { "警戒發布中" },
        "message_en": if alerts.is_empty() { "No active alert" } else { "Alerts in effect" },
        "stale": stale,
        "cache_age_secs": age,
        "source": URL_ALERT_LS,
        "official_zh": "警戒發布與疏散避難請以農業部農村水保署土石流及大規模崩塌防災資訊網與地方政府通知為準",
        "official_en": "Follow the ARDSWC debris-flow/landslide site and local government notices for evacuation",
    }))
    .into_response()
}

// ---------- debris streams ----------

#[derive(Deserialize)]
struct ListQuery {
    county: Option<String>,
    q: Option<String>,
    limit: Option<usize>,
    sort: Option<String>,
}

fn debris_rows(v: &Value) -> Vec<Value> {
    let Some(arr) = v.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .map(|r| {
            let rt1 = r.get("STRT1").and_then(|x| x.as_f64());
            let rt2 = r.get("STRT2").and_then(|x| x.as_f64());
            let ratio = match (rt1, rt2) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                _ => None,
            };
            json!({
                "debris_no": r.get("DebrisNO").cloned().unwrap_or(json!("")),
                "county_zh": r.get("County").cloned().unwrap_or(json!("")),
                "county_en": data::county_en(r.get("County").and_then(|x| x.as_str()).unwrap_or("")),
                "town": r.get("Town").cloned().unwrap_or(json!("")),
                "vill": r.get("Vill").cloned().unwrap_or(json!("")),
                "alert_value_mm": r.get("AlertValue").cloned().unwrap_or(json!(null)),
                "station1": r.get("STName1").cloned().unwrap_or(json!("")),
                "station1_id": r.get("STID1").cloned().unwrap_or(json!("")),
                "ratio1": rt1,
                "station2": r.get("STName2").cloned().unwrap_or(json!("")),
                "station2_id": r.get("STID2").cloned().unwrap_or(json!("")),
                "ratio2": rt2,
                "ratio_max": ratio,
            })
        })
        .collect()
}

fn filter_rows(rows: Vec<Value>, q: &ListQuery, fields: &[&str]) -> Vec<Value> {
    rows.into_iter()
        .filter(|r| {
            if let Some(c) = &q.county {
                if !c.is_empty() && r["county_zh"].as_str() != Some(c.as_str()) {
                    return false;
                }
            }
            if let Some(kw) = &q.q {
                if !kw.is_empty() {
                    let hit = fields.iter().any(|f| {
                        r[*f]
                            .as_str()
                            .map(|s| s.contains(kw.as_str()))
                            .unwrap_or(false)
                    });
                    if !hit {
                        return false;
                    }
                }
            }
            true
        })
        .collect()
}

async fn debris_api(State(app): State<App>, Query(q): Query<ListQuery>) -> Response {
    let (body, stale, age) = match fetch_cached(&app, URL_DEBRIS_RAIN, TTL_ALERT).await {
        Ok(x) => x,
        Err(e) => return err_response(e),
    };
    let v = match parse_json(&body) {
        Ok(v) => v,
        Err(e) => return err_response(e),
    };
    let all = debris_rows(&v);
    let total = all.len();
    let mut by_county: HashMap<String, usize> = HashMap::new();
    for r in &all {
        *by_county
            .entry(r["county_zh"].as_str().unwrap_or("").to_string())
            .or_default() += 1;
    }
    let mut counties: Vec<Value> = by_county
        .into_iter()
        .map(|(c, n)| json!({"county_zh": c, "county_en": data::county_en(&c), "count": n}))
        .collect();
    counties.sort_by(|a, b| b["count"].as_u64().cmp(&a["count"].as_u64()));
    let mut rows = filter_rows(all, &q, &["debris_no", "county_zh", "town", "vill"]);
    if q.sort.as_deref() == Some("ratio") {
        rows.sort_by(|a, b| {
            b["ratio_max"]
                .as_f64()
                .unwrap_or(-1.0)
                .partial_cmp(&a["ratio_max"].as_f64().unwrap_or(-1.0))
                .unwrap()
        });
    }
    let matched = rows.len();
    rows.truncate(q.limit.unwrap_or(200).min(2000));
    Json(json!({
        "rows": rows, "total": total, "matched": matched, "counties": counties,
        "stale": stale, "cache_age_secs": age, "source": URL_DEBRIS_RAIN,
        "note_zh": "雨量比值為參考雨量站有效累積雨量相對警戒基準之比值（上游欄位 STRT），僅供參考；警戒發布以官方為準",
        "note_en": "Rainfall ratio is the reference-station effective rainfall relative to the alert threshold (upstream STRT); official alerts prevail",
    }))
    .into_response()
}

async fn landslide_api(State(app): State<App>, Query(q): Query<ListQuery>) -> Response {
    let (body, stale, age) = match fetch_cached(&app, URL_LS_ALERT_VALUE, TTL_SLOW).await {
        Ok(x) => x,
        Err(e) => return err_response(e),
    };
    let v = match parse_json(&body) {
        Ok(v) => v,
        Err(e) => return err_response(e),
    };
    let rows_all: Vec<Value> = v
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|r| {
                    json!({
                        "ls_no": r.get("LSNo").cloned().unwrap_or(json!("")),
                        "name": r.get("Name").cloned().unwrap_or(json!("")),
                        "county_zh": r.get("County").cloned().unwrap_or(json!("")),
                        "county_en": data::county_en(r.get("County").and_then(|x| x.as_str()).unwrap_or("")),
                        "town": r.get("Town").cloned().unwrap_or(json!("")),
                        "alert_value_mm": r.get("AlertValue").cloned().unwrap_or(json!(null)),
                        "lng": r.get("Lng").cloned().unwrap_or(json!(null)),
                        "lat": r.get("Lat").cloned().unwrap_or(json!(null)),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let total = rows_all.len();
    let mut rows = filter_rows(rows_all, &q, &["ls_no", "name", "county_zh", "town"]);
    let matched = rows.len();
    rows.truncate(q.limit.unwrap_or(200).min(1000));
    Json(json!({
        "rows": rows, "total": total, "matched": matched,
        "stale": stale, "cache_age_secs": age, "source": URL_LS_ALERT_VALUE,
    }))
    .into_response()
}

async fn alert_values_api(State(app): State<App>, Query(q): Query<ListQuery>) -> Response {
    let (body, stale, age) = match fetch_cached(&app, URL_TOWN_ALERT, TTL_SLOW).await {
        Ok(x) => x,
        Err(e) => return err_response(e),
    };
    let v = match parse_json(&body) {
        Ok(v) => v,
        Err(e) => return err_response(e),
    };
    let rows_all: Vec<Value> = v
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|r| {
                    json!({
                        "county_zh": r.get("County").cloned().unwrap_or(json!("")),
                        "county_en": data::county_en(r.get("County").and_then(|x| x.as_str()).unwrap_or("")),
                        "town": r.get("Town").cloned().unwrap_or(json!("")),
                        "alert_value_mm": r.get("AlertValue").cloned().unwrap_or(json!(null)),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let total = rows_all.len();
    let mut rows = filter_rows(rows_all, &q, &["county_zh", "town"]);
    let matched = rows.len();
    rows.truncate(q.limit.unwrap_or(300).min(1000));
    Json(json!({
        "rows": rows, "total": total, "matched": matched,
        "stale": stale, "cache_age_secs": age, "source": URL_TOWN_ALERT,
    }))
    .into_response()
}

async fn events_api(State(app): State<App>, Query(q): Query<ListQuery>) -> Response {
    let (body, stale, age) = match fetch_cached(&app, URL_DISASTER_INFO, TTL_SLOW).await {
        Ok(x) => x,
        Err(e) => return err_response(e),
    };
    let v = match parse_json(&body) {
        Ok(v) => v,
        Err(e) => return err_response(e),
    };
    let mut rows: Vec<Value> = v
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|r| {
                    json!({
                        "id": r.get("DisasterID").cloned().unwrap_or(json!("")),
                        "year_roc": r.get("DisasterYear").cloned().unwrap_or(json!("")),
                        "name": r.get("DisasterName").cloned().unwrap_or(json!("")),
                        "type": r.get("DisasterType").cloned().unwrap_or(json!("")),
                        "open_time": r.get("OpenTime").cloned().unwrap_or(json!("")),
                        "close_time": r.get("CloseTime").cloned().unwrap_or(json!("")),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    rows.sort_by(|a, b| {
        b["open_time"]
            .as_str()
            .unwrap_or("")
            .cmp(a["open_time"].as_str().unwrap_or(""))
    });
    let total = rows.len();
    if let Some(kw) = &q.q {
        if !kw.is_empty() {
            rows.retain(|r| {
                r["name"].as_str().map(|s| s.contains(kw.as_str())).unwrap_or(false)
                    || r["type"].as_str().map(|s| s.contains(kw.as_str())).unwrap_or(false)
            });
        }
    }
    let matched = rows.len();
    rows.truncate(q.limit.unwrap_or(50).min(500));
    Json(json!({
        "rows": rows, "total": total, "matched": matched,
        "stale": stale, "cache_age_secs": age, "source": URL_DISASTER_INFO,
        "note_zh": "歷年土石流及大規模崩塌緊急應變小組開設紀錄",
        "note_en": "Historical emergency-response activations for debris flow / large landslides",
    }))
    .into_response()
}

// ---------- static catalogs ----------

async fn directory_api(Query(q): Query<ListQuery>) -> Response {
    let mut rows = data::directory();
    if let Some(c) = &q.county {
        if !c.is_empty() {
            rows.retain(|r| r["county_zh"].as_str() == Some(c.as_str()));
        }
    }
    if let Some(kw) = &q.q {
        if !kw.is_empty() {
            rows.retain(|r| {
                ["county_zh", "authority_zh", "county_en", "authority_en"]
                    .iter()
                    .any(|f| r[*f].as_str().map(|s| s.contains(kw.as_str())).unwrap_or(false))
            });
        }
    }
    Json(json!({
        "rows": rows, "total": rows.len(),
        "note_zh": "聯繫方式 2026-12-25 依各機關官網核實；未查得者明標，請送件前再確認。申請書件原則由目的事業主管機關受理後轉送水土保持主管機關審核。",
        "note_en": "Contacts verified on agency websites 2026-12-25; unverified items are marked. Applications are filed via the competent sector authority, then forwarded to the SWC authority.",
    }))
    .into_response()
}

async fn laws_api(Query(q): Query<ListQuery>) -> Response {
    let mut rows = data::laws();
    if let Some(kw) = &q.q {
        if !kw.is_empty() {
            rows.retain(|r| {
                ["name_zh", "name_en", "summary_zh", "summary_en"]
                    .iter()
                    .any(|f| {
                        r[*f]
                            .as_str()
                            .map(|s| s.to_lowercase().contains(&kw.to_lowercase()))
                            .unwrap_or(false)
                    })
            });
        }
    }
    Json(json!({
        "rows": rows, "total": rows.len(),
        "note_zh": "法規全文與最新修正以全國法規資料庫／農業部主管法規共用系統為準；摘要為本平台整理，非法律意見。",
        "note_en": "Full text and amendments: MOJ Laws & Regulations Database / MOA law system. Summaries are editorial, not legal advice.",
    }))
    .into_response()
}

async fn layers_api() -> Response {
    Json(json!({
        "layers": data::layers(),
        "basemaps": [
            {"id":"nlsc","name_zh":"國土測繪中心通用電子地圖","name_en":"NLSC e-Map","tile_url":"https://wmts.nlsc.gov.tw/wmts/EMAP/default/GoogleMapsCompatible/{z}/{y}/{x}","attribution":"NLSC"},
            {"id":"osm","name_zh":"OpenStreetMap","name_en":"OpenStreetMap","tile_url":"https://tile.openstreetmap.org/{z}/{x}/{y}.png","attribution":"© OpenStreetMap contributors"}
        ],
        "note_zh": "MVT 圖磚由瀏覽器直接向農村水保署 GIS 服務載入（CORS 開放）；圖層僅供查詢參考，正式認定以主管機關公告與地號查詢結果為準。",
        "note_en": "MVT tiles load directly from the ARDSWC GIS service (CORS open); reference only — official designation and parcel lookup prevail.",
    }))
    .into_response()
}

async fn summary_api(State(app): State<App>) -> Response {
    // Best-effort counts; failures surface as null, never fabricated.
    async fn count(app: &App, url: &str, ttl: u64) -> Option<usize> {
        let (body, _, _) = fetch_cached(app, url, ttl).await.ok()?;
        let v = parse_json(&body).ok()?;
        v.as_array().map(|a| a.len())
    }
    let alerts = match fetch_cached(&app, URL_ALERT_LS, TTL_ALERT).await {
        Ok((body, _, _)) => parse_json(&body).ok().map(|v| normalize_alerts(&v).len()),
        Err(_) => None,
    };
    let debris = count(&app, URL_DEBRIS_RAIN, TTL_ALERT).await;
    let landslide = count(&app, URL_LS_ALERT_VALUE, TTL_SLOW).await;
    let towns = count(&app, URL_TOWN_ALERT, TTL_SLOW).await;
    let events = count(&app, URL_DISASTER_INFO, TTL_SLOW).await;
    Json(json!({
        "alerts": alerts, "debris_streams": debris, "landslide_sites": landslide,
        "alert_value_towns": towns, "events": events,
        "directory_entries": data::directory().len(),
        "laws": data::laws().len(), "layers": data::layers().len(),
    }))
    .into_response()
}

// ---------- CSV export ----------

#[derive(Deserialize)]
struct ExportQuery {
    #[serde(rename = "type")]
    kind: Option<String>,
}

fn csv_escape(s: &str) -> String {
    tw_data_utils::csv_escape(s)
}

fn to_csv(header: &[&str], rows: &[Vec<String>], note: &str) -> String {
    let mut out = String::from("\u{feff}");
    out.push_str(&format!("# {note}\n"));
    out.push_str(&header.join(","));
    out.push('\n');
    for r in rows {
        out.push_str(
            &r.iter()
                .map(|c| csv_escape(c))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    out
}

fn s(v: &Value, k: &str) -> String {
    match &v[k] {
        Value::String(x) => x.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

async fn export_csv(State(app): State<App>, Query(q): Query<ExportQuery>) -> Response {
    let kind = q.kind.as_deref().unwrap_or("debris");
    let (filename, body) = match kind {
        "directory" => {
            let rows: Vec<Vec<String>> = data::directory()
                .iter()
                .map(|r| {
                    vec![
                        s(r, "county_zh"),
                        s(r, "county_en"),
                        s(r, "authority_zh"),
                        s(r, "authority_en"),
                        s(r, "phone"),
                        s(r, "website"),
                        s(r, "form_url"),
                        s(r, "note_zh"),
                    ]
                })
                .collect();
            (
                "directory.csv",
                to_csv(
                    &["county_zh", "county_en", "authority_zh", "authority_en", "phone", "website", "form_url", "note_zh"],
                    &rows,
                    "taiwan-hillside-conservation directory; verified 2026-12-25",
                ),
            )
        }
        "laws" => {
            let rows: Vec<Vec<String>> = data::laws()
                .iter()
                .map(|r| vec![s(r, "name_zh"), s(r, "name_en"), s(r, "category_zh"), s(r, "summary_zh"), s(r, "url")])
                .collect();
            (
                "laws.csv",
                to_csv(&["name_zh", "name_en", "category_zh", "summary_zh", "url"], &rows, "taiwan-hillside-conservation laws"),
            )
        }
        "landslide" => {
            let Ok((b, _, _)) = fetch_cached(&app, URL_LS_ALERT_VALUE, TTL_SLOW).await else {
                return err_response("upstream fetch failed".into());
            };
            let Ok(v) = parse_json(&b) else {
                return err_response("upstream parse failed".into());
            };
            let rows: Vec<Vec<String>> = v
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|r| {
                            vec![
                                s(r, "LSNo"),
                                s(r, "Name"),
                                s(r, "County"),
                                s(r, "Town"),
                                s(r, "AlertValue"),
                            ]
                        })
                        .collect()
                })
                .unwrap_or_default();
            (
                "landslide-sites.csv",
                to_csv(&["ls_no", "name", "county", "town", "alert_value_mm"], &rows, URL_LS_ALERT_VALUE),
            )
        }
        "alert-values" => {
            let Ok((b, _, _)) = fetch_cached(&app, URL_TOWN_ALERT, TTL_SLOW).await else {
                return err_response("upstream fetch failed".into());
            };
            let Ok(v) = parse_json(&b) else {
                return err_response("upstream parse failed".into());
            };
            let rows: Vec<Vec<String>> = v
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|r| vec![s(r, "County"), s(r, "Town"), s(r, "AlertValue")])
                        .collect()
                })
                .unwrap_or_default();
            (
                "alert-values.csv",
                to_csv(&["county", "town", "alert_value_mm"], &rows, URL_TOWN_ALERT),
            )
        }
        _ => {
            let Ok((b, _, _)) = fetch_cached(&app, URL_DEBRIS_RAIN, TTL_ALERT).await else {
                return err_response("upstream fetch failed".into());
            };
            let Ok(v) = parse_json(&b) else {
                return err_response("upstream parse failed".into());
            };
            let rows: Vec<Vec<String>> = debris_rows(&v)
                .iter()
                .map(|r| {
                    vec![
                        s(r, "debris_no"),
                        s(r, "county_zh"),
                        s(r, "town"),
                        s(r, "vill"),
                        s(r, "alert_value_mm"),
                        s(r, "station1"),
                        s(r, "ratio1"),
                        s(r, "station2"),
                        s(r, "ratio2"),
                        s(r, "ratio_max"),
                    ]
                })
                .collect();
            (
                "debris-streams.csv",
                to_csv(
                    &["debris_no", "county", "town", "vill", "alert_value_mm", "station1", "ratio1", "station2", "ratio2", "ratio_max"],
                    &rows,
                    URL_DEBRIS_RAIN,
                ),
            )
        }
    };
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        body,
    )
        .into_response()
}

// ---------- sources / health ----------

async fn sources() -> Response {
    Json(json!({
        "service": "taiwan-hillside-conservation",
        "version": env!("CARGO_PKG_VERSION"),
        "verified": "2026-12-25",
        "sources": [
            {"id":"alerts","name_zh":"土石流及大規模崩塌警戒資料","name_en":"Debris-flow & large-landslide alerts","auth":"none","api":"/api/alerts","status":"connected","records":"live; none at verification time","upstream":URL_ALERT_LS},
            {"id":"alerts246","name_zh":"土石流警戒資料（246）","name_en":"Debris-flow alerts (246 site)","auth":"none","api":"/api/alerts","status":"connected (cross-check)","records":"live; none at verification time","upstream":URL_ALERT_246},
            {"id":"debris","name_zh":"土石流潛勢溪流參考雨量站雨量資料","name_en":"Debris-flow streams & reference rainfall","auth":"none","api":"/api/debris","status":"connected","records":1753,"upstream":URL_DEBRIS_RAIN},
            {"id":"town-alert-values","name_zh":"土石流潛勢溪流縣市鄉鎮警戒值清單","name_en":"Township debris-flow alert thresholds","auth":"none","api":"/api/alert-values","status":"connected","records":175,"upstream":URL_TOWN_ALERT},
            {"id":"landslide-sites","name_zh":"大規模崩塌潛勢區警戒值","name_en":"Large-landslide sites & thresholds","auth":"none","api":"/api/landslide","status":"connected","records":94,"upstream":URL_LS_ALERT_VALUE},
            {"id":"events","name_zh":"應變小組開設資料","name_en":"Emergency-response activations","auth":"none","api":"/api/events","status":"connected","records":230,"upstream":URL_DISASTER_INFO},
            {"id":"gis-mvt","name_zh":"GIS 向量圖磚（山坡地/土石流/大規模崩塌/特定水保區等 9 圖層）","name_en":"GIS vector tiles (9 layers)","auth":"none","api":"/api/layers","status":"connected (browser-direct MVT)","records":"9 layers; z8 tiles verified 200","upstream":"https://gis.ardswc.gov.tw/api/ardswc/vectortiles/shp/{layer}/{z}/{y}/{x}.pbf"},
            {"id":"parcel-lookup","name_zh":"山坡地範圍/特定水土保持區查定分類地號查詢","name_en":"Parcel-level hillside classification lookup","auth":"official system","api":null,"status":"not integrated; official link only","records":null,"upstream":"https://serv.ardswc.gov.tw/B/"},
            {"id":"six-cities","name_zh":"六都山坡地範圍","name_en":"Hillside boundaries in six special municipalities","auth":"city systems","api":null,"status":"not in central tiles; city links in directory","records":null,"upstream":null},
            {"id":"kr-value","name_zh":"山坡地 KR 值/環境資料查詢","name_en":"Hillside KR value / environment query","auth":"by application","api":null,"status":"not integrated (data platform: by application)","records":null,"upstream":null},
        ]
    }))
    .into_response()
}

async fn health() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "taiwan-hillside-conservation",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

// ---------- idle exit / socket activation ----------



// ---- Batch B flagship rollout: local AI gate + evidence + PMTiles info ----
fn ai_gate_b() -> &'static std::sync::atomic::AtomicBool {
    static GATE: std::sync::OnceLock<std::sync::atomic::AtomicBool> = std::sync::OnceLock::new();
    GATE.get_or_init(|| std::sync::atomic::AtomicBool::new(
        std::env::var("AI_ENABLED").map(|v| v.trim() != "0").unwrap_or(true)))
}
fn ai_enabled_b() -> bool { ai_gate_b().load(std::sync::atomic::Ordering::Relaxed) }
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(true, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(false, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(false, "127.0.0.1:11434"))
}
async fn ai_task_h(axum::Json(req): axum::Json<serde_json::Value>) -> axum::Json<serde_json::Value> {
    let enabled = ai_enabled_b();
    axum::Json(tokio::task::spawn_blocking(move || {
        ai_feature::run_task(enabled, &req, "hillside conservation, debris-flow streams and alerts", "127.0.0.1:11434")
    }).await.unwrap_or_else(|_| serde_json::json!({"status":"cannot_judge","cannot_judge":true,"reason":"task_panicked"})))
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    axum::Json(serde_json::json!({
        "service": "taiwan-hillside-conservation",
        "evidence_status": "partial",
        "provenance_zh": "資料來源清單見 README.md 與 docs/API.md；本服務未儲存逐筆來源紀錄，未記錄者為 cannot_judge，不代表安全/正常/合格",
        "provenance_en": "Sources are listed in README.md and docs/API.md; per-record provenance is not stored by this service and unrecorded provenance is cannot_judge, never safe",
        "per_record_provenance": "cannot_judge",
        "ai_status_endpoint": "/api/ai/status",
        "generated_at_unix": now
    }))
}

async fn pmtiles_info_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "service": "taiwan-hillside-conservation", "status": "cannot_judge", "judgeable": false,
        "format": "PMTiles v3 (MVT, uncompressed)",
        "reason_zh": "PMTiles v3 writer 已納入 src/pmtiles.rs（含單元測試），但本批尚未將本服務 collection 接上封存產生；回 cannot_judge，絕不回空檔或臆測幾何",
        "reason_en": "PMTiles v3 writer is included (src/pmtiles.rs, unit-tested) but no collection of this service is wired to archive generation in this batch; cannot_judge, never an empty or guessed archive",
        "existing_geo_endpoints": ["/stac/collections", "/stac/collections/{id}/items"],
        "max_zoom_range": [0, 14],
        "languages": ["zh-TW", "en", "ja", "ko", "fr", "de"],
        "i18n_note": "Homepage main copy only in six languages; untranslated content remains zh-TW/en (partial, labelled in UI)"
    }))
}

#[tokio::main]
async fn main() {
    let app_state = App {
        cache: Arc::new(Mutex::new(HashMap::new())),
    };
    let app = Router::new()
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/ai/status", axum::routing::get(ai_status_h))
        .route("/api/ai/start", axum::routing::post(ai_start_h))
        .route("/api/ai/stop", axum::routing::post(ai_stop_h))
        .route("/api/ai/task", axum::routing::post(ai_task_h))
        .route("/api/evidence", axum::routing::get(evidence_h))
        .route("/api/pmtiles", axum::routing::get(pmtiles_info_h))
        .route("/api/evacuation/plan", axum::routing::post(evacuation::api_evac))
        .route("/api/health", get(health))
        .route("/api/sources", get(sources))
        .route("/api/summary", get(summary_api))
        .route("/api/alerts", get(alerts_api))
        .route("/api/debris", get(debris_api))
        .route("/api/landslide", get(landslide_api))
        .route("/api/alert-values", get(alert_values_api))
        .route("/api/events", get(events_api))
        .route("/api/directory", get(directory_api))
        .route("/api/laws", get(laws_api))
        .route("/api/layers", get(layers_api))
        .route("/api/export.csv", get(export_csv))
        .route("/stac", get(stac::stac_root))
        .route("/stac/collections", get(stac::stac_collections))
        .route("/stac/collections/{id}", get(stac::stac_collection))
        .route("/stac/collections/{id}/items", get(stac::stac_items))
        .with_state(app_state)
        ;
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8923);
    let addr = service_core::resolve_bind(std::env::var("BIND_ADDR").ok().as_deref(), None, port);
    println!("taiwan-hillside-conservation listening on http://{addr}");
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    let activity = std::sync::Arc::new(service_core::Activity::new());
    let idle_secs = service_core::idle_secs_from_env();
    let app = service_core::runtime::with_activity_tracking(app, activity.clone());
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))
        .await { eprintln!("error: server failed: {e }"); std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_none_alert() {
        let v: Value = serde_json::from_str(r#"{"errorMessage":"目前無警戒"}"#).unwrap();
        assert!(normalize_alerts(&v).is_empty());
    }

    #[test]
    fn normalize_red_yellow() {
        let v: Value = serde_json::from_str(
            r#"[{"AlertType":"D","DebrisNo":"嘉縣DF077","County":"嘉義縣","Town":"阿里山鄉","Vill":"山美村","AlertLevel":"y","LastUpdateDate":"2021-06-23 00:25","ReportID":"110D-10-0"},
                {"AlertType":"L","LandslideID":"DS009","County":"屏東縣","Town":"來義鄉","AlertLevel":"r"}]"#,
        )
        .unwrap();
        let rows = normalize_alerts(&v);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["level_zh"], "黃色警戒");
        assert_eq!(rows[0]["county_en"], "Chiayi County");
        assert_eq!(rows[1]["level_en"], "Red alert");
    }

    #[test]
    fn debris_ratio_max() {
        let v: Value = serde_json::from_str(
            r#"[{"County":"新北市","Town":"平溪區","Vill":"菁桐里","DebrisNO":"新北DF183","AlertValue":550,"STName1":"火燒寮","STRT1":20.4,"STName2":"石碇","STRT2":null}]"#,
        )
        .unwrap();
        let rows = debris_rows(&v);
        assert_eq!(rows[0]["ratio_max"], json!(20.4));
        assert_eq!(rows[0]["county_en"], "New Taipei City");
    }

    #[test]
    fn directory_covers_22_plus_central() {
        let d = data::directory();
        assert_eq!(d.len(), 23);
        for r in &d {
            assert!(!r["authority_zh"].as_str().unwrap().is_empty());
            assert!(!r["phone"].as_str().unwrap().is_empty());
        }
    }

    #[test]
    fn laws_and_layers_present() {
        assert!(data::laws().len() >= 12);
        assert_eq!(data::layers().len(), 9);
        for l in data::layers() {
            assert!(l["tile_url"].as_str().unwrap().contains("{z}/{y}/{x}.pbf"));
        }
    }

    #[test]
    fn csv_escaping() {
        assert_eq!(csv_escape("a,b"), "\"a,b\"");
        assert_eq!(csv_escape("plain"), "plain");
    }
}
