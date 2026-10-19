//! Historical ROCm header snapshots used as the binding source.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// One ROCm release's header set.
pub struct Snapshot {
    /// Version as recorded in the manifest, e.g. `7.14.60850`.
    pub label: String,
    pub version: (u32, u32, u32),
    /// Directory containing the module include trees.
    pub include: PathBuf,
}

/// Loads `manifest.tsv` from `dir` (`<version>\t<include dir>` per line).
///
/// Relative include directories are resolved against `dir`, so a snapshot
/// tree can be moved without rewriting the manifest.
pub fn load(dir: &Path) -> Result<Vec<Snapshot>> {
    let manifest = dir.join("manifest.tsv");
    let content = std::fs::read_to_string(&manifest)
        .with_context(|| format!("failed to read {}", manifest.display()))?;

    let mut snapshots = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((label, include)) = line.split_once('\t') else {
            continue;
        };
        let label = label.trim();
        let mut include = PathBuf::from(include.trim());
        if include.is_relative() {
            include = dir.join(include);
        }
        snapshots.push(Snapshot {
            label: label.to_string(),
            version: parse_version(label)
                .with_context(|| format!("invalid version `{label}` in {}", manifest.display()))?,
            include,
        });
    }

    snapshots.sort_by_key(|snapshot| snapshot.version);
    anyhow::ensure!(
        !snapshots.is_empty(),
        "no entries in {}; run scripts/fetch-rocm-headers.sh",
        manifest.display()
    );
    for pair in snapshots.windows(2) {
        anyhow::ensure!(
            pair[0].version != pair[1].version,
            "duplicate version {} in {}",
            pair[0].label,
            manifest.display()
        );
    }
    Ok(snapshots)
}

fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.trim().split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_manifest_versions() {
        assert_eq!(parse_version("6.4.4"), Some((6, 4, 4)));
        assert_eq!(parse_version("7.14.60850"), Some((7, 14, 60850)));
        assert_eq!(parse_version("7.2"), Some((7, 2, 0)));
        assert_eq!(parse_version("nonsense"), None);
    }
}
