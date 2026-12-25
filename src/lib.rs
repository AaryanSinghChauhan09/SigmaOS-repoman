#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS unified `deb822` APT/PPA and Flatpak repository source manager (`SigmaOS-repoman`).
//!
//! Enforces `Signed-By:` keyring paths (never `apt-key`), rejects floating
//! suites (`stable`, `testing`), validates HTTPS/file URIs and `..` path
//! traversal, and manages both `.sources` (`deb822`) and Flatpak remote configs
//! with `--dry-run` default and `--apply`/`--json` support.

use std::fs;
use std::path::{Component, Path};

use thiserror::Error;

/// Errors returned by `SigmaOS-repoman`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RepomanError {
    /// Input path contains `..` traversal.
    #[error("unsafe path rejected: {0}")]
    UnsafePath(String),

    /// Floating suite name (e.g. `stable`, `testing`) is disallowed.
    #[error("floating suite '{0}' is disallowed; use a pinned suite")]
    FloatingSuite(String),

    /// Source or remote validation error.
    #[error("repository validation error: {0}")]
    Validation(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(String),
}

/// Floating suite names rejected for reproducible package sources.
pub const FLOATING_SUITES: &[&str] = &["stable", "testing", "oldstable", "oldoldstable"];

/// A `deb822` APT `.sources` repository definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deb822Source {
    /// Source identifier / file stem.
    pub id: String,
    /// Repository URI (`https://...` or `file:///...`).
    pub uri: String,
    /// Pinned suites (e.g. `["trixie", "trixie-updates"]`).
    pub suites: Vec<String>,
    /// Archive components (e.g. `["main", "non-free-firmware"]`).
    pub components: Vec<String>,
    /// Path to GPG keyring (`Signed-By:`).
    pub signed_by: String,
    /// Whether the source is enabled.
    pub enabled: bool,
}

/// A Flatpak remote definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatpakRemote {
    /// Remote name (e.g. `flathub`).
    pub name: String,
    /// Remote repo URL (`https://...`).
    pub url: String,
    /// Whether the remote is enabled.
    pub enabled: bool,
}

/// Validate that a path contains no `..` parent traversal components.
pub fn validate_safe_path(path: &Path) -> Result<(), RepomanError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(RepomanError::UnsafePath(path.display().to_string()));
        }
    }
    Ok(())
}

/// Validate a repository URI (must be `https://` or `file:///`).
pub fn validate_uri(uri: &str) -> Result<(), RepomanError> {
    let trimmed = uri.trim();
    if trimmed.starts_with("https://") || trimmed.starts_with("file:///") {
        Ok(())
    } else {
        Err(RepomanError::Validation(format!(
            "insecure or unsupported URI '{trimmed}' (require https:// or file:///)"
        )))
    }
}

/// Render a `deb822` `.sources` stanza, enforcing `Signed-By:` and pinned suites.
pub fn render_deb822(src: &Deb822Source) -> Result<String, RepomanError> {
    if src.id.trim().is_empty() || src.id.contains('/') || src.id.contains("..") {
        return Err(RepomanError::Validation(format!(
            "invalid source id '{}'",
            src.id
        )));
    }
    validate_uri(&src.uri)?;
    if src.suites.is_empty() {
        return Err(RepomanError::Validation("suites cannot be empty".into()));
    }
    for s in &src.suites {
        let t = s.trim();
        if t.is_empty() {
            return Err(RepomanError::Validation(
                "suite token cannot be empty".into(),
            ));
        }
        if FLOATING_SUITES.contains(&t) {
            return Err(RepomanError::FloatingSuite(t.to_string()));
        }
    }
    if src.signed_by.trim().is_empty() {
        return Err(RepomanError::Validation(
            "Signed-By keyring path is required".into(),
        ));
    }
    validate_safe_path(Path::new(&src.signed_by))?;

    let comps = if src.components.is_empty() {
        "main".to_string()
    } else {
        src.components.join(" ")
    };

    Ok(format!(
        "Types: deb\n\
         URIs: {}\n\
         Suites: {}\n\
         Components: {}\n\
         Signed-By: {}\n\
         Enabled: {}\n",
        src.uri.trim(),
        src.suites.join(" "),
        comps,
        src.signed_by.trim(),
        if src.enabled { "yes" } else { "no" }
    ))
}

/// Write or dry-run writing a `.sources` file inside `sources_dir`.
pub fn apply_deb822_source(
    sources_dir: &Path,
    src: &Deb822Source,
    dry_run: bool,
) -> Result<(String, String), RepomanError> {
    validate_safe_path(sources_dir)?;
    let rendered = render_deb822(src)?;
    let dest = sources_dir.join(format!("{}.sources", src.id.trim()));
    if !dry_run {
        fs::create_dir_all(sources_dir).map_err(|e| RepomanError::Io(e.to_string()))?;
        fs::write(&dest, &rendered).map_err(|e| RepomanError::Io(e.to_string()))?;
    }
    Ok((dest.display().to_string(), rendered))
}

/// Plan or apply a Flatpak remote configuration record.
pub fn apply_flatpak_remote(
    remotes_dir: &Path,
    remote: &FlatpakRemote,
    dry_run: bool,
) -> Result<(String, String), RepomanError> {
    validate_safe_path(remotes_dir)?;
    if remote.name.trim().is_empty() || remote.name.contains("..") || remote.name.contains('/') {
        return Err(RepomanError::Validation(format!(
            "invalid remote name '{}'",
            remote.name
        )));
    }
    validate_uri(&remote.url)?;

    let body = format!(
        "[Flatpak Remote \"{}\"]\nUrl={}\nxa.disable={}\n",
        remote.name.trim(),
        remote.url.trim(),
        if remote.enabled { "false" } else { "true" }
    );
    let dest = remotes_dir.join(format!("{}.flatpakremote", remote.name.trim()));
    if !dry_run {
        fs::create_dir_all(remotes_dir).map_err(|e| RepomanError::Io(e.to_string()))?;
        fs::write(&dest, &body).map_err(|e| RepomanError::Io(e.to_string()))?;
    }
    Ok((dest.display().to_string(), body))
}
