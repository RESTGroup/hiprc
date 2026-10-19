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

/// Function declarations per historical ROCm header set.
pub struct HeaderHistory {
    entries: Vec<HistoryEntry>,
}

struct HistoryEntry {
    version: (u32, u32),
    headers: HashMap<String, std::collections::HashSet<String>>,
}

const HEADERS: &[&str] = &[
    "hip/hip_runtime_api.h",
    "hip/hiprtc.h",
    "hipblas/hipblas.h",
    "hipblaslt/hipblaslt.h",
    "hiprand/hiprand.h",
];

impl HeaderHistory {
    /// Loads `manifest.tsv` from `dir` (`<version>\t<include dir>` per line).
    pub fn load(dir: &Path) -> Result<Self> {
        let manifest = dir.join("manifest.tsv");
        let content = std::fs::read_to_string(&manifest)
            .with_context(|| format!("failed to read {}", manifest.display()))?;
        let mut entries = Vec::new();
        for line in content.lines() {
            let Some((version, include)) = line.split_once('\t') else {
                continue;
            };
            let Some(version) = parse_version(version) else {
                continue;
            };
            let mut include = std::path::PathBuf::from(include.trim());
            if include.is_relative() {
                include = manifest.parent().unwrap_or(Path::new("")).join(include);
            }
            let mut headers = HashMap::new();
            for header in HEADERS {
                if let Ok(text) = std::fs::read_to_string(include.join(header)) {
                    headers.insert(header.to_string(), declared_functions(&text));
                }
            }
            entries.push(HistoryEntry { version, headers });
        }
        entries.sort_by_key(|entry| entry.version);
        anyhow::ensure!(
            !entries.is_empty(),
            "no usable entries in {}",
            manifest.display()
        );
        anyhow::ensure!(
            entries.iter().any(|entry| !entry.headers.is_empty()),
            "no header files found from {}; check the paths in the manifest",
            manifest.display()
        );
        Ok(Self { entries })
    }

    /// Whether any historical header set includes `header`.
    pub fn has_header(&self, header: &str) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.headers.contains_key(header))
    }

    /// The first historical version that declares `name` in `header`.
    pub fn introduction(&self, header: &str, name: &str) -> Option<(u32, u32)> {
        self.entries
            .iter()
            .find(|entry| {
                entry
                    .headers
                    .get(header)
                    .is_some_and(|functions| functions.contains(name))
            })
            .map(|entry| entry.version)
    }
}

fn parse_version(text: &str) -> Option<(u32, u32)> {
    let mut parts = text.trim().split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// Collects identifiers immediately followed by `(`, after stripping comments.
fn declared_functions(text: &str) -> std::collections::HashSet<String> {
    let stripped = strip_comments(text);
    let bytes = stripped.as_bytes();
    let mut functions = std::collections::HashSet::new();
    let mut index = 0;
    while index < bytes.len() {
        if is_ident_start(bytes[index]) {
            let start = index;
            while index < bytes.len() && is_ident_continue(bytes[index]) {
                index += 1;
            }
            let name = &stripped[start..index];
            let mut next = index;
            while next < bytes.len() && bytes[next].is_ascii_whitespace() {
                next += 1;
            }
            if next < bytes.len() && bytes[next] == b'(' {
                functions.insert(name.to_string());
            }
        } else {
            index += 1;
        }
    }
    functions
}

fn is_ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn is_ident_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn strip_comments(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut in_block = false;
    for line in text.lines() {
        let mut rest = line;
        loop {
            if in_block {
                match rest.find("*/") {
                    Some(end) => {
                        rest = &rest[end + 2..];
                        in_block = false;
                    }
                    None => break,
                }
            } else {
                match rest.find("/*") {
                    Some(start) => {
                        output.push_str(&rest[..start]);
                        match rest[start + 2..].find("*/") {
                            Some(end) => rest = &rest[start + 2 + end + 2..],
                            None => {
                                in_block = true;
                                break;
                            }
                        }
                    }
                    None => match rest.find("//") {
                        Some(start) => {
                            output.push_str(&rest[..start]);
                            break;
                        }
                        None => {
                            output.push_str(rest);
                            break;
                        }
                    },
                }
            }
        }
        output.push('\n');
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_declarations_and_skips_comments() {
        let text = r#"
// hipFoo(should not count)
/* hipBar(also not)
   hipBaz( */
hipError_t hipReal(int x);
hipError_t hipSpaced (int x);
HIP_PUBLIC_API hipblasStatus_t hipblasReal(void);
#define HIP_MACRO(x) (x)
"#;
        let functions = declared_functions(text);
        assert!(functions.contains("hipReal"));
        assert!(functions.contains("hipSpaced"));
        assert!(functions.contains("hipblasReal"));
        assert!(functions.contains("HIP_MACRO"));
        assert!(!functions.contains("hipFoo"));
        assert!(!functions.contains("hipBar"));
        assert!(!functions.contains("hipBaz"));
    }

    #[test]
    fn parses_manifest_versions() {
        assert_eq!(parse_version("6.4.4"), Some((6, 4)));
        assert_eq!(parse_version("7.14.60850"), Some((7, 14)));
        assert_eq!(parse_version("nonsense"), None);
    }
}
