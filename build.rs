//! Build-time configuration for hiprc.
//!
//! Resolves the ROCm ABI node to compile against, selects the linking mode,
//! and records installation paths for runtime library lookup.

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
        _ => false,
    }
}

/// Map a ROCm release version to the ABI node it belongs to.
fn node_for_version(major: u32, minor: u32) -> Option<&'static AbiNode> {
    node_for_rocm(major, minor)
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

fn root_from_env() -> Option<PathBuf> {
    ["HIPRC_ROCM_ROOT", "HIP_PATH", "ROCM_PATH"]
        .iter()
        .find_map(|var| std::env::var(var).ok().map(PathBuf::from))
}

fn version_from_env() -> Option<((u32, u32, u32), Option<PathBuf>)> {
    for var in ["HIPRC_ROCM_VERSION", "HIP_VERSION", "ROCM_VERSION"] {
        if let Ok(value) = std::env::var(var) {
            if let Some(version) = parse_version(&value) {
                return Some((version, root_from_env()));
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

    let enabled_nodes: Vec<_> = ABI_NODES.iter().filter(|node| node_enabled(node)).collect();
    if enabled_nodes.len() > 1 {
        let names = enabled_nodes
            .iter()
            .map(|node| node.feature)
            .collect::<Vec<_>>()
            .join(", ");
        panic!(
            "hiprc: enable exactly one `rocm-*` ABI feature; got {names}. \
             Use the feature for the desired ABI node only."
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
        "HIP_PATH",
        "ROCM_PATH",
        "HIP_VERSION",
        "ROCM_VERSION",
    ] {
        println!("cargo:rerun-if-env-changed={var}");
    }

    // Resolve the ABI node: an explicit feature is authoritative because it
    // also selects the generated cfg gates; otherwise env, then detection.
    let explicit_node = ABI_NODES.iter().rev().find(|n| node_enabled(n));
    let env_version = if explicit_node.is_none() {
        version_from_env()
    } else {
        None
    };
    let (node, detected, detected_root) = if let Some(node) = explicit_node {
        (node, None, root_from_env())
    } else if let Some((version, root)) = env_version {
        let node = node_for_version(version.0, version.1).unwrap_or_else(|| {
            panic!(
                "hiprc: ROCm {}.{} is below the supported floor (6.4)",
                version.0, version.1
            )
        });
        (node, Some(version), root)
    } else if let Some((version, root)) = version_from_hipconfig().or_else(detect_installation) {
        let node = node_for_version(version.0, version.1).unwrap_or_else(|| {
            panic!(
                "hiprc: ROCm {}.{} is below the supported floor (6.4)",
                version.0, version.1
            )
        });
        (node, Some(version), Some(root))
    } else {
        // Compilation does not require a ROCm installation: generated
        // bindings already encode the newest ABI. Dynamic linking still
        // needs the libraries at link time, but the default dynamic-loading
        // mode resolves them at runtime.
        let node = ABI_NODES.last().expect("at least one ABI node");
        println!(
            "cargo:warning=hiprc: no ROCm installation found; selecting {} \
             (set HIPRC_ROCM_VERSION to override)",
            node.feature
        );
        (node, None, None)
    };

    println!("cargo:rustc-cfg=feature=\"{}\"", node.feature);
    println!("cargo:rustc-env=HIPRC_ABI_NODE={}", node.feature);

    // hipTensor ships a C API from ROCm 7.2 (hipTensor 2.2.0) only; pairing
    // the feature with an older ABI node must fail at build time.
    if cfg!(feature = "hiptensor") && matches!(node.feature, "rocm-06040" | "rocm-07000") {
        panic!(
            "hiprc: the `hiptensor` feature requires rocm-07020 or newer \
             (hipTensor ships a C API from ROCm 7.2); selected node is {}",
            node.feature
        );
    }
    // hipFile ships from ROCm 7.14 only (Radeon channels).
    if cfg!(feature = "hipfile")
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
    if cfg!(feature = "rocprofiler")
        && matches!(node.feature, "rocm-06040" | "rocm-07000" | "rocm-07020")
    {
        panic!(
            "hiprc: the `rocprofiler` feature requires rocm-07140 or newer \
             (rocprofiler-sdk ships from ROCm 7.14); selected node is {}",
            node.feature
        );
    }

    println!(
        "cargo:rustc-env=HIPRC_ABI_MAX_HIP_NODE={}.{}",
        node.max_hip_node.0, node.max_hip_node.1
    );
    if let Some((major, minor, patch)) = detected {
        println!("cargo:rustc-env=HIPRC_DETECTED_VERSION={major}.{minor}.{patch}");
    }
    // Even when the ABI node comes from an explicit feature, locate an
    // installation so runtime library lookup and dynamic linking can use it.
    let runtime_root = detected_root.clone().or_else(|| {
        version_from_hipconfig()
            .map(|(_, root)| root)
            .or_else(|| detect_installation().map(|(_, root)| root))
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
        dynamic_linking(detected, runtime_root.as_deref());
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

fn link_search_roots(detected_root: Option<&Path>) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(root) = detected_root {
        roots.push(root.to_path_buf());
    }
    for var in ["HIPRC_ROCM_ROOT", "HIP_PATH", "ROCM_PATH"] {
        if let Ok(value) = std::env::var(var) {
            roots.push(PathBuf::from(value));
        }
    }
    roots.push(PathBuf::from("/opt/rocm"));
    roots
}

fn dynamic_linking(detected: Option<(u32, u32, u32)>, detected_root: Option<&Path>) {
    let mut search = Vec::new();
    for root in link_search_roots(detected_root) {
        for sub in ["lib", "lib64", "lib/x86_64-linux-gnu"] {
            let path = root.join(sub);
            if path.is_dir() {
                search.push(path);
            }
        }
    }
    if let Some((major, minor, _)) = detected {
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
