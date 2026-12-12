//! Thin `Result` wrappers over [`crate::hiprtc::sys`].

use crate::hiprtc::sys;
use std::ffi::{CStr, CString, c_char};
use std::sync::atomic::{AtomicU32, Ordering};

/// Result type for hipRTC calls.
pub type HipRtcResult<T> = Result<T, HipRtcError>;

/// Errors deferred from `Drop` implementations.
static ERROR_STATE: AtomicU32 = AtomicU32::new(0);

/// A hipRTC status code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HipRtcError(pub sys::hiprtcResult);

impl HipRtcError {
    /// Treats `HIPRTC_SUCCESS` as `Ok(())`.
    pub fn result(self) -> HipRtcResult<()> {
        if self.0 == sys::hiprtcResult::HIPRTC_SUCCESS {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// The raw status code.
    pub fn code(&self) -> sys::hiprtcResult {
        self.0
    }

    /// The runtime's description of this status.
    pub fn description(&self) -> String {
        let raw = unsafe { sys::hiprtcGetErrorString(self.0) };
        if raw.is_null() {
            return format!("{:?}", self.0);
        }
        unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .into_owned()
    }
}

impl std::fmt::Debug for HipRtcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HipRtcError({:?}: {})", self.0, self.description())
    }
}

impl std::fmt::Display for HipRtcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.description())
    }
}

impl std::error::Error for HipRtcError {}

impl sys::hiprtcResult {
    /// Treats `HIPRTC_SUCCESS` as `Ok(())`.
    pub fn result(self) -> HipRtcResult<()> {
        HipRtcError(self).result()
    }
}

/// Converts a raw status code into a result.
#[deprecated(note = "use the inherent `.result()` method on `hiprtcResult` or `HipRtcError`")]
pub trait HipRtcErrorCheck {
    fn result(self) -> HipRtcResult<()>;
}

#[allow(deprecated)]
impl HipRtcErrorCheck for sys::hiprtcResult {
    fn result(self) -> HipRtcResult<()> {
        HipRtcError(self).result()
    }
}

#[allow(deprecated)]
impl HipRtcErrorCheck for HipRtcError {
    fn result(self) -> HipRtcResult<()> {
        HipRtcError::result(self)
    }
}

/// Returns and clears errors deferred from `Drop`.
pub fn check_err() -> HipRtcResult<()> {
    let error = ERROR_STATE.swap(0, Ordering::Relaxed);
    if error == 0 {
        Ok(())
    } else {
        Err(HipRtcError(unsafe {
            std::mem::transmute::<u32, sys::hiprtcResult>(error)
        }))
    }
}

fn record_err(result: HipRtcResult<()>) {
    if let Err(error) = result {
        ERROR_STATE.store(error.0 as u32, Ordering::Relaxed);
    }
}

/// An owned hipRTC program.
#[derive(Debug)]
pub struct Program {
    program: sys::hiprtcProgram,
    // hipRTC does not promise to copy these buffers; keep them alive until
    // the program is destroyed.
    _src: CString,
    _name: CString,
    _header_data: Vec<CString>,
    _header_names: Vec<CString>,
}

impl Drop for Program {
    fn drop(&mut self) {
        if self.program.is_null() {
            return;
        }
        let mut program = std::mem::replace(&mut self.program, std::ptr::null_mut());
        record_err(unsafe { sys::hiprtcDestroyProgram(&mut program) }.result());
    }
}

impl Program {
    /// Creates a program from source and in-memory headers.
    pub fn create(src: &str, name: &str, headers: &[(String, String)]) -> HipRtcResult<Self> {
        let src = CString::new(src)
            .map_err(|_| HipRtcError(sys::hiprtcResult::HIPRTC_ERROR_INVALID_INPUT))?;
        let name = CString::new(name)
            .map_err(|_| HipRtcError(sys::hiprtcResult::HIPRTC_ERROR_INVALID_INPUT))?;
        let header_data: Vec<CString> = headers
            .iter()
            .map(|(_, content)| CString::new(content.as_str()))
            .collect::<Result<_, _>>()
            .map_err(|_| HipRtcError(sys::hiprtcResult::HIPRTC_ERROR_INVALID_INPUT))?;
        let header_names: Vec<CString> = headers
            .iter()
            .map(|(name, _)| CString::new(name.as_str()))
            .collect::<Result<_, _>>()
            .map_err(|_| HipRtcError(sys::hiprtcResult::HIPRTC_ERROR_INVALID_INPUT))?;
        let header_ptrs: Vec<*const c_char> = header_data.iter().map(|h| h.as_ptr()).collect();
        let name_ptrs: Vec<*const c_char> = header_names.iter().map(|n| n.as_ptr()).collect();

        let mut program = std::ptr::null_mut();
        unsafe {
            sys::hiprtcCreateProgram(
                &mut program,
                src.as_ptr(),
                name.as_ptr(),
                headers.len() as i32,
                header_ptrs.as_ptr(),
                name_ptrs.as_ptr(),
            )
        }
        .result()?;
        Ok(Self {
            program,
            _src: src,
            _name: name,
            _header_data: header_data,
            _header_names: header_names,
        })
    }

    /// The raw program handle.
    pub fn raw(&self) -> sys::hiprtcProgram {
        self.program
    }

    /// Compiles the program with the given options.
    pub fn compile(&self, options: &[String]) -> HipRtcResult<()> {
        let options: Vec<CString> = options
            .iter()
            .map(|option| CString::new(option.as_str()))
            .collect::<Result<_, _>>()
            .map_err(|_| HipRtcError(sys::hiprtcResult::HIPRTC_ERROR_INVALID_OPTION))?;
        let option_ptrs: Vec<*const c_char> =
            options.iter().map(|option| option.as_ptr()).collect();
        unsafe {
            sys::hiprtcCompileProgram(self.program, options.len() as i32, option_ptrs.as_ptr())
        }
        .result()
    }

    /// The compiler log.
    pub fn log(&self) -> HipRtcResult<String> {
        let mut size = 0;
        unsafe { sys::hiprtcGetProgramLogSize(self.program, &mut size) }.result()?;
        if size == 0 {
            return Ok(String::new());
        }
        // hiprtcGetProgramLog does not promise a trailing NUL byte.
        let mut buffer = vec![0u8; size];
        unsafe { sys::hiprtcGetProgramLog(self.program, buffer.as_mut_ptr().cast()) }.result()?;
        while buffer.last() == Some(&0) {
            buffer.pop();
        }
        Ok(String::from_utf8_lossy(&buffer).into_owned())
    }

    /// The compiled AMDGPU code object.
    pub fn code(&self) -> HipRtcResult<Vec<u8>> {
        let mut size = 0;
        unsafe { sys::hiprtcGetCodeSize(self.program, &mut size) }.result()?;
        let mut buffer = vec![0u8; size];
        unsafe { sys::hiprtcGetCode(self.program, buffer.as_mut_ptr().cast()) }.result()?;
        Ok(buffer)
    }

    /// The compiled bitcode.
    pub fn bitcode(&self) -> HipRtcResult<Vec<u8>> {
        let mut size = 0;
        unsafe { sys::hiprtcGetBitcodeSize(self.program, &mut size) }.result()?;
        let mut buffer = vec![0u8; size];
        unsafe { sys::hiprtcGetBitcode(self.program, buffer.as_mut_ptr().cast()) }.result()?;
        Ok(buffer)
    }

    /// Adds a name expression for later [`Program::lowered_name`] lookup.
    pub fn add_name_expression(&self, expression: &str) -> HipRtcResult<()> {
        let expression = CString::new(expression)
            .map_err(|_| HipRtcError(sys::hiprtcResult::HIPRTC_ERROR_NAME_EXPRESSION_NOT_VALID))?;
        unsafe { sys::hiprtcAddNameExpression(self.program, expression.as_ptr()) }.result()
    }

    /// Returns the lowered name of a previously added name expression.
    pub fn lowered_name(&self, expression: &str) -> HipRtcResult<String> {
        let expression = CString::new(expression)
            .map_err(|_| HipRtcError(sys::hiprtcResult::HIPRTC_ERROR_NAME_EXPRESSION_NOT_VALID))?;
        let mut lowered = std::ptr::null();
        unsafe { sys::hiprtcGetLoweredName(self.program, expression.as_ptr(), &mut lowered) }
            .result()?;
        if lowered.is_null() {
            return Ok(String::new());
        }
        Ok(unsafe { CStr::from_ptr(lowered) }
            .to_string_lossy()
            .into_owned())
    }
}

/// The hipRTC version.
pub fn version() -> HipRtcResult<(i32, i32)> {
    let mut major = 0;
    let mut minor = 0;
    unsafe { sys::hiprtcVersion(&mut major, &mut minor) }.result()?;
    Ok((major, minor))
}
