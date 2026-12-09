//! Compile-time checks that pre-7.0 bindings use the 7.0+ FFI shape.

#[cfg(feature = "hip")]
#[test]
fn hip_uses_7_0_pointer_and_signedness_shape() {
    use core::ffi::c_uint;

    use hiprc::hip::sys;

    type MemcpyHtoD =
        unsafe fn(sys::hipDeviceptr_t, *const core::ffi::c_void, usize) -> sys::hipError_t;
    type MemcpyHtoDAsync = unsafe fn(
        sys::hipDeviceptr_t,
        *const core::ffi::c_void,
        usize,
        sys::hipStream_t,
    ) -> sys::hipError_t;
    type CtxGetApiVersion = unsafe fn(sys::hipCtx_t, *mut c_uint) -> sys::hipError_t;

    let _: MemcpyHtoD = sys::hipMemcpyHtoD;
    let _: MemcpyHtoDAsync = sys::hipMemcpyHtoDAsync;
    let _: CtxGetApiVersion = sys::hipCtxGetApiVersion;
}

#[cfg(feature = "hiprtc")]
#[test]
fn hiprtc_uses_7_0_const_pointer_shape() {
    use core::ffi::{c_char, c_int};

    use hiprc::hiprtc::sys;

    type CompileProgram =
        unsafe fn(sys::hiprtcProgram, c_int, *const *const c_char) -> sys::hiprtcResult;
    type CreateProgram = unsafe fn(
        *mut sys::hiprtcProgram,
        *const c_char,
        *const c_char,
        c_int,
        *const *const c_char,
        *const *const c_char,
    ) -> sys::hiprtcResult;

    let _: CompileProgram = sys::hiprtcCompileProgram;
    let _: CreateProgram = sys::hiprtcCreateProgram;
}

#[cfg(feature = "hipblaslt")]
#[test]
fn hipblaslt_fp8_scalars_use_7_0_field_name() {
    use hiprc::hipblaslt::sys;

    let _ = sys::hipblaslt_f8 { __x: 0 };
    let _ = sys::hipblaslt_f8_fnuz { __x: 0 };
    let _ = sys::hipblaslt_bf8 { __x: 0 };
    let _ = sys::hipblaslt_bf8_fnuz { __x: 0 };
}
