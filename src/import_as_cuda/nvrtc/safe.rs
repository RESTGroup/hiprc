//! cudarc's `nvrtc::safe` adapters over `hiprtc`.
//!
//! [`Ptx`] aliases hiprc's [`CodeObject`](crate::hip::safe::CodeObject): HIP
//! compiles to HSACO code-object bytes rather than PTX text.

use super::result::NvrtcError;
use std::ffi::CString;

/// Compiled kernel image or source, aliased to [`crate::hip::safe::CodeObject`].
pub use crate::hip::safe::CodeObject as Ptx;

impl Ptx {
    /// Creates a [`Ptx`] holding HIP C++ source text.
    pub fn from_src<S: Into<String>>(src: S) -> Self {
        Ptx::Src(src.into())
    }

    /// Creates a [`Ptx`] holding precompiled code-object bytes.
    pub fn from_binary(data: Vec<u8>) -> Self {
        Ptx::Bytes(data)
    }

    /// Creates a [`Ptx`] referencing a code-object or fat-binary file on disk.
    pub fn from_file<P: Into<std::path::PathBuf>>(path: P) -> Self {
        Ptx::File(path.into())
    }

    /// Returns the source text; panics for binary code-object bytes (matching cudarc on CUBIN).
    pub fn to_src(&self) -> String {
        match self {
            Ptx::Src(src) => src.clone(),
            Ptx::File(path) => {
                std::fs::read_to_string(path).expect("Unable to read ptx from file.")
            }
            Ptx::Bytes(_) => panic!(
                "Cannot convert binary CUBIN data to string. Use from_src() or from_file() for PTX data."
            ),
        }
    }

    /// Returns the compiled code-object bytes, if this holds a binary image.
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Ptx::Bytes(bytes) => Some(bytes),
            _ => None,
        }
    }
}

/// cudarc-shaped compiler options forwarded to hipRTC.
///
/// Architecture names must use HIP spelling (`gfx1100`, `gfx1201`, …) rather
/// than `sm_XX`. When `arch` is `None`, the current HIP device's architecture
/// is queried automatically.
#[derive(Debug, Clone, Default)]
pub struct CompileOptions {
    pub ftz: Option<bool>,
    pub prec_sqrt: Option<bool>,
    pub prec_div: Option<bool>,
    pub fmad: Option<bool>,
    pub options: Vec<String>,
    pub use_fast_math: Option<bool>,
    pub maxrregcount: Option<usize>,
    pub include_paths: Vec<String>,
    /// Target architecture in HIP spelling (`gfx942`, `gfx1201`, …).
    pub arch: Option<&'static str>,
    /// Accepted for source compatibility with cudarc.
    pub name: Option<String>,
}

/// Failure returned by [`compile_ptx`] and [`compile_ptx_with_opts`].
#[derive(Debug, Clone)]
pub enum CompileError {
    CreationError(NvrtcError),
    CompileError {
        nvrtc: NvrtcError,
        options: Vec<String>,
        log: CString,
    },
    GetPtxError(NvrtcError),
}

impl core::fmt::Display for CompileError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::CreationError(e) => write!(f, "hiprtc program creation failed: {e}"),
            Self::CompileError { nvrtc, log, .. } => {
                write!(
                    f,
                    "hiprtc compile failed ({nvrtc}): {}",
                    log.to_string_lossy()
                )
            }
            Self::GetPtxError(e) => write!(f, "hiprtc code extraction failed: {e}"),
        }
    }
}

impl std::error::Error for CompileError {}

impl CompileOptions {
    fn into_hiprtc(self) -> (crate::hiprtc::safe::CompileOptions, Vec<String>) {
        let mut flags = Vec::new();
        let push_bool = |out: &mut Vec<String>, name: &str, v: Option<bool>| {
            if let Some(v) = v {
                out.push(format!("--{name}={v}"));
            }
        };
        push_bool(&mut flags, "ftz", self.ftz);
        push_bool(&mut flags, "prec-sqrt", self.prec_sqrt);
        push_bool(&mut flags, "prec-div", self.prec_div);
        push_bool(&mut flags, "fmad", self.fmad);
        if let Some(n) = self.maxrregcount {
            flags.push(format!("--maxrregcount={n}"));
        }
        if self.use_fast_math == Some(true) {
            flags.push("-ffast-math".to_string());
        }
        flags.extend(self.include_paths.into_iter().map(|p| format!("-I{p}")));
        flags.extend(self.options);

        let mut hip_opts = crate::hiprtc::safe::CompileOptions::default();
        if let Some(arch) = self.arch {
            hip_opts = hip_opts.arch(crate::hiprtc::safe::GfxArch::new(arch));
        }
        for flag in &flags {
            hip_opts = hip_opts.option(flag.clone());
        }
        (hip_opts, flags)
    }
}

/// Compiles HIP C++ `src` into a code object using default options.
pub fn compile_ptx<S: AsRef<str>>(src: S) -> Result<Ptx, CompileError> {
    compile_ptx_with_opts(src, CompileOptions::default())
}

/// Compiles HIP C++ `src` into a code object with `opts`.
pub fn compile_ptx_with_opts<S: AsRef<str>>(
    src: S,
    opts: CompileOptions,
) -> Result<Ptx, CompileError> {
    let (hip_opts, flags) = opts.into_hiprtc();
    crate::hiprtc::safe::compile_with(hip_opts, src.as_ref()).map_err(|e| {
        CompileError::CompileError {
            nvrtc: e.error,
            options: flags,
            log: CString::new(e.log.replace('\0', "")).unwrap_or_default(),
        }
    })
}
