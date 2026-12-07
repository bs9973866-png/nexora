use anyhow::{Context, Result};
use serde::Deserialize;

pub const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Debug, Clone, Deserialize)]
pub struct VersionManifest {
    pub latest: LatestVersions,
    pub versions: Vec<VersionEntry>,
}
#[derive(Debug, Clone, Deserialize)]
pub struct LatestVersions { pub release: String, pub snapshot: String }
#[derive(Debug, Clone, Deserialize)]
pub struct VersionEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "releaseTime")]
    pub release_time: String,
    pub url: String,
}
pub fn fetch_manifest() -> Result<VersionManifest> {
    let response = reqwest::blocking::Client::builder()
        .user_agent(concat!("NEXORA-Launcher/", env!("CARGO_PKG_VERSION")))
        .build()?
        .get(MANIFEST_URL).send()?.error_for_status()?;
    response.json().context("Parsing Mojang version manifest")
}
pub fn parse_manifest(json: &str) -> Result<VersionManifest> {
    Ok(serde_json::from_str(json).context("Invalid Mojang version manifest")?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_manifest_shape() {
        let json = r#"{"latest":{"release":"1.20.4","snapshot":"24w01a"},"versions":[{"id":"1.20.4","type":"release","url":"https://example.test/version.json","releaseTime":"2023-12-07T00:00:00+00:00"}]}"#;
        let parsed = parse_manifest(json).unwrap();
        assert_eq!(parsed.latest.release, "1.20.4");
        assert_eq!(parsed.versions[0].kind, "release");
    }
}
