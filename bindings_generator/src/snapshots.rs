//! Historical ROCm header snapshots used as the binding source.

use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

include!("../../releases.rs");

/// One ROCm release's header set.
#[derive(Clone, Debug)]
pub struct Snapshot {
    /// Version as recorded in the manifest, e.g. `7.14.0`.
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
            anyhow::bail!(
                "invalid manifest line in {}: expected `<label>\\t<include>`, got `{line}`",
                manifest.display()
            );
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

/// Selects one snapshot per ABI node, preferring the newest release in the
/// node's interval and skipping releases that do not ship `header`.
///
/// The ABI nodes are the version axis, so several releases can map to one
/// feature (for example 7.13 still exports only `hip_7.2`). Using the newest
/// headers in the interval keeps one binding set per feature without
/// pretending that patch releases are separately selectable.
pub fn select_for_module(snapshots: &[Snapshot], header: &str) -> Vec<Snapshot> {
    let mut by_feature: BTreeMap<&'static str, Snapshot> = BTreeMap::new();
    for snapshot in snapshots {
        if !snapshot.include.join(header).is_file() {
            continue;
        }
        let feature = feature_for_rocm(snapshot.version.0, snapshot.version.1);
        by_feature.insert(feature, snapshot.clone());
    }
    let mut selected: Vec<Snapshot> = by_feature.into_values().collect();
    selected.sort_by_key(|snapshot| snapshot.version);
    selected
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

    #[test]
    fn rejects_manifest_lines_without_a_tab() {
        let dir = std::env::temp_dir().join(format!(
            "hiprc-snapshots-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        std::fs::write(dir.join("manifest.tsv"), "rocm-7.0.2 include/hip\n")
            .expect("write manifest");
        let error = load(&dir).expect_err("malformed line must fail");
        assert!(error.to_string().contains("expected `<label>"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
