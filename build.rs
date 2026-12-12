//! Build-time configuration for hiprc.
//!
//! Resolves the toolkit ABI node (ROCm or DTK) to compile against, selects the
//! linking mode, and records installation paths for runtime library lookup.

use std::path::{Path, PathBuf};
use std::process::Command;

include!("releases.rs");

fn node_enabled(node: &AbiNode) -> bool {
    match node.feature {
        "rocm-06040" => cfg!(feature = "rocm-06040"),
        "rocm-07000" => cfg!(feature = "rocm-07000"),
        "rocm-07020" => cfg!(feature = "rocm-07020"),
        "rocm-07140" => cfg!(feature = "rocm-07140"),
        "rocm-10000" => cfg!(feature = "rocm-10000"),
        "rocm-10010" => cfg!(feature = "rocm-10010"),
        "rocm-10020" => cfg!(feature = "rocm-10020"),
        "dtk-25040" => cfg!(feature = "dtk-25040"),
        "dtk-26040" => cfg!(feature = "dtk-26040"),
        "dtk-26100" => cfg!(feature = "dtk-26100"),
        _ => false,
    }
}

/// Map a toolkit release version to the ABI node it belongs to.
fn node_for_version(family: AbiFamily, major: u32, minor: u32) -> Option<&'static AbiNode> {
    node_for(family, major, minor)
}

fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let first = text
        .split(|c: char| c.is_whitespace() || c == '-')
        .find(|s| !s.is_empty())?;
    let mut parts = first.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().unwrap_or(0);
    Some((major, minor, patch))
}

fn root_from_env(family: AbiFamily) -> Option<PathBuf> {
    let vars: &[&str] = match family {
        AbiFamily::Rocm => &["HIPRC_ROCM_ROOT", "HIP_PATH", "ROCM_PATH"],
        AbiFamily::Dtk => &["HIPRC_DTK_ROOT", "HIP_PATH", "ROCM_PATH"],
    };
    vars.iter().find_map(|var| {
        let path = PathBuf::from(std::env::var(var).ok()?);
        // `HIP_PATH` and `ROCM_PATH` can point at either toolkit; never use a
        // DTK tree as a ROCm link root.
        if family == AbiFamily::Rocm && dtk_from_root(&path).is_some() {
            None
        } else {
            Some(path)
        }
    })
}

/// A DTK root the user explicitly named, or a HIP path under `dtk-<version>`.
///
/// `HIPRC_DTK_ROOT` may use any directory name; `HIP_PATH` and `ROCM_PATH`
/// are shared with ROCm and only count when they look like a DTK install.
fn dtk_root_from_env(version: (u32, u32)) -> Option<PathBuf> {
    if let Ok(root) = std::env::var("HIPRC_DTK_ROOT") {
        return Some(PathBuf::from(root));
    }
    ["HIP_PATH", "ROCM_PATH"].iter().find_map(|var| {
        std::env::var(var)
            .ok()
            .and_then(|path| dtk_from_root(&PathBuf::from(path)))
            .filter(|(found, _)| (found.0, found.1) == version)
            .map(|(_, root)| root)
    })
}

fn version_from_env() -> Option<((u32, u32, u32), Option<PathBuf>)> {
    for var in ["HIPRC_ROCM_VERSION", "HIP_VERSION", "ROCM_VERSION"] {
        if let Ok(value) = std::env::var(var) {
            if let Some(version) = parse_version(&value) {
                return Some((version, root_from_env(AbiFamily::Rocm)));
            }
            panic!("hiprc: unable to parse ${var}={value} as a ROCm version");
        }
    }
    None
}

fn version_from_hipconfig() -> Option<((u32, u32, u32), PathBuf)> {
    let root = Command::new("hipconfig")
        .arg("--path")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()))
        .filter(|root| !root.as_os_str().is_empty());
    if root
        .as_deref()
        .is_some_and(|root| dtk_from_root(root).is_some())
    {
        return None;
    }

    // Prefer the ROCm release recorded by the installation root. Since ROCm 10,
    // `hipconfig --version` reports the HIP runtime version (7.x), which is not
    // a ROCm release and must not be fed to the ABI-node table.
    if let Some(found) = root.as_deref().and_then(install_version) {
        return Some(found);
    }

    let output = Command::new("hipconfig").arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let version = parse_version(&text)?;
    Some((version, root.unwrap_or_default()))
}

/// Returns the DTK toolkit root and release version for a path under a
/// `dtk-<version>` directory, or from the toolkit's version markers.
fn dtk_from_root(path: &Path) -> Option<((u32, u32, u32), PathBuf)> {
    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    for ancestor in canonical.ancestors() {
        let Some(name) = ancestor.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if let Some(version) = name.strip_prefix("dtk-").and_then(parse_version) {
            return Some((version, ancestor.to_path_buf()));
        }
    }
    // `.info/rocm_version` and `.info/version-dev` also appear in ROCm
    // installations, so only consult them when the path itself looks like
    // DTK. `.dtk_version` is unambiguous.
    let has_dtk_marker = canonical.join(".dtk_version").is_file();
    let path_looks_dtk = canonical.ancestors().any(|ancestor| {
        ancestor
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.to_ascii_lowercase().contains("dtk"))
    });
    for rel in [".dtk_version", ".info/rocm_version", ".info/version-dev"] {
        if rel != ".dtk_version" && !has_dtk_marker && !path_looks_dtk {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(canonical.join(rel)) else {
            continue;
        };
        let text = text.trim().trim_start_matches("DTK-");
        if let Some(version) = text.split('-').next().and_then(parse_version) {
            return Some((version, canonical));
        }
    }
    None
}

/// Parses a DTK version from dotted (`26.04.1`) or feature-code (`26040`)
/// spellings.
fn parse_dtk_version(text: &str) -> Option<(u32, u32, u32)> {
    let text = text.trim().trim_start_matches("dtk-");
    if let Some(version) = parse_version(text) {
        return Some(version);
    }
    let code: u32 = text.parse().ok()?;
    (code >= 10_000).then_some((code / 1000, (code % 1000) / 10, code % 10))
}

/// Returns a detected DTK root only when it matches the requested release.
fn dtk_root_for_version(
    version: (u32, u32, u32),
    detected: Option<((u32, u32, u32), PathBuf)>,
) -> Option<PathBuf> {
    detected
        .filter(|(found, _)| (found.0, found.1) == (version.0, version.1))
        .map(|(_, root)| root)
}

/// Resolves DTK from `HIPRC_DTK_VERSION` / `HIPRC_DTK_ROOT`.
fn version_from_dtk_env() -> Option<((u32, u32, u32), Option<PathBuf>)> {
    if let Ok(value) = std::env::var("HIPRC_DTK_VERSION") {
        let version = parse_dtk_version(&value)
            .unwrap_or_else(|| panic!("hiprc: unable to parse $HIPRC_DTK_VERSION={value}"));
        let root = std::env::var("HIPRC_DTK_ROOT")
            .ok()
            .map(PathBuf::from)
            .or_else(|| dtk_root_for_version(version, detect_dtk_installation()));
        return Some((version, root));
    }
    let root = std::env::var("HIPRC_DTK_ROOT").ok().map(PathBuf::from)?;
    let (version, root) = dtk_from_root(&root).unwrap_or_else(|| {
        panic!(
            "hiprc: cannot determine the DTK version from $HIPRC_DTK_ROOT={}; set HIPRC_DTK_VERSION",
            root.display()
        )
    });
    Some((version, Some(root)))
}

/// Detects a DTK toolkit from the active HIP path, before ROCm version
/// parsing mistakes DTK's ROCm-compatible metadata for a ROCm release.
fn dtk_from_hip_path() -> Option<((u32, u32, u32), PathBuf)> {
    for var in ["HIPRC_DTK_ROOT", "HIPRC_ROCM_ROOT", "HIP_PATH", "ROCM_PATH"] {
        if let Ok(value) = std::env::var(var)
            && let Some(found) = dtk_from_root(&PathBuf::from(value))
        {
            return Some(found);
        }
    }
    let output = Command::new("hipconfig").arg("--path").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let path = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    dtk_from_root(&path)
}

/// Scans `/opt` for a DTK installation, newest first.
fn detect_dtk_installation() -> Option<((u32, u32, u32), PathBuf)> {
    let mut candidates: Vec<((u32, u32, u32), PathBuf)> = Vec::new();
    if let Some(found) = dtk_from_root(Path::new("/opt/dtk")) {
        candidates.push(found);
    }
    if let Ok(entries) = std::fs::read_dir("/opt") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if name.starts_with("dtk-")
                && let Some(found) = dtk_from_root(&entry.path())
            {
                candidates.push(found);
            }
        }
    }
    candidates.into_iter().max_by_key(|(version, _)| *version)
}

fn version_from_root(root: &Path) -> Option<(u32, u32, u32)> {
    for rel in [".info/version", "share/rocm-core/rocm_version"] {
        if let Ok(text) = std::fs::read_to_string(root.join(rel))
            && let Some(version) = parse_version(&text)
        {
            return Some(version);
        }
    }
    // TheRock layout: /opt/rocm/core-<major>[/<minor>]
    if let Ok(entries) = std::fs::read_dir(root) {
        let mut found: Option<(u32, u32, u32)> = None;
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if let Some(stripped) = name.strip_prefix("core-")
                && let Some(version) = parse_version(stripped)
                && found.is_none_or(|prev| version > prev)
            {
                found = Some(version);
            }
        }
        if found.is_some() {
            return found;
        }
    }
    None
}

/// Resolves an installation root to its ROCm release and concrete directory.
///
/// TheRock publishes `/opt/rocm/core-<major>[.<minor>]` directories; the
/// version is read from the child when present, otherwise from the root.
fn install_version(root: &Path) -> Option<((u32, u32, u32), PathBuf)> {
    let version = version_from_root(root)?;
    if root != Path::new("/opt/rocm") {
        return Some((version, root.to_path_buf()));
    }
    let mut best: Option<((u32, u32, u32), PathBuf)> = None;
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let is_dir = entry.path().is_dir();
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if is_dir
                && name.starts_with("core-")
                && let Some(child_version) = version_from_root(&entry.path())
                && best.as_ref().is_none_or(|(bv, _)| child_version > *bv)
            {
                best = Some((child_version, entry.path()));
            }
        }
    }
    Some(best.unwrap_or_else(|| (version, root.to_path_buf())))
}

/// Scan standard installation locations for the newest ROCm installation.
fn detect_installation() -> Option<((u32, u32, u32), PathBuf)> {
    for var in ["HIPRC_ROCM_ROOT", "HIP_PATH", "ROCM_PATH"] {
        if let Ok(root) = std::env::var(var)
            && let Some(found) = install_version(&PathBuf::from(root))
        {
            return Some(found);
        }
    }

    let mut candidates: Vec<((u32, u32, u32), PathBuf)> = Vec::new();
    let mut roots: Vec<PathBuf> = vec![PathBuf::from("/opt/rocm")];
    if let Ok(entries) = std::fs::read_dir("/opt") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.starts_with("rocm-") || name.starts_with("rocm.") {
                roots.push(entry.path());
            }
        }
    }
    for root in roots {
        if let Some(found) = install_version(&root) {
            candidates.push(found);
        }
    }
    candidates.into_iter().max_by_key(|(version, _)| *version)
}

fn main() {
    require_linking_mode();

    let enabled_nodes: Vec<&AbiNode> = ROCM_NODES
        .iter()
        .chain(DTK_NODES.iter())
        .filter(|node| node_enabled(node))
        .collect();
    if enabled_nodes.len() > 1 {
        let names = enabled_nodes
            .iter()
            .map(|node| node.feature)
            .collect::<Vec<_>>()
            .join(", ");
        panic!(
            "hiprc: enable exactly one ABI feature across `rocm-*` and `dtk-*`; got {names}. \
             Use the feature for the desired toolkit only."
        );
    }

    if cfg!(feature = "fallback-dynamic-loading")
        && !cfg!(any(
            feature = "dynamic-loading",
            feature = "dynamic-linking"
        ))
    {
        println!("cargo:rustc-cfg=feature=\"dynamic-loading\"");
    }

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=releases.rs");
    for var in [
        "HIPRC_ROCM_VERSION",
        "HIPRC_ROCM_ROOT",
        "HIPRC_ROCM_LIB_PATH",
        "HIPRC_DTK_VERSION",
        "HIPRC_DTK_ROOT",
        "HIP_PATH",
        "ROCM_PATH",
        "HIP_VERSION",
        "ROCM_VERSION",
    ] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    println!("cargo:rustc-check-cfg=cfg(hiprc_family, values(\"rocm\", \"dtk\"))");
    println!("cargo:rustc-check-cfg=cfg(docsrs)");

    // Resolve the ABI node: an explicit feature is authoritative because it
    // also selects the generated cfg gates; otherwise a DTK hint, then the
    // detected ROCm installation, then an installed DTK.
    let explicit_node = enabled_nodes.first().copied();
    let (node, detected, detected_root) = if let Some(node) = explicit_node {
        // Never accept a ROCm root for an explicit DTK build: the sonames
        // overlap, and linking the wrong toolkit would be silent.
        let root = match node.family {
            AbiFamily::Dtk => dtk_root_from_env(node.version),
            AbiFamily::Rocm => root_from_env(AbiFamily::Rocm),
        };
        (node, None, root)
    } else if let Some((version, root)) = version_from_dtk_env() {
        (dtk_node(version), Some(version), root)
    } else if let Some((version, root)) = dtk_from_hip_path() {
        (dtk_node(version), Some(version), Some(root))
    } else if let Some((version, root)) = version_from_env() {
        (rocm_node(version), Some(version), root)
    } else if let Some((version, root)) = version_from_hipconfig().or_else(detect_installation) {
        (rocm_node(version), Some(version), Some(root))
    } else if let Some((version, root)) = detect_dtk_installation() {
        (dtk_node(version), Some(version), Some(root))
    } else {
        // Compilation does not require an installation: generated bindings
        // already encode the newest ABI. Dynamic linking still needs the
        // libraries at link time, but the default dynamic-loading mode
        // resolves them at runtime.
        let node = ROCM_NODES.last().expect("at least one ABI node");
        println!(
            "cargo:warning=hiprc: no ROCm or DTK installation found; selecting {} \
             (set HIPRC_ROCM_VERSION or HIPRC_DTK_VERSION to override)",
            node.feature
        );
        (node, None, None)
    };

    println!("cargo:rustc-cfg=feature=\"{}\"", node.feature);
    println!("cargo:rustc-cfg=hiprc_family=\"{}\"", node.family.label());
    println!("cargo:rustc-env=HIPRC_ABI_NODE={}", node.feature);
    println!("cargo:rustc-env=HIPRC_ABI_FAMILY={}", node.family.label());

    check_modules(node);

    println!(
        "cargo:rustc-env=HIPRC_ABI_MAX_HIP_NODE={}.{}",
        node.max_hip_node.0, node.max_hip_node.1
    );
    if let Some((major, minor, patch)) = detected {
        println!("cargo:rustc-env=HIPRC_DETECTED_VERSION={major}.{minor}.{patch}");
    }
    // Even when the ABI node comes from an explicit feature, locate an
    // installation so runtime library lookup and dynamic linking can use it.
    let runtime_root = detected_root.clone().or_else(|| match node.family {
        AbiFamily::Rocm => version_from_hipconfig()
            .map(|(_, root)| root)
            .or_else(|| detect_installation().map(|(_, root)| root)),
        AbiFamily::Dtk => dtk_root_from_env(node.version).or_else(|| {
            dtk_root_for_version(
                (node.version.0, node.version.1, 0),
                detect_dtk_installation(),
            )
        }),
    });
    if let Some(root) = &runtime_root {
        println!("cargo:rustc-env=HIPRC_DETECTED_ROOT={}", root.display());
        for sub in ["lib", "lib64"] {
            let dir = root.join(sub);
            if dir.is_dir() {
                println!("cargo:rustc-env=HIPRC_BUILD_LIB_DIR={}", dir.display());
                break;
            }
        }
    }

    if cfg!(feature = "dynamic-linking") {
        dynamic_linking(detected, runtime_root.as_deref(), node.family);
    }
}

fn rocm_node(version: (u32, u32, u32)) -> &'static AbiNode {
    node_for_version(AbiFamily::Rocm, version.0, version.1).unwrap_or_else(|| {
        panic!(
            "hiprc: ROCm {}.{} is below the supported floor (6.4)",
            version.0, version.1
        )
    })
}

fn dtk_node(version: (u32, u32, u32)) -> &'static AbiNode {
    node_for_version(AbiFamily::Dtk, version.0, version.1).unwrap_or_else(|| {
        let supported = DTK_NODES
            .iter()
            .map(|node| node.feature)
            .collect::<Vec<_>>()
            .join(", ");
        panic!(
            "hiprc: DTK {}.{} is not supported; supported nodes: {supported}",
            version.0, version.1
        )
    })
}

const ALL_MODULES: &[&str] = &[
    "hip",
    "hiprtc",
    "hipblas",
    "hipblaslt",
    "hipfft",
    "hiprand",
    "hiptensor",
    "hipsolver",
    "hipsparse",
    "hipsparselt",
    "rocblas",
    "rocsolver",
    "miopen",
    "rccl",
    "hipfile",
    "rocprofiler",
    "roctx",
];

/// Modules whose headers DTK does not ship at all.
const DTK_ABSENT_MODULES: &[&str] = &["hiptensor", "hipfile", "hipsparselt", "rocprofiler"];

// Each arm consults a different feature, so this cannot be a `matches!`.
#[allow(clippy::match_like_matches_macro)]
fn module_enabled(name: &str) -> bool {
    match name {
        "hip" => cfg!(feature = "hip"),
        "hiprtc" => cfg!(feature = "hiprtc"),
        "hipblas" => cfg!(feature = "hipblas"),
        "hipblaslt" => cfg!(feature = "hipblaslt"),
        "hipfft" => cfg!(feature = "hipfft"),
        "hiprand" => cfg!(feature = "hiprand"),
        "hiptensor" => cfg!(feature = "hiptensor"),
        "hipsolver" => cfg!(feature = "hipsolver"),
        "hipsparse" => cfg!(feature = "hipsparse"),
        "hipsparselt" => cfg!(feature = "hipsparselt"),
        "rocblas" => cfg!(feature = "rocblas"),
        "rocsolver" => cfg!(feature = "rocsolver"),
        "miopen" => cfg!(feature = "miopen"),
        "rccl" => cfg!(feature = "rccl"),
        "hipfile" => cfg!(feature = "hipfile"),
        "rocprofiler" => cfg!(feature = "rocprofiler"),
        "roctx" => cfg!(feature = "roctx"),
        _ => false,
    }
}

/// Whether the committed bindings for `module` carry `node`'s DTK feature.
fn module_has_dtk(module: &str, node: &AbiNode) -> bool {
    let path = Path::new("src").join(module).join("sys").join("mod.rs");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return false;
    };
    let marker = "pub const BINDINGS_DTK_VERSIONS: &str = \"";
    let Some(start) = text.find(marker).map(|offset| offset + marker.len()) else {
        return false;
    };
    let Some(end) = text[start..].find('"').map(|offset| offset + start) else {
        return false;
    };
    text[start..end].split(", ").any(|version| {
        parse_version(version).is_some_and(|version| {
            feature_for(AbiFamily::Dtk, version.0, version.1) == node.feature
        })
    })
}

/// Rejects module/ABI combinations the generated bindings cannot serve.
fn check_modules(node: &AbiNode) {
    let enabled: Vec<&str> = ALL_MODULES
        .iter()
        .copied()
        .filter(|module| module_enabled(module))
        .collect();
    if node.family == AbiFamily::Dtk {
        for module in &enabled {
            if DTK_ABSENT_MODULES.contains(module) {
                panic!(
                    "hiprc: DTK does not ship the `{module}` headers; disable that \
                     feature when using {}",
                    node.feature
                );
            }
            if !module_has_dtk(module, node) {
                panic!(
                    "hiprc: the committed `{module}` bindings have no {} support \
                     (DTK headers for that release are not in the snapshot manifest); \
                     enable a DTK node the module lists in BINDINGS_DTK_VERSIONS, \
                     or disable the `{module}` feature",
                    node.feature
                );
            }
        }
        return;
    }

    // hipTensor ships a C API from ROCm 7.2 (hipTensor 2.2.0) only; pairing
    // the feature with an older ABI node must fail at build time.
    if enabled.contains(&"hiptensor") && matches!(node.feature, "rocm-06040" | "rocm-07000") {
        panic!(
            "hiprc: the `hiptensor` feature requires rocm-07020 or newer \
             (hipTensor ships a C API from ROCm 7.2); selected node is {}",
            node.feature
        );
    }
    // hipFile ships from ROCm 7.14 only (Radeon channels).
    if enabled.contains(&"hipfile")
        && matches!(node.feature, "rocm-06040" | "rocm-07000" | "rocm-07020")
    {
        panic!(
            "hiprc: the `hipfile` feature requires rocm-07140 or newer \
             (hipFile ships from ROCm 7.14); selected node is {}",
            node.feature
        );
    }
    // rocprofiler-sdk headers and libraries ship from ROCm 7.14 only; the
    // module reuses hip/hipfile/rccl types, so it shares that floor.
    if enabled.contains(&"rocprofiler")
        && matches!(node.feature, "rocm-06040" | "rocm-07000" | "rocm-07020")
    {
        panic!(
            "hiprc: the `rocprofiler` feature requires rocm-07140 or newer \
             (rocprofiler-sdk ships from ROCm 7.14); selected node is {}",
            node.feature
        );
    }
}

fn require_linking_mode() {
    let any_module = cfg!(feature = "hip")
        || cfg!(feature = "hiprtc")
        || cfg!(feature = "hipblas")
        || cfg!(feature = "hipblaslt")
        || cfg!(feature = "hipfft")
        || cfg!(feature = "hiprand")
        || cfg!(feature = "hiptensor")
        || cfg!(feature = "hipsolver")
        || cfg!(feature = "hipsparse")
        || cfg!(feature = "hipsparselt")
        || cfg!(feature = "rocblas")
        || cfg!(feature = "rocsolver")
        || cfg!(feature = "miopen")
        || cfg!(feature = "rccl")
        || cfg!(feature = "hipfile")
        || cfg!(feature = "rocprofiler")
        || cfg!(feature = "roctx");
    if !any_module {
        return;
    }
    let modes = [
        cfg!(feature = "dynamic-loading"),
        cfg!(feature = "dynamic-linking"),
    ];
    let active = modes.iter().filter(|enabled| **enabled).count();
    if active == 0 && !cfg!(feature = "fallback-dynamic-loading") {
        panic!(
            "hiprc: none of `dynamic-loading`, `fallback-dynamic-loading`, \
             `dynamic-linking` is enabled"
        );
    }
    if active > 1 {
        panic!("hiprc: both `dynamic-loading` and `dynamic-linking` are enabled");
    }
}

fn link_search_roots(detected_root: Option<&Path>, family: AbiFamily) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(root) = detected_root {
        roots.push(root.to_path_buf());
    }
    let vars: &[&str] = match family {
        AbiFamily::Rocm => &["HIPRC_ROCM_ROOT", "HIP_PATH", "ROCM_PATH"],
        // HIP_PATH/ROCM_PATH may name a ROCm install; only accept DTK roots.
        AbiFamily::Dtk => &["HIP_PATH", "ROCM_PATH"],
    };
    if family == AbiFamily::Dtk
        && let Ok(root) = std::env::var("HIPRC_DTK_ROOT")
    {
        roots.push(PathBuf::from(root));
    }
    for var in vars {
        if let Ok(value) = std::env::var(var) {
            let path = PathBuf::from(value);
            match family {
                AbiFamily::Rocm => roots.push(path),
                AbiFamily::Dtk => {
                    if let Some((_, root)) = dtk_from_root(&path) {
                        roots.push(root);
                    }
                }
            }
        }
    }
    match family {
        AbiFamily::Rocm => roots.push(PathBuf::from("/opt/rocm")),
        // Never mix ROCm libraries into a DTK link: the sonames are shared.
        AbiFamily::Dtk => {
            if let Some((_, root)) = detect_dtk_installation() {
                roots.push(root);
            }
        }
    }
    roots
}

fn dynamic_linking(
    detected: Option<(u32, u32, u32)>,
    detected_root: Option<&Path>,
    family: AbiFamily,
) {
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let multiarch_sub = match target_arch.as_str() {
        "x86_64" => Some("lib/x86_64-linux-gnu"),
        "aarch64" => Some("lib/aarch64-linux-gnu"),
        _ => None,
    };
    let mut search = Vec::new();
    for root in link_search_roots(detected_root, family) {
        for sub in ["lib", "lib64"].into_iter().chain(multiarch_sub) {
            let path = root.join(sub);
            if path.is_dir() {
                search.push(path);
            }
        }
    }
    if family == AbiFamily::Rocm
        && let Some((major, minor, _)) = detected
    {
        // Versioned installs that are not under /opt/rocm.
        let root = PathBuf::from(format!("/opt/rocm-{major}.{minor}"));
        for sub in ["lib", "lib64"] {
            let path = root.join(sub);
            if path.is_dir() {
                search.push(path);
            }
        }
    }
    for path in &search {
        println!("cargo:rustc-link-search=native={}", path.display());
    }

    if cfg!(feature = "hip") {
        println!("cargo:rustc-link-lib=dylib=amdhip64");
    }
    if cfg!(feature = "hiprtc") {
        println!("cargo:rustc-link-lib=dylib=hiprtc");
    }
    if cfg!(feature = "hipblas") {
        println!("cargo:rustc-link-lib=dylib=hipblas");
    }
    if cfg!(feature = "hipblaslt") {
        println!("cargo:rustc-link-lib=dylib=hipblaslt");
    }
    if cfg!(feature = "hipfft") {
        println!("cargo:rustc-link-lib=dylib=hipfft");
    }
    if cfg!(feature = "hiprand") {
        println!("cargo:rustc-link-lib=dylib=hiprand");
    }
    if cfg!(feature = "hiptensor") {
        println!("cargo:rustc-link-lib=dylib=hiptensor");
    }
    if cfg!(feature = "roctx") {
        println!("cargo:rustc-link-lib=dylib=roctx64");
    }
    if cfg!(feature = "rccl") {
        println!("cargo:rustc-link-lib=dylib=rccl");
    }
    if cfg!(feature = "hipfile") {
        println!("cargo:rustc-link-lib=dylib=hipfile");
    }
    if cfg!(feature = "hipsparselt") {
        println!("cargo:rustc-link-lib=dylib=hipsparselt");
    }
    if cfg!(feature = "hipsolver") {
        println!("cargo:rustc-link-lib=dylib=hipsolver");
    }
    if cfg!(feature = "hipsparse") {
        println!("cargo:rustc-link-lib=dylib=hipsparse");
    }
    if cfg!(feature = "rocblas") {
        println!("cargo:rustc-link-lib=dylib=rocblas");
    }
    if cfg!(feature = "rocsolver") {
        println!("cargo:rustc-link-lib=dylib=rocsolver");
    }
    if cfg!(feature = "miopen") {
        println!("cargo:rustc-link-lib=dylib=MIOpen");
    }
    if cfg!(feature = "rocprofiler") {
        println!("cargo:rustc-link-lib=dylib=rocprofiler-sdk");
    }
}
