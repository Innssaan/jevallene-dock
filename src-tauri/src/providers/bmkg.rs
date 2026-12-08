//! BMKG (Indonesia) for the alert rules: the latest earthquake (autogempa) and the weather
//! warnings (nowcast CAP) whose area covers the user's place. Plus exchange rates for the
//! rupiah widget (open.er-api.com, free, no key). The rules themselves run in the dock window.

use serde_json::{Value, json};

use super::api_poller::CLIENT;
use crate::storage::settings::Settings;

type R<T> = Result<T, String>;

async fn get_text(url: &str) -> R<String> {
    let resp = CLIENT.get(url).send().await.map_err(|e| format!("network error: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    resp.text().await.map_err(|e| e.to_string())
}

/// Where the user is: the picked BMKG village's own point, else the weather place.
pub async fn home(s: &Settings) -> (f64, f64) {
    let p = &s.providers;
    // `weather_bmkg_code` is checked by `Settings::parse` (digits and dots only).
    if !p.weather_bmkg_code.is_empty() {
        let url = format!("https://api.bmkg.go.id/publik/prakiraan-cuaca?adm4={}", p.weather_bmkg_code);
        if let Ok(v) = get_text(&url).await.and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())) {
            if let (Some(lat), Some(lon)) = (v["lokasi"]["lat"].as_f64(), v["lokasi"]["lon"].as_f64()) {
                return (lat, lon);
            }
        }
    }
    (p.weather_latitude, p.weather_longitude)
}

/// Great-circle distance in km between two (lat, lon) points.
pub fn distance_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la1, lo1, la2, lo2) = (a.0.to_radians(), a.1.to_radians(), b.0.to_radians(), b.1.to_radians());
    let h = ((la2 - la1) / 2.0).sin().powi(2) + la1.cos() * la2.cos() * ((lo2 - lo1) / 2.0).sin().powi(2);
    2.0 * 6371.0 * h.sqrt().asin()
}

fn number(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())
}

pub fn parse_quake(v: &Value, home: (f64, f64)) -> Option<Value> {
    let g = &v["Infogempa"]["gempa"];
    let (lat, lon) = g["Coordinates"].as_str()?.split_once(',')?;
    let at = (lat.trim().parse::<f64>().ok()?, lon.trim().parse::<f64>().ok()?);
    Some(json!({
        "id": g["DateTime"].as_str()?,
        "magnitude": number(&g["Magnitude"])?,
        "depth": g["Kedalaman"].as_str().unwrap_or(""),
        "region": g["Wilayah"].as_str().unwrap_or(""),
        "time": g["Jam"].as_str().unwrap_or(""),
        "potential": g["Potensi"].as_str().unwrap_or(""),
        "distanceKm": distance_km(home, at).round(),
    }))
}

pub async fn latest_quake(s: &Settings) -> R<Option<Value>> {
    let text = get_text("https://data.bmkg.go.id/DataMKG/TEWS/autogempa.json").await?;
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(parse_quake(&v, home(s).await))
}

/// Inner texts of every `<name>…</name>` in a small, trusted-shape XML document.
fn tags<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    let (open, close) = (format!("<{name}>"), format!("</{name}>"));
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        let after = &rest[i + open.len()..];
        let Some(j) = after.find(&close) else { break };
        out.push(after[..j].trim());
        rest = &after[j + close.len()..];
    }
    out
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// Ray casting: is (lat, lon) inside a CAP polygon "lat,lon lat,lon …"?
pub fn inside(point: (f64, f64), polygon: &str) -> bool {
    let pts: Vec<(f64, f64)> = polygon
        .split_whitespace()
        .filter_map(|p| {
            let (a, b) = p.split_once(',')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .collect();
    if pts.len() < 3 {
        return false;
    }
    let (y, x) = point;
    let mut hit = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let ((yi, xi), (yj, xj)) = (pts[i], pts[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            hit = !hit;
        }
        j = i;
    }
    hit
}

/// One CAP alert, when one of its polygons covers `home`.
pub fn parse_warning(cap: &str, home: (f64, f64)) -> Option<Value> {
    if !tags(cap, "polygon").iter().any(|p| inside(home, p)) {
        return None;
    }
    Some(json!({
        "id": tags(cap, "identifier").first()?,
        "headline": unescape(tags(cap, "headline").first()?),
        "event": unescape(tags(cap, "event").first().copied().unwrap_or("")),
        "expires": tags(cap, "expires").first().copied().unwrap_or(""),
    }))
}

pub async fn weather_warnings(s: &Settings) -> R<Vec<Value>> {
    let rss = get_text("https://www.bmkg.go.id/alerts/nowcast/id").await?;
    let home = home(s).await;
    let mut out = Vec::new();
    // Only BMKG's own alert documents are followed.
    for link in tags(&rss, "link").into_iter().filter(|l| l.starts_with("https://www.bmkg.go.id/alerts/nowcast/") && l.ends_with("_alert.xml")).take(40) {
        if let Ok(cap) = get_text(link).await {
            out.extend(parse_warning(&cap, home));
        }
    }
    Ok(out)
}

/// Rupiah per one unit of each currency ("USD" -> 16 400), from open.er-api.com (daily).
pub async fn rupiah_rates(codes: &[String]) -> R<Value> {
    let text = get_text("https://open.er-api.com/v6/latest/IDR").await?;
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(rates_from(&v, codes))
}

pub fn rates_from(v: &Value, codes: &[String]) -> Value {
    let rates: Vec<Value> = codes
        .iter()
        .filter_map(|c| {
            let per_idr = v["rates"][c.as_str()].as_f64().filter(|r| *r > 0.0)?;
            Some(json!({ "code": c, "idr": 1.0 / per_idr }))
        })
        .collect();
    json!({ "rates": rates, "updated": v["time_last_update_unix"].as_i64() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quake_distance_and_fields() {
        let v = json!({ "Infogempa": { "gempa": { "DateTime": "2026-12-08T16:27:39+00:00", "Coordinates": "-8.55,116.04", "Magnitude": "5.6", "Kedalaman": "14 km", "Wilayah": "Lombok", "Jam": "23:27 WIB", "Potensi": "Tidak berpotensi tsunami" } } });
        let q = parse_quake(&v, (-8.58, 116.1)).unwrap();
        assert_eq!(q["magnitude"], json!(5.6));
        assert!(q["distanceKm"].as_f64().unwrap() < 10.0);
        let far = parse_quake(&v, (-6.92, 107.61)).unwrap();
        assert!((800.0..1100.0).contains(&far["distanceKm"].as_f64().unwrap()));
        assert!(parse_quake(&json!({}), (0.0, 0.0)).is_none());
        // Jakarta - Bandung is about 120 km.
        assert!((100.0..140.0).contains(&distance_km((-6.2088, 106.8456), (-6.9222, 107.6069))));
    }

    #[test]
    fn a_warning_counts_only_inside_its_polygon() {
        let cap = "<alert><identifier>x.1</identifier><info><event>Hujan Lebat</event><expires>2026-12-09T05:00:00+07:00</expires><headline>Hujan &amp; Petir di Jawa Barat</headline><area><polygon>-7.0,107.5 -7.0,107.7 -6.8,107.7 -6.8,107.5 -7.0,107.5</polygon></area></info></alert>";
        let w = parse_warning(cap, (-6.92, 107.61)).unwrap();
        assert_eq!(w["headline"], json!("Hujan & Petir di Jawa Barat"));
        assert_eq!(w["id"], json!("x.1"));
        assert!(parse_warning(cap, (-6.2, 106.8)).is_none());
        assert!(!inside((0.0, 0.0), "1,1 2,2"));
    }

    #[test]
    fn rupiah_per_unit() {
        let v = json!({ "rates": { "USD": 0.00005, "SAR": 0.0002, "IDR": 1.0 }, "time_last_update_unix": 1 });
        let r = rates_from(&v, &["USD".into(), "XXX".into(), "SAR".into()]);
        assert_eq!(r["rates"], json!([{ "code": "USD", "idr": 20000.0 }, { "code": "SAR", "idr": 5000.0 }]));
    }
}
