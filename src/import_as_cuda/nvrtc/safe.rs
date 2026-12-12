//! cudarc's `nvrtc::safe` adapters over `hiprtc`.
//!
//! [`Ptx`] aliases hiprc's [`CodeObject`](crate::hip::safe::CodeObject): HIP
//! compiles to HSACO code-object bytes rather than PTX text.

use super::result::{self, NvrtcError};
use super::sys;
use std::ffi::{CStr, CString};

/// Compiled kernel image or source, aliased to [`crate::hip::safe::CodeObject`].
pub use crate::hip::safe::CodeObject as Ptx;

#[cfg_attr(docsrs, doc(cfg(all(feature = "import-as-cuda", feature = "hiprtc"))))]
impl Ptx {
    /// Returns the source text; panics for binary HSACO code-object bytes.
    ///
    /// Note that [`compile_ptx`] and [`compile_ptx_with_opts`] always return
    /// binary HSACO bytes on HIP, so calling `to_src()` on their output panics.
    pub fn to_src(&self) -> String {
        match self {
            Ptx::Src(src) => src.clone(),
            Ptx::File(path) => {
                std::fs::read_to_string(path).expect("Unable to read source text from file.")
            }
            Ptx::Bytes(_) => panic!(
                "Cannot convert binary HSACO code-object bytes to string. Use as_bytes() for compiled HIP code objects, or from_src()/from_file() for source text."
            ),
        }
    }
}

/// cudarc-shaped compiler options forwarded to hipRTC.
///
/// Architecture names must use HIP spelling (`gfx1100`, `gfx1201`, …) rather
/// than `sm_XX`. When `arch` is `None` and `options` contains no
/// `--offload-arch`, the current HIP device's architecture is queried
/// automatically.
///
/// `ftz`, `fmad`, `use_fast_math`, `include_paths`, `options`, `arch`, and
/// `name` translate to hipRTC/Clang equivalents. `prec_sqrt`, `prec_div`, and
/// `maxrregcount` have no exact hipRTC flag and return
/// `HIPRTC_ERROR_INVALID_OPTION` when set; pass Clang options via `options`
/// instead.
#[derive(Debug, Clone, Default, Hash, PartialEq, Eq)]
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
    /// Program name passed to `hiprtcCreateProgram` (defaults to `"hiprc_kernel.cpp"`).
    pub name: Option<String>,
}

/// Failure returned by [`compile_ptx`] and [`compile_ptx_with_opts`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileError {
    CreationError(NvrtcError),
    CompileError {
        nvrtc: NvrtcError,
        options: Vec<String>,
        log: CString,
    },
    GetLogError(NvrtcError),
    GetPtxError(NvrtcError),
    DestroyError(NvrtcError),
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
            Self::GetLogError(e) => write!(f, "hiprtc log retrieval failed: {e}"),
            Self::GetPtxError(e) => write!(f, "hiprtc code extraction failed: {e}"),
            Self::DestroyError(e) => write!(f, "hiprtc program destruction failed: {e}"),
        }
    }
}

impl std::error::Error for CompileError {}

impl CompileOptions {
    fn build_flags(self) -> Result<(Vec<String>, Option<String>), CompileError> {
        let mut flags = Vec::new();
        let mut unsupported = Vec::new();

        if let Some(v) = self.ftz {
            flags.push(if v {
                "-fgpu-flush-denormals-to-zero".to_string()
            } else {
                "-fno-gpu-flush-denormals-to-zero".to_string()
            });
        }
        if self.prec_sqrt.is_some() {
            unsupported.push("prec_sqrt");
        }
        if self.prec_div.is_some() {
            unsupported.push("prec_div");
        }
        if let Some(v) = self.fmad {
            flags.push(if v {
                "-ffp-contract=fast".to_string()
            } else {
                "-ffp-contract=off".to_string()
            });
        }
        if self.use_fast_math == Some(true) {
            flags.push("-ffast-math".to_string());
        }
        if self.maxrregcount.is_some() {
            unsupported.push("maxrregcount");
        }
        if !unsupported.is_empty() {
            let msg = format!(
                "CompileOptions field(s) {} have no exact hipRTC equivalent; pass Clang flags via CompileOptions::options",
                unsupported.join(", ")
            );
            return Err(CompileError::CompileError {
                nvrtc: NvrtcError(sys::nvrtcResult::HIPRTC_ERROR_INVALID_OPTION),
                options: flags,
                log: CString::new(msg).unwrap_or_default(),
            });
        }

        flags.extend(self.include_paths.into_iter().map(|p| format!("-I{p}")));
        flags.extend(self.options);

        let has_arch_flag = flags
            .iter()
            .any(|o| o == "--offload-arch" || o.starts_with("--offload-arch="));
        if let Some(arch) = self.arch {
            flags.push(format!("--offload-arch={arch}"));
        } else if !has_arch_flag {
            let arch = detect_current_arch()?;
            flags.push(format!("--offload-arch={arch}"));
        }
        if !flags.iter().any(|o| o.starts_with("-std=")) {
            flags.push("-std=c++17".to_string());
        }
        if flags.iter().any(|o| o.as_bytes().contains(&0)) {
            return Err(CompileError::CompileError {
                nvrtc: NvrtcError(sys::nvrtcResult::HIPRTC_ERROR_INVALID_OPTION),
                options: flags,
                log: CString::new("compile option contains an interior NUL byte")
                    .unwrap_or_default(),
            });
        }
        Ok((flags, self.name))
    }
}

fn detect_current_arch() -> Result<String, CompileError> {
    let invalid_input = || NvrtcError(sys::nvrtcResult::HIPRTC_ERROR_INVALID_INPUT);
    let device = crate::hip::result::device::get()
        .map_err(|_| CompileError::CreationError(invalid_input()))?;
    let props = crate::hip::result::device::get_properties(device)
        .map_err(|_| CompileError::CreationError(invalid_input()))?;
    let name = unsafe { CStr::from_ptr(props.gcnArchName.as_ptr()) };
    let name = name.to_string_lossy();
    Ok(name.split(':').next().unwrap_or(&name).to_string())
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
    let (flags, name) = opts.build_flags()?;
    let src_c = CString::new(src.as_ref()).map_err(|_| {
        CompileError::CreationError(NvrtcError(sys::nvrtcResult::HIPRTC_ERROR_INVALID_INPUT))
    })?;
    let name_str = name.as_deref().unwrap_or("hiprc_kernel.cpp");
    let name_c = CString::new(name_str).map_err(|_| {
        CompileError::CreationError(NvrtcError(sys::nvrtcResult::HIPRTC_ERROR_INVALID_INPUT))
    })?;

    let prog =
        result::create_program(&src_c, Some(&name_c)).map_err(CompileError::CreationError)?;
    let compile_res = unsafe { result::compile_program(prog, &flags) };
    if let Err(nvrtc) = compile_res {
        let log_res = unsafe { result::get_program_log(prog) };
        let _ = unsafe { result::destroy_program(prog) };
        let log_raw = log_res.map_err(CompileError::GetLogError)?;
        let log_c = unsafe { CStr::from_ptr(log_raw.as_ptr()) }.to_owned();
        return Err(CompileError::CompileError {
            nvrtc,
            options: flags,
            log: log_c,
        });
    }

    let code_res = (|| -> Result<Vec<u8>, NvrtcError> {
        let mut size = 0usize;
        unsafe { sys::nvrtcGetPTXSize(prog, &mut size) }.result()?;
        let mut code = vec![0u8; size];
        if size > 0 {
            unsafe { sys::nvrtcGetPTX(prog, code.as_mut_ptr().cast()) }.result()?;
        }
        Ok(code)
    })();
    let destroy_res = unsafe { result::destroy_program(prog) };
    let code = code_res.map_err(CompileError::GetPtxError)?;
    destroy_res.map_err(CompileError::DestroyError)?;
    Ok(Ptx::Bytes(code))
}
