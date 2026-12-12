//! Safe HIP wrappers for ROCm and Hygon DTK, the AMD/Hygon counterpart to
//! `cudarc`.
//!
//! # Origins and related projects
//!
//! hiprc originated as an underlying GPU dependency for
//! [REST](https://gitee.com/restgroup/rest), a Rust-based electronic-structure
//! toolkit, and [RSTSR](https://github.com/RESTGroup/rstsr), an n-dimensional
//! tensor library for scientific computing. It now targets a separate layer:
//! HIP FFI bindings and safe wrappers for ROCm and Hygon DTK. The crate is
//! usable independently and does not depend on either project.
//!
//! # AI disclosure
//!
//! This crate is human-guided. Code generation and documentation are primarily
//! produced by AI coding agents; humans set the design, scope, review, and
//! release decisions.
//!
//! | library | dynamic load | dynamic link |
//! | --- | --- | --- |
//! | [HIP runtime](https://rocm.docs.amd.com/projects/HIP/en/latest/) | ✅ | ✅ |
//! | [hipRTC](https://rocm.docs.amd.com/projects/HIP/en/latest/user_guide/hip_rtc.html) | ✅ | ✅ |
//! | [hipBLAS](https://rocm.docs.amd.com/projects/hipBLAS/en/latest/) | ✅ | ✅ |
//! | [hipBLASLt](https://rocm.docs.amd.com/projects/hipBLASLt/en/latest/) | ✅ | ✅ |
//! | [hipFFT](https://rocm.docs.amd.com/projects/hipFFT/en/latest/) | ✅ | ✅ |
//! | [hipRAND](https://rocm.docs.amd.com/projects/hipRAND/en/latest/) | ✅ | ✅ |
//! | [hipTensor](https://rocm.docs.amd.com/projects/hipTensor/en/latest/) (ROCm 7.2+) | ✅ | ✅ |
//! | ROCTX annotations | ✅ | ✅ |
//! | [RCCL](https://rocm.docs.amd.com/projects/rccl/en/latest/) collectives | ✅ | ✅ |
//! | hipFile (ROCm 7.14+) | ✅ | ✅ |
//! | [hipSPARSELt](https://rocm.docs.amd.com/projects/hipSPARSELt/en/latest/) | ✅ | ✅ |
//! | [hipSOLVER](https://rocm.docs.amd.com/projects/hipSOLVER/en/latest/) | ✅ | ✅ |
//! | [hipSPARSE](https://rocm.docs.amd.com/projects/hipSPARSE/en/latest/) | ✅ | ✅ |
//! | [rocBLAS](https://rocm.docs.amd.com/projects/rocBLAS/en/latest/) | ✅ | ✅ |
//! | [rocSOLVER](https://rocm.docs.amd.com/projects/rocSOLVER/en/latest/) | ✅ | ✅ |
//! | [MIOpen](https://rocm.docs.amd.com/projects/MIOpen/en/latest/) | ✅ | ✅ |
//! | [rocprofiler-sdk](https://rocm.docs.amd.com/projects/rocprofiler-sdk/en/latest/) (7.14+) | ✅ | ✅ |
//!
//! ROCm versions supported: 6.4 and newer. Each `rocm-*` feature is the
//! arithmetic version code (`major * 1000 + minor * 10`, zero-padded to five
//! digits) of the ROCm release that introduced its HIP ELF ABI node:
//!
//! | feature | ROCm release | newest HIP ABI node |
//! | --- | --- | --- |
//! | `rocm-06040` | 6.4 | `hip_6.4` |
//! | `rocm-07000` | 7.0 | `hip_6.5` |
//! | `rocm-07020` | 7.2 | `hip_7.2` |
//! | `rocm-07140` | 7.14 | `hip_7.14` |
//! | `rocm-10000` | 10.0 | `hip_7.15` |
//! | `rocm-10010` | 10.1 | `hip_10.1` |
//! | `rocm-10020` | 10.2 | `hip_7.18` |
//!
//! ROCm 10.2 exports HIP-versioned nodes (`hip_7.16` through `hip_7.18`);
//! 10.1's `hip_10.1` was a one-off.
//!
//! DTK versions supported: 25.04, 26.04, and 26.10. Each `dtk-*` feature names
//! the DTK release and selects bindings generated from its packaged HIP:
//!
//! | feature | DTK release | packaged HIP | newest HIP ABI node |
//! | --- | --- | --- | --- |
//! | `dtk-25040` | 25.04.4 | 6.3.25521 | `hip_6.3` |
//! | `dtk-26040` | 26.04.1 | 6.3.26255 | `hip_6.3` |
//! | `dtk-26100` | 26.10 | 7.2.26365 | `hip_7.2` |
//!
//! DTK ships `hip`, `hiprtc`, `hipblas`, `hipblaslt`, `hipfft`, `hiprand`,
//! `hipsolver`, `hipsparse`, `rocblas`, `rocsolver`, `miopen`, `rccl`, and
//! `roctx`. hipTensor, hipFile, hipSPARSELt, and rocprofiler-sdk are not
//! available under any DTK node.
//!
//! If no ABI feature is enabled, build-time detection first checks DTK
//! (`HIPRC_DTK_VERSION`/`HIPRC_DTK_ROOT`, then a HIP path under a
//! `dtk-<version>` directory), then ROCm (`HIPRC_ROCM_VERSION`, then
//! `HIP_VERSION`, then `ROCM_VERSION`, then the installation's release file,
//! then `hipconfig --version`), then an installed `/opt/dtk-*`.
//! `HIPRC_ROCM_ROOT`/`HIPRC_DTK_ROOT`/`HIP_PATH`/`ROCM_PATH` select an
//! installation root. An explicit `rocm-*` or `dtk-*` feature takes
//! precedence over detection. An automatically detected DTK root (`/opt` or
//! `HIP_PATH`) is used only when its version matches the selected DTK node.
//!
//! # Configuring linking
//!
//! The default is dynamic loading: no toolkit libraries are needed at build
//! time, and symbols are resolved on first use. `-F dynamic-linking` links
//! against the libraries directly.
//!
//! # Getting started
//!
//! The core is [`hip::safe`], which exposes device-bound ownership types:
//!
//! 1. [`hip::HipContext`] is a handle to a device ordinal.
//! 2. [`hip::HipStream`] is how work is submitted.
//! 3. [`hip::HipSlice<T>`] is device memory owned by a stream.
//!
//! # Crate organization
//!
//! Modules are organized into up to three tiers:
//!
//! 1. `safe` — RAII wrappers over the result level, where implemented
//! 2. `result` — thin `Result` wrappers over `sys`
//! 3. `sys` — raw FFI bindings, with dynamic-loading adapters
//!
//! Not every module has a `safe` tier; the module table in `README.md` lists
//! the implemented scope.
//!
//! # cudarc-compatible names
//!
//! With the `import-as-cuda` feature, `hiprc::import_as_cuda` re-exports hiprc
//! under the names of cudarc 0.19.10: for example
//! `import_as_cuda::driver::safe::CudaContext` is `hip::HipContext`. A crate
//! written against cudarc adds one cfg-gated alias
//! (`use hiprc::import_as_cuda as cudarc;`) in each module that imports
//! `cudarc::…`, and keeps its existing `use` lines.
//!
//! It is not a drop-in replacement: the names are cudarc's, the types, values
//! and behavior are HIP's. Every difference is enumerated in
//! `docs/compat/cudarc-<version>.md` in the repository.
//!
//! **No API stability.** `import_as_cuda` follows the cudarc release named by
//! `import_as_cuda::CUDARC_VERSION` and promises no API stability across hiprc
//! releases, not even patch releases. The rest of this crate keeps normal
//! semver. Pin hiprc exactly if you use this module.
//!
//! # Acknowledgments
//!
//! hiprc significantly follows the design and spirit of
//! [cudarc](https://github.com/chelsea0x3b/cudarc), the CUDA counterpart.
//!
//! # Funding
//!
//! Supported by the National Natural Science Foundation of China (NSFC), grant
//! 22503020, and by the REST development team in the groups of Xin Xu (徐昕)
//! and Igor Ying Zhang (张颖). See
//! [FUNDING.md](https://github.com/RESTGroup/hiprc/blob/main/FUNDING.md).

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod types;

#[cfg(feature = "hip")]
pub mod hip;
#[cfg(feature = "hipblas")]
pub mod hipblas;
#[cfg(any(feature = "hipblas", feature = "hipblaslt"))]
pub mod hipblas_common;
#[cfg(feature = "hipblaslt")]
pub mod hipblaslt;
#[cfg(feature = "hipfft")]
pub mod hipfft;
#[cfg(feature = "hipfile")]
pub mod hipfile;
#[cfg(feature = "hiprand")]
pub mod hiprand;
#[cfg(feature = "hiprtc")]
pub mod hiprtc;
#[cfg(feature = "hipsolver")]
pub mod hipsolver;
#[cfg(feature = "hipsparse")]
pub mod hipsparse;
#[cfg(feature = "hipsparselt")]
pub mod hipsparselt;
#[cfg(feature = "hiptensor")]
pub mod hiptensor;
#[cfg(feature = "import-as-cuda")]
pub mod import_as_cuda;
#[cfg(feature = "miopen")]
pub mod miopen;
#[cfg(feature = "rccl")]
pub mod rccl;
#[cfg(feature = "rocblas")]
pub mod rocblas;
#[cfg(feature = "rocprofiler")]
pub mod rocprofiler;
#[cfg(feature = "rocsolver")]
pub mod rocsolver;
#[cfg(feature = "roctx")]
pub mod roctx;

/// The ABI-node feature this crate was compiled against, e.g. `rocm-07140`
/// or `dtk-26100`.
pub const ABI_NODE: &str = env!("HIPRC_ABI_NODE");

/// The toolkit family of [`ABI_NODE`]: `"rocm"` or `"dtk"`.
pub const ABI_FAMILY: &str = env!("HIPRC_ABI_FAMILY");

/// The newest HIP ELF symbol node available in the selected ABI node.
pub const ABI_MAX_HIP_NODE: &str = env!("HIPRC_ABI_MAX_HIP_NODE");

/// Toolkit version detected at build time, when one was detected.
pub const DETECTED_VERSION: Option<&str> = option_env!("HIPRC_DETECTED_VERSION");

/// Toolkit installation root detected at build time, when one was detected.
pub const DETECTED_ROOT: Option<&str> = option_env!("HIPRC_DETECTED_ROOT");

/// Builds the list of candidate library file names for a shared library.
///
/// The list contains an explicit override from `HIPRC_LIB_<NAME>` when set,
/// then build-time library directories, then the active family's
/// `HIPRC_ROCM_LIB_PATH` or `HIPRC_DTK_LIB_PATH` directories, then the bare
/// sonames. The first name that loads wins.
#[cfg(feature = "dynamic-loading")]
pub fn get_lib_name_candidates(
    lib_name: &str,
    sonames: &[&str],
) -> std::vec::Vec<std::string::String> {
    use std::path::PathBuf;

    let mut candidates: Vec<String> = Vec::new();

    let env_key = format!(
        "HIPRC_LIB_{}",
        lib_name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            })
            .collect::<String>()
    );
    if let Ok(path) = std::env::var(&env_key) {
        candidates.push(path);
    }

    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(dir) = option_env!("HIPRC_BUILD_LIB_DIR") {
        dirs.push(PathBuf::from(dir));
    }
    // Only consult the active family's path: ROCm and DTK share sonames, so
    // falling back to the other toolkit could load an ABI-incompatible library.
    let path_var = if cfg!(hiprc_family = "dtk") {
        "HIPRC_DTK_LIB_PATH"
    } else {
        "HIPRC_ROCM_LIB_PATH"
    };
    if let Ok(paths) = std::env::var(path_var) {
        dirs.extend(
            paths
                .split(':')
                .filter(|p| !p.is_empty())
                .map(PathBuf::from),
        );
    }
    for dir in dirs {
        for soname in sonames {
            let path = dir.join(soname);
            if path.exists() {
                candidates.push(path.to_string_lossy().into_owned());
            }
        }
    }

    for soname in sonames {
        candidates.push((*soname).to_string());
    }
    candidates
}

/// Panics with a diagnostic when no candidate library could be loaded.
#[cfg(feature = "dynamic-loading")]
pub(crate) fn panic_no_lib_found<S: std::fmt::Debug>(lib_name: &str, choices: &[S]) -> ! {
    panic!(
        "Unable to dynamically load the \"{lib_name}\" shared library - searched for library names: {choices:?}. \
         Ensure that `LD_LIBRARY_PATH` or `HIPRC_ROCM_LIB_PATH`/`HIPRC_DTK_LIB_PATH` points to the \
         installed libraries, or set `HIPRC_LIB_{}` to an explicit path.",
        lib_name.to_ascii_uppercase()
    );
}
