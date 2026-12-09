//! Thin `Result` wrappers over [`crate::hipfft::sys`].
//!
//! The classic API from `hipfft.h` has a safe counterpart in
//! [`crate::hipfft::safe`]. The extended API from `hipfftXt.h` stops at this
//! level: descriptors, callbacks, and multi-device plans remain
//! caller-managed.
//!
//! Functions taking a plan handle or device pointers are `unsafe`; the
//! caller must uphold hipFFT's requirements for them.

#![allow(clippy::too_many_arguments)]

use crate::hip::result::HipError;
use crate::hip::sys as hip_sys;
use core::ffi::{c_int, c_longlong, c_void};
use core::mem::MaybeUninit;

use super::sys;

/// Result type for hipFFT calls.
pub type HipfftResult<T> = Result<T, HipfftError>;

/// A hipFFT status code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HipfftError(pub sys::hipfftResult);

impl HipfftError {
    /// Treats `HIPFFT_SUCCESS` as `Ok(())`.
    pub fn result(self) -> HipfftResult<()> {
        if self.0 == sys::hipfftResult::HIPFFT_SUCCESS {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// The raw status code.
    pub fn code(&self) -> sys::hipfftResult {
        self.0
    }

    /// A short description of this status.
    pub fn description(&self) -> &'static str {
        use sys::hipfftResult::*;
        match self.0 {
            HIPFFT_SUCCESS => "success",
            HIPFFT_INVALID_PLAN => "invalid plan",
            HIPFFT_ALLOC_FAILED => "allocation failed",
            HIPFFT_INVALID_TYPE => "invalid transform type",
            HIPFFT_INVALID_VALUE => "invalid value",
            HIPFFT_INTERNAL_ERROR => "internal error",
            HIPFFT_EXEC_FAILED => "execution failed",
            HIPFFT_SETUP_FAILED => "setup failed",
            HIPFFT_INVALID_SIZE => "invalid transform size",
            HIPFFT_UNALIGNED_DATA => "unaligned data",
            HIPFFT_INCOMPLETE_PARAMETER_LIST => "incomplete parameter list",
            HIPFFT_INVALID_DEVICE => "invalid device",
            HIPFFT_PARSE_ERROR => "parse error",
            HIPFFT_NO_WORKSPACE => "no workspace",
            HIPFFT_NOT_IMPLEMENTED => "not implemented",
            HIPFFT_NOT_SUPPORTED => "not supported",
        }
    }
}

impl std::fmt::Debug for HipfftError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HipfftError({:?}: {})", self.0, self.description())
    }
}

impl std::fmt::Display for HipfftError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.description())
    }
}

impl std::error::Error for HipfftError {}

impl From<sys::hipfftResult> for HipfftError {
    fn from(status: sys::hipfftResult) -> Self {
        Self(status)
    }
}

impl From<HipfftError> for HipError {
    fn from(error: HipfftError) -> Self {
        use hip_sys::hipError_t::*;
        use sys::hipfftResult::*;
        let status = match error.0 {
            HIPFFT_SUCCESS => hipSuccess,
            HIPFFT_INVALID_PLAN => hipErrorInvalidHandle,
            HIPFFT_ALLOC_FAILED | HIPFFT_NO_WORKSPACE => hipErrorOutOfMemory,
            HIPFFT_INVALID_TYPE
            | HIPFFT_INVALID_VALUE
            | HIPFFT_INVALID_SIZE
            | HIPFFT_UNALIGNED_DATA
            | HIPFFT_INCOMPLETE_PARAMETER_LIST
            | HIPFFT_PARSE_ERROR => hipErrorInvalidValue,
            HIPFFT_INTERNAL_ERROR => hipErrorUnknown,
            HIPFFT_EXEC_FAILED => hipErrorLaunchFailure,
            HIPFFT_SETUP_FAILED => hipErrorNotInitialized,
            HIPFFT_INVALID_DEVICE => hipErrorInvalidDevice,
            HIPFFT_NOT_IMPLEMENTED | HIPFFT_NOT_SUPPORTED => hipErrorNotSupported,
        };
        Self(status)
    }
}

/// Converts a raw status code into a result.
pub trait HipfftErrorCheck {
    fn result(self) -> HipfftResult<()>;
}

impl HipfftErrorCheck for sys::hipfftResult {
    fn result(self) -> HipfftResult<()> {
        HipfftError(self).result()
    }
}

impl HipfftErrorCheck for HipfftError {
    fn result(self) -> HipfftResult<()> {
        HipfftError::result(self)
    }
}

/// Creates an uninitialized plan.
pub fn create() -> HipfftResult<sys::hipfftHandle> {
    let mut plan = MaybeUninit::uninit();
    unsafe { sys::hipfftCreate(plan.as_mut_ptr()) }.result()?;
    Ok(unsafe { plan.assume_init() })
}

/// Destroys a plan.
///
/// # Safety
///
/// `plan` must be a valid plan and must not be used afterwards.
pub unsafe fn destroy(plan: sys::hipfftHandle) -> HipfftResult<()> {
    unsafe { sys::hipfftDestroy(plan) }.result()
}

/// Estimates the work size of a one-dimensional plan.
pub fn estimate_1d(nx: c_int, type_: sys::hipfftType, batch: c_int) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftEstimate1d(nx, type_, batch, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Estimates the work size of a two-dimensional plan.
pub fn estimate_2d(nx: c_int, ny: c_int, type_: sys::hipfftType) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftEstimate2d(nx, ny, type_, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Estimates the work size of a three-dimensional plan.
pub fn estimate_3d(nx: c_int, ny: c_int, nz: c_int, type_: sys::hipfftType) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftEstimate3d(nx, ny, nz, type_, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Estimates the work size of an advanced batched plan.
///
/// # Safety
///
/// `n`, `inembed`, and `onembed` must be readable arrays of at least `rank`
/// elements when non-null.
pub unsafe fn estimate_many(
    rank: c_int,
    n: *mut c_int,
    inembed: *mut c_int,
    istride: c_int,
    idist: c_int,
    onembed: *mut c_int,
    ostride: c_int,
    odist: c_int,
    type_: sys::hipfftType,
    batch: c_int,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe {
        sys::hipfftEstimateMany(
            rank,
            n,
            inembed,
            istride,
            idist,
            onembed,
            ostride,
            odist,
            type_,
            batch,
            work_size.as_mut_ptr(),
        )
    }
    .result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Executes a single-precision complex-to-complex transform.
///
/// # Safety
///
/// `plan` must be valid; `idata` and `odata` must be device allocations of
/// the size and layout the plan expects.
pub unsafe fn exec_c2c(
    plan: sys::hipfftHandle,
    idata: *mut sys::hipfftComplex,
    odata: *mut sys::hipfftComplex,
    direction: c_int,
) -> HipfftResult<()> {
    unsafe { sys::hipfftExecC2C(plan, idata, odata, direction) }.result()
}

/// Executes a single-precision complex-to-real transform.
///
/// # Safety
///
/// `plan` must be valid; `idata` and `odata` must be device allocations of
/// the size and layout the plan expects.
pub unsafe fn exec_c2r(
    plan: sys::hipfftHandle,
    idata: *mut sys::hipfftComplex,
    odata: *mut sys::hipfftReal,
) -> HipfftResult<()> {
    unsafe { sys::hipfftExecC2R(plan, idata, odata) }.result()
}

/// Executes a double-precision real-to-complex transform.
///
/// # Safety
///
/// `plan` must be valid; `idata` and `odata` must be device allocations of
/// the size and layout the plan expects.
pub unsafe fn exec_d2z(
    plan: sys::hipfftHandle,
    idata: *mut sys::hipfftDoubleReal,
    odata: *mut sys::hipfftDoubleComplex,
) -> HipfftResult<()> {
    unsafe { sys::hipfftExecD2Z(plan, idata, odata) }.result()
}

/// Executes a single-precision real-to-complex transform.
///
/// # Safety
///
/// `plan` must be valid; `idata` and `odata` must be device allocations of
/// the size and layout the plan expects.
pub unsafe fn exec_r2c(
    plan: sys::hipfftHandle,
    idata: *mut sys::hipfftReal,
    odata: *mut sys::hipfftComplex,
) -> HipfftResult<()> {
    unsafe { sys::hipfftExecR2C(plan, idata, odata) }.result()
}

/// Executes a double-precision complex-to-real transform.
///
/// # Safety
///
/// `plan` must be valid; `idata` and `odata` must be device allocations of
/// the size and layout the plan expects.
pub unsafe fn exec_z2d(
    plan: sys::hipfftHandle,
    idata: *mut sys::hipfftDoubleComplex,
    odata: *mut sys::hipfftDoubleReal,
) -> HipfftResult<()> {
    unsafe { sys::hipfftExecZ2D(plan, idata, odata) }.result()
}

/// Executes a double-precision complex-to-complex transform.
///
/// # Safety
///
/// `plan` must be valid; `idata` and `odata` must be device allocations of
/// the size and layout the plan expects.
pub unsafe fn exec_z2z(
    plan: sys::hipfftHandle,
    idata: *mut sys::hipfftDoubleComplex,
    odata: *mut sys::hipfftDoubleComplex,
    direction: c_int,
) -> HipfftResult<()> {
    unsafe { sys::hipfftExecZ2Z(plan, idata, odata, direction) }.result()
}

/// Sets an extra scale factor applied by the plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn ext_plan_scale_factor(plan: sys::hipfftHandle, scalefactor: f64) -> HipfftResult<()> {
    unsafe { sys::hipfftExtPlanScaleFactor(plan, scalefactor) }.result()
}

/// Returns a hipFFT library property.
pub fn get_property(type_: sys::hipfftLibraryPropertyType) -> HipfftResult<c_int> {
    let mut value = MaybeUninit::uninit();
    unsafe { sys::hipfftGetProperty(type_, value.as_mut_ptr()) }.result()?;
    Ok(unsafe { value.assume_init() })
}

/// Returns the work size of an existing plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn get_size(plan: sys::hipfftHandle) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftGetSize(plan, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Returns the work size of a one-dimensional plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn get_size_1d(
    plan: sys::hipfftHandle,
    nx: c_int,
    type_: sys::hipfftType,
    batch: c_int,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftGetSize1d(plan, nx, type_, batch, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Returns the work size of a two-dimensional plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn get_size_2d(
    plan: sys::hipfftHandle,
    nx: c_int,
    ny: c_int,
    type_: sys::hipfftType,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftGetSize2d(plan, nx, ny, type_, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Returns the work size of a three-dimensional plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn get_size_3d(
    plan: sys::hipfftHandle,
    nx: c_int,
    ny: c_int,
    nz: c_int,
    type_: sys::hipfftType,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftGetSize3d(plan, nx, ny, nz, type_, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Returns the work size of an advanced batched plan.
///
/// # Safety
///
/// `plan` must be valid; `n`, `inembed`, and `onembed` must be readable
/// arrays of at least `rank` elements when non-null.
pub unsafe fn get_size_many(
    plan: sys::hipfftHandle,
    rank: c_int,
    n: *mut c_int,
    inembed: *mut c_int,
    istride: c_int,
    idist: c_int,
    onembed: *mut c_int,
    ostride: c_int,
    odist: c_int,
    type_: sys::hipfftType,
    batch: c_int,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe {
        sys::hipfftGetSizeMany(
            plan,
            rank,
            n,
            inembed,
            istride,
            idist,
            onembed,
            ostride,
            odist,
            type_,
            batch,
            work_size.as_mut_ptr(),
        )
    }
    .result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Returns the work size of an advanced batched plan with 64-bit dimensions.
///
/// # Safety
///
/// `plan` must be valid; `n`, `inembed`, and `onembed` must be readable
/// arrays of at least `rank` elements when non-null.
pub unsafe fn get_size_many_64(
    plan: sys::hipfftHandle,
    rank: c_int,
    n: *mut c_longlong,
    inembed: *mut c_longlong,
    istride: c_longlong,
    idist: c_longlong,
    onembed: *mut c_longlong,
    ostride: c_longlong,
    odist: c_longlong,
    type_: sys::hipfftType,
    batch: c_longlong,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe {
        sys::hipfftGetSizeMany64(
            plan,
            rank,
            n,
            inembed,
            istride,
            idist,
            onembed,
            ostride,
            odist,
            type_,
            batch,
            work_size.as_mut_ptr(),
        )
    }
    .result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Returns the hipFFT version as an integer.
pub fn get_version() -> HipfftResult<c_int> {
    let mut version = MaybeUninit::uninit();
    unsafe { sys::hipfftGetVersion(version.as_mut_ptr()) }.result()?;
    Ok(unsafe { version.assume_init() })
}

/// Creates and initializes a one-dimensional plan.
pub fn plan_1d(nx: c_int, type_: sys::hipfftType, batch: c_int) -> HipfftResult<sys::hipfftHandle> {
    let mut plan = MaybeUninit::uninit();
    unsafe { sys::hipfftPlan1d(plan.as_mut_ptr(), nx, type_, batch) }.result()?;
    Ok(unsafe { plan.assume_init() })
}

/// Creates and initializes a two-dimensional plan.
pub fn plan_2d(nx: c_int, ny: c_int, type_: sys::hipfftType) -> HipfftResult<sys::hipfftHandle> {
    let mut plan = MaybeUninit::uninit();
    unsafe { sys::hipfftPlan2d(plan.as_mut_ptr(), nx, ny, type_) }.result()?;
    Ok(unsafe { plan.assume_init() })
}

/// Creates and initializes a three-dimensional plan.
pub fn plan_3d(
    nx: c_int,
    ny: c_int,
    nz: c_int,
    type_: sys::hipfftType,
) -> HipfftResult<sys::hipfftHandle> {
    let mut plan = MaybeUninit::uninit();
    unsafe { sys::hipfftPlan3d(plan.as_mut_ptr(), nx, ny, nz, type_) }.result()?;
    Ok(unsafe { plan.assume_init() })
}

/// Creates and initializes an advanced batched plan.
///
/// # Safety
///
/// `n`, `inembed`, and `onembed` must be readable arrays of at least `rank`
/// elements when non-null.
pub unsafe fn plan_many(
    rank: c_int,
    n: *mut c_int,
    inembed: *mut c_int,
    istride: c_int,
    idist: c_int,
    onembed: *mut c_int,
    ostride: c_int,
    odist: c_int,
    type_: sys::hipfftType,
    batch: c_int,
) -> HipfftResult<sys::hipfftHandle> {
    let mut plan = MaybeUninit::uninit();
    unsafe {
        sys::hipfftPlanMany(
            plan.as_mut_ptr(),
            rank,
            n,
            inembed,
            istride,
            idist,
            onembed,
            ostride,
            odist,
            type_,
            batch,
        )
    }
    .result()?;
    Ok(unsafe { plan.assume_init() })
}

/// Initializes a one-dimensional plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn make_plan_1d(
    plan: sys::hipfftHandle,
    nx: c_int,
    type_: sys::hipfftType,
    batch: c_int,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftMakePlan1d(plan, nx, type_, batch, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Initializes a two-dimensional plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn make_plan_2d(
    plan: sys::hipfftHandle,
    nx: c_int,
    ny: c_int,
    type_: sys::hipfftType,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftMakePlan2d(plan, nx, ny, type_, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Initializes a three-dimensional plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn make_plan_3d(
    plan: sys::hipfftHandle,
    nx: c_int,
    ny: c_int,
    nz: c_int,
    type_: sys::hipfftType,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe { sys::hipfftMakePlan3d(plan, nx, ny, nz, type_, work_size.as_mut_ptr()) }.result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Initializes an advanced batched plan.
///
/// # Safety
///
/// `plan` must be valid; `n`, `inembed`, and `onembed` must be readable
/// arrays of at least `rank` elements when non-null.
pub unsafe fn make_plan_many(
    plan: sys::hipfftHandle,
    rank: c_int,
    n: *mut c_int,
    inembed: *mut c_int,
    istride: c_int,
    idist: c_int,
    onembed: *mut c_int,
    ostride: c_int,
    odist: c_int,
    type_: sys::hipfftType,
    batch: c_int,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe {
        sys::hipfftMakePlanMany(
            plan,
            rank,
            n,
            inembed,
            istride,
            idist,
            onembed,
            ostride,
            odist,
            type_,
            batch,
            work_size.as_mut_ptr(),
        )
    }
    .result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Initializes an advanced batched plan with 64-bit dimensions.
///
/// # Safety
///
/// `plan` must be valid; `n`, `inembed`, and `onembed` must be readable
/// arrays of at least `rank` elements when non-null.
pub unsafe fn make_plan_many_64(
    plan: sys::hipfftHandle,
    rank: c_int,
    n: *mut c_longlong,
    inembed: *mut c_longlong,
    istride: c_longlong,
    idist: c_longlong,
    onembed: *mut c_longlong,
    ostride: c_longlong,
    odist: c_longlong,
    type_: sys::hipfftType,
    batch: c_longlong,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe {
        sys::hipfftMakePlanMany64(
            plan,
            rank,
            n,
            inembed,
            istride,
            idist,
            onembed,
            ostride,
            odist,
            type_,
            batch,
            work_size.as_mut_ptr(),
        )
    }
    .result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Enables or disables automatic work-area allocation.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn set_auto_allocation(
    plan: sys::hipfftHandle,
    auto_allocate: c_int,
) -> HipfftResult<()> {
    unsafe { sys::hipfftSetAutoAllocation(plan, auto_allocate) }.result()
}

/// Associates a HIP stream with a plan.
///
/// # Safety
///
/// `plan` must be valid and `stream` must be a valid HIP stream or null.
pub unsafe fn set_stream(plan: sys::hipfftHandle, stream: sys::hipStream_t) -> HipfftResult<()> {
    unsafe { sys::hipfftSetStream(plan, stream) }.result()
}

/// Sets the work area used when auto-allocation is disabled.
///
/// # Safety
///
/// `plan` must be valid and `work_area` must point to at least the plan's
/// work size in device memory.
pub unsafe fn set_work_area(plan: sys::hipfftHandle, work_area: *mut c_void) -> HipfftResult<()> {
    unsafe { sys::hipfftSetWorkArea(plan, work_area) }.result()
}

/// Clears a callback previously attached to a plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn xt_clear_callback(
    plan: sys::hipfftHandle,
    cbtype: sys::hipfftXtCallbackType,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtClearCallback(plan, cbtype) }.result()
}

/// Executes an extended plan on raw data pointers.
///
/// # Safety
///
/// `plan` must be valid; `input` and `output` must be device allocations
/// matching the plan's types and sizes.
pub unsafe fn xt_exec(
    plan: sys::hipfftHandle,
    input: *mut c_void,
    output: *mut c_void,
    direction: c_int,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtExec(plan, input, output, direction) }.result()
}

/// Executes an extended plan through data descriptors.
///
/// # Safety
///
/// `plan` and both descriptors must be valid, and the descriptor formats
/// must match the plan.
pub unsafe fn xt_exec_descriptor(
    plan: sys::hipfftHandle,
    input: *mut sys::hipLibXtDesc,
    output: *mut sys::hipLibXtDesc,
    direction: c_int,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtExecDescriptor(plan, input, output, direction) }.result()
}

/// Executes a single-precision complex-to-complex descriptor transform.
///
/// # Safety
///
/// `plan` and both descriptors must be valid and match the plan.
pub unsafe fn xt_exec_descriptor_c2c(
    plan: sys::hipfftHandle,
    input: *mut sys::hipLibXtDesc,
    output: *mut sys::hipLibXtDesc,
    direction: c_int,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtExecDescriptorC2C(plan, input, output, direction) }.result()
}

/// Executes a single-precision real-to-complex descriptor transform.
///
/// # Safety
///
/// `plan` and both descriptors must be valid and match the plan.
pub unsafe fn xt_exec_descriptor_r2c(
    plan: sys::hipfftHandle,
    input: *mut sys::hipLibXtDesc,
    output: *mut sys::hipLibXtDesc,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtExecDescriptorR2C(plan, input, output) }.result()
}

/// Executes a single-precision complex-to-real descriptor transform.
///
/// # Safety
///
/// `plan` and both descriptors must be valid and match the plan.
pub unsafe fn xt_exec_descriptor_c2r(
    plan: sys::hipfftHandle,
    input: *mut sys::hipLibXtDesc,
    output: *mut sys::hipLibXtDesc,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtExecDescriptorC2R(plan, input, output) }.result()
}

/// Executes a double-precision real-to-complex descriptor transform.
///
/// # Safety
///
/// `plan` and both descriptors must be valid and match the plan.
pub unsafe fn xt_exec_descriptor_d2z(
    plan: sys::hipfftHandle,
    input: *mut sys::hipLibXtDesc,
    output: *mut sys::hipLibXtDesc,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtExecDescriptorD2Z(plan, input, output) }.result()
}

/// Executes a double-precision complex-to-real descriptor transform.
///
/// # Safety
///
/// `plan` and both descriptors must be valid and match the plan.
pub unsafe fn xt_exec_descriptor_z2d(
    plan: sys::hipfftHandle,
    input: *mut sys::hipLibXtDesc,
    output: *mut sys::hipLibXtDesc,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtExecDescriptorZ2D(plan, input, output) }.result()
}

/// Executes a double-precision complex-to-complex descriptor transform.
///
/// # Safety
///
/// `plan` and both descriptors must be valid and match the plan.
pub unsafe fn xt_exec_descriptor_z2z(
    plan: sys::hipfftHandle,
    input: *mut sys::hipLibXtDesc,
    output: *mut sys::hipLibXtDesc,
    direction: c_int,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtExecDescriptorZ2Z(plan, input, output, direction) }.result()
}

/// Frees a descriptor allocated by [`xt_malloc`].
///
/// # Safety
///
/// `desc` must come from [`xt_malloc`] and must not be used afterwards.
pub unsafe fn xt_free(desc: *mut sys::hipLibXtDesc) -> HipfftResult<()> {
    unsafe { sys::hipfftXtFree(desc) }.result()
}

/// Returns the work size of an extended batched plan.
///
/// # Safety
///
/// `plan` must be valid; `n`, `inembed`, and `onembed` must be readable
/// arrays of at least `rank` elements when non-null.
pub unsafe fn xt_get_size_many(
    plan: sys::hipfftHandle,
    rank: c_int,
    n: *mut c_longlong,
    inembed: *mut c_longlong,
    istride: c_longlong,
    idist: c_longlong,
    input_type: sys::hipDataType,
    onembed: *mut c_longlong,
    ostride: c_longlong,
    odist: c_longlong,
    output_type: sys::hipDataType,
    batch: c_longlong,
    execution_type: sys::hipDataType,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe {
        sys::hipfftXtGetSizeMany(
            plan,
            rank,
            n,
            inembed,
            istride,
            idist,
            input_type,
            onembed,
            ostride,
            odist,
            output_type,
            batch,
            work_size.as_mut_ptr(),
            execution_type,
        )
    }
    .result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Initializes an extended batched plan.
///
/// # Safety
///
/// `plan` must be valid; `n`, `inembed`, and `onembed` must be readable
/// arrays of at least `rank` elements when non-null.
pub unsafe fn xt_make_plan_many(
    plan: sys::hipfftHandle,
    rank: c_int,
    n: *mut c_longlong,
    inembed: *mut c_longlong,
    istride: c_longlong,
    idist: c_longlong,
    input_type: sys::hipDataType,
    onembed: *mut c_longlong,
    ostride: c_longlong,
    odist: c_longlong,
    output_type: sys::hipDataType,
    batch: c_longlong,
    execution_type: sys::hipDataType,
) -> HipfftResult<usize> {
    let mut work_size = MaybeUninit::uninit();
    unsafe {
        sys::hipfftXtMakePlanMany(
            plan,
            rank,
            n,
            inembed,
            istride,
            idist,
            input_type,
            onembed,
            ostride,
            odist,
            output_type,
            batch,
            work_size.as_mut_ptr(),
            execution_type,
        )
    }
    .result()?;
    Ok(unsafe { work_size.assume_init() })
}

/// Allocates a multi-device data descriptor for a plan.
///
/// # Safety
///
/// `plan` must be valid and must have been configured by
/// [`sys::hipfftXtSetGPUs`] before its plan was initialized.
pub unsafe fn xt_malloc(
    plan: sys::hipfftHandle,
    format: sys::hipfftXtSubFormat,
) -> HipfftResult<*mut sys::hipLibXtDesc> {
    let mut desc = MaybeUninit::uninit();
    unsafe { sys::hipfftXtMalloc(plan, desc.as_mut_ptr(), format) }.result()?;
    Ok(unsafe { desc.assume_init() })
}

/// Copies between host memory and a multi-device descriptor.
///
/// # Safety
///
/// `plan` must be valid; `dest` and `src` must follow `type_`'s direction
/// and point to buffers matching the plan's data set.
pub unsafe fn xt_memcpy(
    plan: sys::hipfftHandle,
    dest: *mut c_void,
    src: *mut c_void,
    type_: sys::hipfftXtCopyType,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtMemcpy(plan, dest, src, type_) }.result()
}

/// Attaches a device callback to a plan.
///
/// # Safety
///
/// `plan` must be valid; `callbacks` and `callback_data` must remain valid
/// while the plan uses them.
pub unsafe fn xt_set_callback(
    plan: sys::hipfftHandle,
    callbacks: *mut *mut c_void,
    cbtype: sys::hipfftXtCallbackType,
    callback_data: *mut *mut c_void,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtSetCallback(plan, callbacks, cbtype, callback_data) }.result()
}

/// Sets the shared-memory size for a callback.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn xt_set_callback_shared_size(
    plan: sys::hipfftHandle,
    cbtype: sys::hipfftXtCallbackType,
    shared_size: usize,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtSetCallbackSharedSize(plan, cbtype, shared_size) }.result()
}

/// Selects the devices used by an extended plan.
///
/// # Safety
///
/// `plan` must be valid and `gpus` must be an array of at least `count`
/// device ordinals.
pub unsafe fn xt_set_gpus(
    plan: sys::hipfftHandle,
    count: c_int,
    gpus: *mut c_int,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtSetGPUs(plan, count, gpus) }.result()
}

/// Attaches a JIT-compiled callback to a plan.
///
/// # Safety
///
/// `plan` must be valid; `symbol_name` must be null-terminated; `bitcode_data`
/// must be readable for `bitcode_len_bytes`; `cbdata` must remain valid while
/// the plan uses it.
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub unsafe fn xt_set_jit_callback(
    plan: sys::hipfftHandle,
    symbol_name: *const core::ffi::c_char,
    bitcode_data: *const c_void,
    bitcode_len_bytes: usize,
    cbtype: sys::hipfftXtCallbackType,
    cbdata: *mut *mut c_void,
) -> HipfftResult<()> {
    unsafe {
        sys::hipfftXtSetJITCallback(
            plan,
            symbol_name,
            bitcode_data,
            bitcode_len_bytes,
            cbtype,
            cbdata,
        )
    }
    .result()
}

/// Sets the explicit per-device work areas of an extended plan.
///
/// # Safety
///
/// `plan` must be valid and `work_area` must be an array of device pointers
/// matching the plan's device count and work sizes.
#[cfg(any(feature = "rocm-10100", feature = "rocm-10200"))]
pub unsafe fn xt_set_work_area(
    plan: sys::hipfftHandle,
    work_area: *mut *mut c_void,
) -> HipfftResult<()> {
    unsafe { sys::hipfftXtSetWorkArea(plan, work_area) }.result()
}
