//! cudarc's `nvrtc::result` adapters over `hiprtc`.

use super::sys;
use core::ffi::{CStr, c_char, c_int};
use std::ffi::CString;

/// Error wrapper over `nvrtcResult` (`hiprtcResult`).
pub use crate::hiprtc::result::HipRtcError as NvrtcError;

/// Creates a hipRTC program from source `src` and optional `name`.
///
/// `src` and `name` must remain alive until the returned handle is destroyed
/// via [`destroy_program`], because hipRTC does not promise to copy them.
pub fn create_program(src: &CStr, name: Option<&CStr>) -> Result<sys::nvrtcProgram, NvrtcError> {
    let mut prog = core::mem::MaybeUninit::uninit();
    unsafe {
        sys::nvrtcCreateProgram(
            prog.as_mut_ptr(),
            src.as_ptr(),
            name.map_or(core::ptr::null(), CStr::as_ptr),
            0,
            core::ptr::null(),
            core::ptr::null(),
        )
    }
    .result()?;
    Ok(unsafe { prog.assume_init() })
}

/// Compiles `prog` with the given compiler options.
///
/// # Safety
///
/// `prog` must be a valid handle created by [`create_program`] and not yet
/// destroyed, and the `src`/`name` buffers passed to [`create_program`] must
/// still be alive.
///
/// # Panics
///
/// Panics if any option contains an interior NUL byte.
pub unsafe fn compile_program<O: Clone + Into<Vec<u8>>>(
    prog: sys::nvrtcProgram,
    options: &[O],
) -> Result<(), NvrtcError> {
    let owned: Vec<CString> = options
        .iter()
        .map(|o| CString::new(o.clone().into()).expect("nvrtc option contains a NUL byte"))
        .collect();
    let count = c_int::try_from(owned.len())
        .map_err(|_| NvrtcError(sys::nvrtcResult::HIPRTC_ERROR_INVALID_OPTION))?;
    let ptrs: Vec<*const c_char> = owned.iter().map(|o| o.as_ptr()).collect();
    let ptr = if ptrs.is_empty() {
        core::ptr::null()
    } else {
        ptrs.as_ptr()
    };
    unsafe { sys::nvrtcCompileProgram(prog, count, ptr) }.result()
}

/// Destroys a program handle created by [`create_program`].
///
/// # Safety
///
/// `prog` must be a valid handle not destroyed previously.
pub unsafe fn destroy_program(prog: sys::nvrtcProgram) -> Result<(), NvrtcError> {
    let mut prog = prog;
    unsafe { sys::nvrtcDestroyProgram(&mut prog) }.result()
}

/// Reads the compiler log associated with `prog` as a NUL-terminated buffer.
///
/// # Safety
///
/// `prog` must be a valid handle created by [`create_program`] and not yet destroyed.
pub unsafe fn get_program_log(prog: sys::nvrtcProgram) -> Result<Vec<c_char>, NvrtcError> {
    let mut size = 0usize;
    unsafe { sys::nvrtcGetProgramLogSize(prog, &mut size) }.result()?;
    if size == 0 {
        return Ok(vec![0 as c_char]);
    }
    // hiprtcGetProgramLog does not promise a trailing NUL byte; guarantee one
    // so callers passing `.as_ptr()` to `CStr::from_ptr` stay sound.
    let mut log = vec![0 as c_char; size + 1];
    unsafe { sys::nvrtcGetProgramLog(prog, log.as_mut_ptr()) }.result()?;
    if log[size - 1] == 0 {
        log.pop();
    }
    Ok(log)
}
