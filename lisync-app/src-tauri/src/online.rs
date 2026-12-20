//! Everything LiSync asks of the internet goes through here, and only when the user wants it

use std::time::Duration;

use lisync_core::lrclib::Record;
use serde::{Deserialize, Serialize};
use ureq::Agent;

use crate::error::{AppError, AppResult};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPOSITORY: &str = "https://github.com/xmedo1/LiSync";
const LATEST_RELEASE: &str = "https://api.github.com/repos/xmedo1/LiSync/releases/latest";
const LRCLIB_SEARCH: &str = "https://lrclib.net/api/search";

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub version: String,
    pub url: String,
}

fn agent() -> Agent {
    Agent::config_builder()
        .user_agent(format!("LiSync {VERSION} ({REPOSITORY})"))
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .into()
}

pub fn latest_release() -> AppResult<Release> {
    let site = "GitHub";
    let release: GithubRelease = agent()
        .get(LATEST_RELEASE)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|error| AppError::online(site, error))?
        .body_mut()
        .read_json()
        .map_err(|error| AppError::online(site, error))?;
    Ok(Release {
        version: release.tag_name.trim_start_matches('v').to_string(),
        url: release.html_url,
    })
}

// At most 20 results, as LRCLIB has no further pages
pub fn search_lrclib(title: &str, artist: &str) -> AppResult<Vec<Record>> {
    let site = "LRCLIB";
    let mut request = agent().get(LRCLIB_SEARCH).query("track_name", title);
    if !artist.trim().is_empty() {
        request = request.query("artist_name", artist);
    }
    request
        .call()
        .map_err(|error| AppError::online(site, error))?
        .body_mut()
        .read_json()
        .map_err(|error| AppError::online(site, error))
}
