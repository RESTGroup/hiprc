//! Safe hipRTC compile helpers.
//!
//! The compiled artifact is an AMDGPU code object for one target
//! architecture. There is no forward-compatible JIT as with PTX, so the
//! target defaults to the current device's `gcnArchName`.

use crate::hip::result::HipError;
use crate::hip::safe::{CodeObject, HipContext};
use crate::hiprtc::result::{self, HipRtcError, HipRtcResult};
use std::fmt;
use std::str::FromStr;

/// A GPU target architecture, e.g. `gfx1201`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GfxArch(String);

impl GfxArch {
    /// Wraps an architecture name.
    pub fn new(arch: impl Into<String>) -> Self {
        Self(arch.into())
    }

    /// The architecture name.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the architecture as an `--offload-arch=` option.
    pub fn offload_option(&self) -> String {
        format!("--offload-arch={}", self.0)
    }
}

impl fmt::Display for GfxArch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for GfxArch {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}

/// Well-known architecture names.
pub mod arch {
    pub const GFX1030: &str = "gfx1030";
    pub const GFX1100: &str = "gfx1100";
    pub const GFX1101: &str = "gfx1101";
    pub const GFX1102: &str = "gfx1102";
    pub const GFX1150: &str = "gfx1150";
    pub const GFX1151: &str = "gfx1151";
    pub const GFX1200: &str = "gfx1200";
    pub const GFX1201: &str = "gfx1201";
    pub const GFX90A: &str = "gfx90a";
    pub const GFX942: &str = "gfx942";
    pub const GFX950: &str = "gfx950";
}

/// A compile failure, including the compiler log.
#[derive(Debug, Clone)]
pub struct CompileError {
    /// The hipRTC status.
    pub error: HipRtcError,
    /// The program log at the time of failure.
    pub log: String,
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.log.is_empty() {
            write!(f, "hipRTC compilation failed: {}", self.error)
        } else {
            write!(f, "hipRTC compilation failed: {}\n{}", self.error, self.log)
        }
    }
}

impl std::error::Error for CompileError {}

impl From<HipRtcError> for CompileError {
    fn from(error: HipRtcError) -> Self {
        Self {
            error,
            log: String::new(),
        }
    }
}

/// Reads the architecture of `ctx`'s device, stripping feature suffixes.
pub fn device_arch(ctx: &HipContext) -> Result<GfxArch, HipError> {
    let props = crate::hip::result::device::get_properties(ctx.ordinal() as i32)?;
    let name = unsafe { std::ffi::CStr::from_ptr(props.gcnArchName.as_ptr()) };
    let name = name.to_string_lossy();
    let base = name.split(':').next().unwrap_or(&name);
    Ok(GfxArch::new(base))
}

/// Options for one compilation.
#[derive(Debug, Clone, Default)]
pub struct CompileOptions {
    /// Target architecture; detected from the current device when `None`.
    pub arch: Option<GfxArch>,
    /// Extra compiler options.
    pub options: Vec<String>,
    /// In-memory headers as `(name, content)`.
    pub headers: Vec<(String, String)>,
}

impl CompileOptions {
    /// Sets the target architecture.
    pub fn arch(mut self, arch: GfxArch) -> Self {
        self.arch = Some(arch);
        self
    }

    /// Adds a compiler option.
    pub fn option(mut self, option: impl Into<String>) -> Self {
        self.options.push(option.into());
        self
    }

    /// Adds an in-memory header.
    pub fn header(mut self, name: impl Into<String>, content: impl Into<String>) -> Self {
        self.headers.push((name.into(), content.into()));
        self
    }
}

/// Compiles `src` for the device of `ctx`.
pub fn compile_for_device(
    ctx: &HipContext,
    src: &str,
    options: &[&str],
) -> Result<CodeObject, CompileError> {
    let arch = device_arch(ctx).map_err(|error| CompileError {
        error: HipRtcError(crate::hiprtc::sys::hiprtcResult::HIPRTC_ERROR_INVALID_INPUT),
        log: error.to_string(),
    })?;
    let mut options_owned: Vec<String> = options.iter().map(|s| s.to_string()).collect();
    options_owned.push(arch.offload_option());
    ensure_std_option(&mut options_owned);
    compile_with_options(src, &options_owned, &[])
}

/// Compiles `src` for the current device.
pub fn compile(src: &str) -> Result<CodeObject, CompileError> {
    let device = crate::hip::result::device::get().map_err(|error| CompileError {
        error: HipRtcError(crate::hiprtc::sys::hiprtcResult::HIPRTC_ERROR_INVALID_INPUT),
        log: error.to_string(),
    })?;
    let props =
        crate::hip::result::device::get_properties(device).map_err(|error| CompileError {
            error: HipRtcError(crate::hiprtc::sys::hiprtcResult::HIPRTC_ERROR_INVALID_INPUT),
            log: error.to_string(),
        })?;
    let name = unsafe { std::ffi::CStr::from_ptr(props.gcnArchName.as_ptr()) };
    let name = name.to_string_lossy();
    let arch = GfxArch::new(name.split(':').next().unwrap_or(&name));
    compile_with_options(src, &[arch.offload_option(), "-std=c++17".to_string()], &[])
}

/// Compiles with explicit options and in-memory headers.
pub fn compile_with_options(
    src: &str,
    options: &[String],
    headers: &[(String, String)],
) -> Result<CodeObject, CompileError> {
    let program = result::Program::create(src, "hiprc_kernel.cpp", headers)?;
    if let Err(error) = program.compile(options) {
        let log = program.log().unwrap_or_default();
        return Err(CompileError { error, log });
    }
    let code = program.code()?;
    Ok(CodeObject::Bytes(code))
}

/// Compiles using [`CompileOptions`].
pub fn compile_with(opts: CompileOptions, src: &str) -> Result<CodeObject, CompileError> {
    let arch = match opts.arch {
        Some(arch) => arch,
        None => {
            let device = crate::hip::result::device::get().map_err(|error| CompileError {
                error: HipRtcError(crate::hiprtc::sys::hiprtcResult::HIPRTC_ERROR_INVALID_INPUT),
                log: error.to_string(),
            })?;
            let props = crate::hip::result::device::get_properties(device).map_err(|error| {
                CompileError {
                    error: HipRtcError(
                        crate::hiprtc::sys::hiprtcResult::HIPRTC_ERROR_INVALID_INPUT,
                    ),
                    log: error.to_string(),
                }
            })?;
            let name = unsafe { std::ffi::CStr::from_ptr(props.gcnArchName.as_ptr()) };
            let name = name.to_string_lossy();
            GfxArch::new(name.split(':').next().unwrap_or(&name))
        }
    };
    let mut options = opts.options;
    options.push(arch.offload_option());
    ensure_std_option(&mut options);
    compile_with_options(src, &options, &opts.headers)
}

/// Adds an explicit C++ standard unless the caller chose one.
fn ensure_std_option(options: &mut Vec<String>) {
    if !options.iter().any(|option| option.starts_with("-std=")) {
        options.push("-std=c++17".to_string());
    }
}

/// The hipRTC version.
pub fn version() -> HipRtcResult<(i32, i32)> {
    result::version()
}
