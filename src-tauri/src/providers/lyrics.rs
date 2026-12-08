//! Synced lyrics from LRCLIB (lrclib.net, free, no key) for the playing Spotify track.
//! Asked only while Spotify plays a track; the media widget caches the answer per track.

use std::time::Duration;

use serde_json::Value;

use super::api_poller::CLIENT;

const GET: &str = "https://lrclib.net/api/get";
const SEARCH: &str = "https://lrclib.net/api/search";

/// The LRC text (`[mm:ss.xx] line`) of the track, or `None` when LRCLIB has no timed lyrics for it.
pub async fn synced(track: &str, artist: &str, album: &str, duration_s: u32) -> Result<Option<String>, String> {
    let track = track.trim();
    if track.is_empty() {
        return Ok(None);
    }
    let duration = duration_s.to_string();
    let res = CLIENT
        .get(GET)
        .query(&[("track_name", track), ("artist_name", artist.trim()), ("album_name", album.trim()), ("duration", duration.as_str())])
        .timeout(Duration::from_secs(12))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if res.status().is_success() {
        let hit: Value = res.json().await.map_err(|e| e.to_string())?;
        if let Some(lrc) = lrc_of(&hit) {
            return Ok(Some(lrc));
        }
    } else if res.status().as_u16() != 404 {
        return Err(format!("LRCLIB {}", res.status().as_u16()));
    }
    // No exact match (album or length differ): the closest-length search hit that has timings.
    let hits: Value = CLIENT
        .get(SEARCH)
        .query(&[("track_name", track), ("artist_name", artist.trim())])
        .timeout(Duration::from_secs(12))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    Ok(best_hit(&hits, duration_s as f64))
}

fn lrc_of(hit: &Value) -> Option<String> {
    hit.get("syncedLyrics").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).map(str::to_owned)
}

/// Among search hits with timed lyrics, the one whose length is nearest the player's (within 8 s when known).
fn best_hit(hits: &Value, duration_s: f64) -> Option<String> {
    let list = hits.as_array()?;
    let timed = list.iter().filter_map(|h| Some((h, lrc_of(h)?)));
    if duration_s <= 0.0 {
        return timed.map(|(_, l)| l).next();
    }
    timed
        .map(|(h, l)| ((h.get("duration").and_then(Value::as_f64).unwrap_or(f64::MAX) - duration_s).abs(), l))
        .filter(|(gap, _)| *gap <= 8.0)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, l)| l)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn picks_the_timed_hit_nearest_in_length() {
        let hits = json!([
            { "duration": 200.0, "syncedLyrics": null, "plainLyrics": "x" },
            { "duration": 240.0, "syncedLyrics": "[00:01.00] far" },
            { "duration": 203.0, "syncedLyrics": "[00:01.00] near" },
            { "duration": 199.0, "syncedLyrics": "  " },
        ]);
        assert_eq!(best_hit(&hits, 201.0).as_deref(), Some("[00:01.00] near"));
        assert_eq!(best_hit(&hits, 400.0), None, "nothing within 8 s");
        assert_eq!(best_hit(&hits, 0.0).as_deref(), Some("[00:01.00] far"), "unknown length: first timed hit");
        assert_eq!(best_hit(&json!({}), 200.0), None);
    }
}
