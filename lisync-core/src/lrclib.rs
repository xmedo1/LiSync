//! Search results from LRCLIB (https://lrclib.net), put in order for the open song

use serde::{Deserialize, Serialize};

use crate::lyrics::Lyrics;

const SAME_LENGTH_SECONDS: f64 = 2.0;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub id: u64,
    pub track_name: String,
    pub artist_name: String,
    #[serde(default)]
    pub album_name: Option<String>,
    #[serde(default)]
    pub duration: Option<f64>,
    #[serde(default)]
    pub instrumental: bool,
    #[serde(default)]
    pub plain_lyrics: Option<String>,
    #[serde(default)]
    pub synced_lyrics: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub id: u64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub seconds: Option<f64>,
    // The result's length minus the song's, when both are known
    pub difference: Option<f64>,
    pub same_length: bool,
    pub instrumental: bool,
    pub plain: Option<String>,
    pub synced: Option<String>,
}

// Closest in length first; with no lengths to compare, LRCLIB's own order stays
pub fn rank(records: Vec<Record>, song_seconds: Option<f64>) -> Vec<Found> {
    let mut found: Vec<Found> = records
        .into_iter()
        .map(|record| found(record, song_seconds))
        .collect();
    found.sort_by(|a, b| distance(a).total_cmp(&distance(b)));
    found
}

fn found(record: Record, song_seconds: Option<f64>) -> Found {
    let difference = match (record.duration, song_seconds) {
        (Some(result), Some(song)) => Some(result - song),
        _ => None,
    };
    let synced = not_empty(record.synced_lyrics);
    // Some results have only synced lyrics; their text without the times is the plain version
    let plain = not_empty(record.plain_lyrics).or_else(|| synced.as_deref().map(without_times));
    Found {
        id: record.id,
        title: record.track_name,
        artist: record.artist_name,
        album: record.album_name.unwrap_or_default(),
        seconds: record.duration,
        difference,
        same_length: difference.is_some_and(|difference| difference.abs() <= SAME_LENGTH_SECONDS),
        instrumental: record.instrumental,
        plain,
        synced,
    }
}

fn distance(found: &Found) -> f64 {
    found.difference.map_or(f64::INFINITY, f64::abs)
}

fn not_empty(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.trim().is_empty())
}

fn without_times(synced: &str) -> String {
    let lyrics = Lyrics::from_lrc(synced);
    let lines: Vec<&str> = lyrics.lines.iter().map(|line| line.text.as_str()).collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: u64, duration: Option<f64>) -> Record {
        Record {
            id,
            track_name: "Amazing Grace".to_string(),
            artist_name: "Choir".to_string(),
            album_name: None,
            duration,
            instrumental: false,
            plain_lyrics: Some("Amazing grace".to_string()),
            synced_lyrics: None,
        }
    }

    fn ids(found: &[Found]) -> Vec<u64> {
        found.iter().map(|found| found.id).collect()
    }

    #[test]
    fn reads_a_result_as_lrclib_sends_it() {
        let json = r#"[{"id":7,"name":"Amazing Grace","trackName":"Amazing Grace","artistName":"Choir","albumName":null,"duration":385.0,"instrumental":false,"plainLyrics":"Amazing grace","syncedLyrics":null}]"#;

        let records: Vec<Record> = serde_json::from_str(json).unwrap();

        assert_eq!(records[0].id, 7);
        assert_eq!(records[0].album_name, None);
        assert_eq!(records[0].duration, Some(385.0));
    }

    #[test]
    fn the_closest_length_comes_first() {
        let records = vec![
            record(1, Some(242.0)),
            record(2, Some(386.0)),
            record(3, None),
            record(4, Some(385.0)),
        ];

        let found = rank(records, Some(385.0));

        assert_eq!(ids(&found), vec![4, 2, 1, 3]);
    }

    #[test]
    fn without_the_song_s_length_the_order_stays() {
        let records = vec![record(1, Some(242.0)), record(2, Some(386.0))];

        let found = rank(records, None);

        assert_eq!(ids(&found), vec![1, 2]);
        assert_eq!(found[0].difference, None);
        assert!(!found[0].same_length);
    }

    #[test]
    fn within_two_seconds_is_the_same_length() {
        let records = vec![record(1, Some(387.0)), record(2, Some(388.5))];

        let found = rank(records, Some(385.0));

        assert!(found[0].same_length);
        assert_eq!(found[0].difference, Some(2.0));
        assert!(!found[1].same_length);
    }

    #[test]
    fn synced_lyrics_give_the_plain_ones_when_those_are_missing() {
        let mut only_synced = record(1, None);
        only_synced.plain_lyrics = Some("  ".to_string());
        only_synced.synced_lyrics =
            Some("[00:01.00]Amazing grace\n[00:05.00]How sweet".to_string());

        let found = rank(vec![only_synced], None);

        assert_eq!(found[0].plain.as_deref(), Some("Amazing grace\nHow sweet"));
        assert!(found[0].synced.is_some());
    }

    #[test]
    fn empty_lyrics_count_as_none() {
        let mut instrumental = record(1, None);
        instrumental.instrumental = true;
        instrumental.plain_lyrics = Some(String::new());
        instrumental.synced_lyrics = Some(String::new());

        let found = rank(vec![instrumental], None);

        assert_eq!(found[0].plain, None);
        assert_eq!(found[0].synced, None);
    }
}
