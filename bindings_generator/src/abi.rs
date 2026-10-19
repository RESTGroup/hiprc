//! Reads the HIP ELF symbol-version map from an installed `libamdhip64`.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

/// Maps symbol name to the HIP ABI node that introduced it.
pub type SymbolNodes = HashMap<String, (u32, u32)>;

pub fn read_symbol_nodes(lib: &Path) -> Result<SymbolNodes> {
    let output = Command::new("nm")
        .args(["-D", "--with-symbol-versions"])
        .arg(lib)
        .output()
        .with_context(|| format!("failed to run nm on {}", lib.display()))?;
    anyhow::ensure!(
        output.status.success(),
        "nm failed on {}: {}",
        lib.display(),
        String::from_utf8_lossy(&output.stderr)
    );

    let mut nodes = SymbolNodes::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let Some(token) = line.split_whitespace().last() else {
            continue;
        };
        let Some((symbol, version)) = token.split_once('@') else {
            continue;
        };
        let Some(version) = version.trim_start_matches('@').strip_prefix("hip_") else {
            continue;
        };
        let symbol = symbol.trim_start_matches('@');
        if let Some((major, minor)) = parse_node(version) {
            nodes.insert(symbol.to_string(), (major, minor));
        }
    }
    Ok(nodes)
}

fn parse_node(version: &str) -> Option<(u32, u32)> {
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}
