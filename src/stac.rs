// STAC catalog for hillside / soil-and-water conservation datasets.

use axum::{extract::Path, http::StatusCode, response::{IntoResponse, Json, Response}};
use serde_json::{json, Value};

// STAC 1.0.0 catalog (core + collections only; no item-search claim).
// Spatial extent is the approximate Taiwan catalog extent, not a
// dataset-precision boundary. Temporal extent is unknown upstream,
// so interval is [null, null] and items carry datetime=null with
// cannot_judge -- never a fabricated timestamp, never "safe".
const TW_BBOX: [f64; 4] = [119.3, 21.8, 122.1, 25.4];

fn collection(id: &str, title_zh: &str, title_en: &str, desc_zh: &str, desc_en: &str, asset_href: &str, asset_type: &str) -> Value {
    json!({
        "type": "Collection", "stac_version": "1.0.0", "id": id,
        "title": title_en, "description": desc_en,
        "title_zh": title_zh, "description_zh": desc_zh,
        "license": "various",
        "extent": {"spatial": {"bbox": [TW_BBOX]}, "temporal": {"interval": [[null, null]]}},
        "providers": [{"name": "HHHuang", "roles": ["host"]}],
        "links": [
            {"rel": "self", "href": format!("/stac/collections/{id}"), "type": "application/json"},
            {"rel": "root", "href": "/stac", "type": "application/json"},
            {"rel": "items", "href": format!("/stac/collections/{id}/items"), "type": "application/geo+json"}
        ],
        "assets": {"data": {"href": asset_href, "type": asset_type, "roles": ["data"]}},
        "cannot_judge": ["temporal_extent", "upstream_license_terms"]
    })
}

fn catalog(id: &str, title_zh: &str, title_en: &str, cols: &[Value]) -> Value {
    let mut links = vec![
        json!({"rel": "self", "href": "/stac", "type": "application/json"}),
        json!({"rel": "root", "href": "/stac", "type": "application/json"}),
        json!({"rel": "data", "href": "/stac/collections", "type": "application/json"}),
    ];
    for c in cols {
        links.push(json!({"rel": "child", "href": format!("/stac/collections/{}", c["id"].as_str().unwrap_or("")), "type": "application/json", "title": c["title"]}));
    }
    json!({
        "type": "Catalog", "stac_version": "1.0.0", "id": id,
        "title": title_en, "title_zh": title_zh,
        "description": "STAC catalog of the datasets this service already exposes; cannot_judge fields are unknown upstream, never fabricated and never mean safe.",
        "description_zh": "本服務既有資料集之 STAC 目錄；cannot_judge 為上游未知欄位，不假造、不代表安全。",
        "conformsTo": [
            "https://api.stacspec.org/v1.0.0/core",
            "https://api.stacspec.org/v1.0.0/collections"
        ],
        "links": links
    })
}

fn items(c: &Value) -> Value {
    json!({
        "type": "FeatureCollection", "stac_version": "1.0.0",
        "features": [{
            "type": "Feature", "stac_version": "1.0.0",
            "id": format!("{}-catalog-item", c["id"].as_str().unwrap_or("")),
            "geometry": null, "bbox": TW_BBOX,
            "properties": {"datetime": null, "title": c["title"], "title_zh": c["title_zh"],
                "cannot_judge": ["geometry", "datetime"]},
            "assets": c["assets"],
            "links": [
                {"rel": "collection", "href": format!("/stac/collections/{}", c["id"].as_str().unwrap_or("")), "type": "application/json"},
                {"rel": "root", "href": "/stac", "type": "application/json"}
            ]
        }],
        "links": [{"rel": "self", "href": format!("/stac/collections/{}/items", c["id"].as_str().unwrap_or("")), "type": "application/geo+json"}]
    })
}

fn not_found(id: &str) -> Response {
    (StatusCode::NOT_FOUND, Json(json!({"status": "cannot_judge", "error": "unknown_collection", "id": id,
        "note_zh": "查無此 STAC collection，不假造", "note_en": "Unknown STAC collection; nothing fabricated"}))).into_response()
}

pub fn collections() -> Vec<Value> {
    let mut v: Vec<Value> = crate::data::layers().iter().map(|l| {
        collection(
            l["id"].as_str().unwrap_or(""),
            l["name_zh"].as_str().unwrap_or(""),
            l["name_en"].as_str().unwrap_or(""),
            l["note_zh"].as_str().unwrap_or(""),
            l["note_en"].as_str().unwrap_or(""),
            l["tile_url"].as_str().unwrap_or(""),
            "application/vnd.mapbox-vector-tile",
        )
    }).collect();
    v.push(collection("debris_alerts", "土石流及大規模崩塌警戒", "Debris-flow and large-scale landslide alerts",
        "即時警戒（無警戒時上游回目前無警戒）；無警戒不代表安全", "Live alerts; no alert never means safe",
        crate::URL_ALERT_LS, "application/json"));
    v.push(collection("debris_rain", "土石流潛勢溪流參考雨量站雨量", "Debris-flow reference rain gauges",
        "潛勢溪流警戒值與參考雨量站雨量比值", "Potential-stream alert values and reference gauge rainfall ratios",
        crate::URL_DEBRIS_RAIN, "application/json"));
    v.push(collection("disaster_events", "應變小組開設事件", "Disaster-response activation events",
        "歷年應變小組開設資料", "Historical disaster-response activation records",
        crate::URL_DISASTER_INFO, "application/json"));
    v
}

pub async fn stac_root() -> Json<Value> {
    Json(catalog("taiwan-hillside-conservation", "台灣山坡地保育 STAC 目錄", "Taiwan Hillside Conservation STAC Catalog", &collections()))
}
pub async fn stac_collections() -> Json<Value> {
    Json(json!({"collections": collections(), "links": [{"rel": "self", "href": "/stac/collections", "type": "application/json"}]}))
}
pub async fn stac_collection(Path(id): Path<String>) -> Response {
    match collections().into_iter().find(|c| c["id"] == id) {
        Some(c) => Json(c).into_response(),
        None => not_found(&id),
    }
}
pub async fn stac_items(Path(id): Path<String>) -> Response {
    match collections().into_iter().find(|c| c["id"] == id) {
        Some(c) => Json(items(&c)).into_response(),
        None => not_found(&id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stac_catalog_shape_and_cannot_judge() {
        let cols = collections();
        assert!(cols.len() >= 12, "9 layers + 3 datasets, got {}", cols.len());
        let cat = catalog("x", "題", "Title", &cols);
        assert_eq!(cat["type"], "Catalog");
        assert_eq!(cat["stac_version"], "1.0.0");
        for c in &cols {
            assert_eq!(c["type"], "Collection");
            assert!(c["extent"]["temporal"]["interval"][0][0].is_null());
            assert!(c["cannot_judge"].as_array().unwrap().iter().any(|x| x == "temporal_extent"));
            let it = items(c);
            assert!(it["features"][0]["properties"]["datetime"].is_null());
            assert!(it["features"][0]["geometry"].is_null());
        }
        assert!(cols.iter().any(|c| c["id"] == "slopeland"));
    }
}
