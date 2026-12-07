use anyhow::{bail, Context, Result};
use serde::Deserialize;
use sha1::{Digest, Sha1};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize)]
struct VersionDetails {
    downloads: VersionDownloads,
}

#[derive(Debug, Deserialize)]
struct VersionDownloads {
    client: DownloadArtifact,
}

#[derive(Debug, Deserialize)]
struct DownloadArtifact {
    url: String,
    sha1: String,
    size: u64,
}

/// Downloads the official client jar described by a Mojang version-details URL
/// and verifies both its declared size and SHA-1 before replacing the installed file.
/// Libraries, assets, natives and launch arguments are handled by later installer stages.
pub fn install_client_jar(
    version_id: &str,
    version_details_url: &str,
    game_dir: &Path,
) -> Result<PathBuf> {
    if version_id.is_empty()
        || version_id == "."
        || version_id == ".."
        || version_id.len() > 64
        || !version_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')
    {
        bail!("Invalid Minecraft version identifier");
    }
    if !version_details_url.starts_with("https://") {
        bail!("Minecraft version metadata must use HTTPS");
    }

    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!("NEXORA-Launcher/", env!("CARGO_PKG_VERSION")))
        .build()?;

    // VersionEntry.url already points directly to the per-version JSON document.
    // Do not treat that document as the global version manifest.
    let details: VersionDetails = client
        .get(version_details_url)
        .send()?
        .error_for_status()?
        .json()
        .context("Could not parse Mojang version details")?;

    let artifact = details.downloads.client;
    if !artifact.url.starts_with("https://") {
        bail!("Minecraft client download URL must use HTTPS");
    }
    if artifact.sha1.len() != 40 || !artifact.sha1.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!("Mojang metadata contains an invalid SHA-1");
    }

    let response = client.get(&artifact.url).send()?.error_for_status()?;
    let bytes = response
        .bytes()
        .context("Downloading Minecraft client jar")?;
    if bytes.len() as u64 != artifact.size {
        bail!(
            "Client jar size mismatch: expected {}, got {}",
            artifact.size,
            bytes.len()
        );
    }

    let digest = format!("{:x}", Sha1::digest(&bytes));
    if !digest.eq_ignore_ascii_case(&artifact.sha1) {
        bail!("Client jar SHA-1 verification failed");
    }

    let version_dir = game_dir.join("versions").join(version_id);
    fs::create_dir_all(&version_dir)?;
    let destination = version_dir.join(format!("{version_id}.jar"));
    let temp = version_dir.join(format!("{version_id}.jar.part"));

    {
        let mut file = fs::File::create(&temp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
    }

    // Windows rename does not replace an existing destination file.
    if destination.exists() {
        fs::remove_file(&destination).context("Could not replace previous client jar")?;
    }
    fs::rename(&temp, &destination).context("Could not finalize client jar")?;
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_version_ids_before_network_access() {
        let dir = tempfile::tempdir().unwrap();
        for invalid in ["..", "../1.20.4", "1.20.4\\\\client", ""] {
            assert!(
                install_client_jar(invalid, "https://example.invalid/version.json", dir.path())
                    .is_err(),
                "must reject {invalid:?}"
            );
        }
    }

    #[test]
    fn rejects_non_https_metadata_urls() {
        let dir = tempfile::tempdir().unwrap();
        assert!(
            install_client_jar("1.20.4", "http://example.invalid/version.json", dir.path())
                .is_err()
        );
    }
}
