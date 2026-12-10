//! Thin `Result` wrappers over [`crate::hipblaslt::sys`].
//!
//! Functions that accept raw handles are `unsafe`: the caller must pass a
//! handle obtained from the same runtime and not yet destroyed.

use crate::hip::result::HipError;
use crate::hip::sys as hip_sys;
use crate::hipblaslt::sys;
use core::ffi::c_void;
use core::mem::MaybeUninit;

/// Result type for hipBLASLt calls.
pub type HipblasLtResult<T> = Result<T, HipblasLtError>;

/// A hipBLASLt status code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HipblasLtError(pub sys::hipblasStatus_t);

impl HipblasLtError {
    /// Treats `HIPBLAS_STATUS_SUCCESS` as `Ok(())`.
    pub fn result(self) -> HipblasLtResult<()> {
        if self.0 == sys::hipblasStatus_t::HIPBLAS_STATUS_SUCCESS {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// The raw status code.
    pub fn code(&self) -> sys::hipblasStatus_t {
        self.0
    }

    /// The hipBLASLt status name.
    #[must_use]
    pub fn description(&self) -> &'static str {
        use sys::hipblasStatus_t as S;
        match self.0 {
            S::HIPBLAS_STATUS_SUCCESS => "success",
            S::HIPBLAS_STATUS_NOT_INITIALIZED => "not initialized",
            S::HIPBLAS_STATUS_ALLOC_FAILED => "allocation failed",
            S::HIPBLAS_STATUS_INVALID_VALUE => "invalid value",
            S::HIPBLAS_STATUS_ARCH_MISMATCH => "architecture mismatch",
            S::HIPBLAS_STATUS_MAPPING_ERROR => "mapping error",
            S::HIPBLAS_STATUS_EXECUTION_FAILED => "execution failed",
            S::HIPBLAS_STATUS_INTERNAL_ERROR => "internal error",
            S::HIPBLAS_STATUS_NOT_SUPPORTED => "not supported",
            S::HIPBLAS_STATUS_HANDLE_IS_NULLPTR => "null handle",
            S::HIPBLAS_STATUS_INVALID_ENUM => "invalid enum",
            S::HIPBLAS_STATUS_UNKNOWN => "unknown status",
        }
    }

    /// Maps this status onto the closest HIP runtime error.
    ///
    /// Used to defer errors from `Drop` through
    /// [`crate::hip::HipContext::record_err`].
    pub fn into_hip_error(self) -> HipError {
        let code = match self.0 {
            sys::hipblasStatus_t::HIPBLAS_STATUS_SUCCESS => hip_sys::hipError_t::hipSuccess,
            sys::hipblasStatus_t::HIPBLAS_STATUS_NOT_INITIALIZED => {
                hip_sys::hipError_t::hipErrorNotInitialized
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_ALLOC_FAILED => {
                hip_sys::hipError_t::hipErrorOutOfMemory
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_INVALID_VALUE => {
                hip_sys::hipError_t::hipErrorInvalidValue
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_MAPPING_ERROR => {
                hip_sys::hipError_t::hipErrorMapFailed
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_EXECUTION_FAILED => {
                hip_sys::hipError_t::hipErrorLaunchFailure
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_INTERNAL_ERROR => {
                hip_sys::hipError_t::hipErrorUnknown
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_NOT_SUPPORTED => {
                hip_sys::hipError_t::hipErrorNotSupported
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_ARCH_MISMATCH => {
                hip_sys::hipError_t::hipErrorNoBinaryForGpu
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_HANDLE_IS_NULLPTR => {
                hip_sys::hipError_t::hipErrorInvalidHandle
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_INVALID_ENUM => {
                hip_sys::hipError_t::hipErrorInvalidValue
            }
            sys::hipblasStatus_t::HIPBLAS_STATUS_UNKNOWN => hip_sys::hipError_t::hipErrorUnknown,
        };
        HipError(code)
    }

    /// Maps a HIP runtime error onto the closest hipBLASLt status.
    pub fn from_hip_error(error: HipError) -> Self {
        let status = match error.0 {
            hip_sys::hipError_t::hipSuccess => sys::hipblasStatus_t::HIPBLAS_STATUS_SUCCESS,
            hip_sys::hipError_t::hipErrorInvalidValue => {
                sys::hipblasStatus_t::HIPBLAS_STATUS_INVALID_VALUE
            }
            hip_sys::hipError_t::hipErrorOutOfMemory => {
                sys::hipblasStatus_t::HIPBLAS_STATUS_ALLOC_FAILED
            }
            hip_sys::hipError_t::hipErrorNotInitialized => {
                sys::hipblasStatus_t::HIPBLAS_STATUS_NOT_INITIALIZED
            }
            hip_sys::hipError_t::hipErrorMapFailed => {
                sys::hipblasStatus_t::HIPBLAS_STATUS_MAPPING_ERROR
            }
            hip_sys::hipError_t::hipErrorLaunchFailure => {
                sys::hipblasStatus_t::HIPBLAS_STATUS_EXECUTION_FAILED
            }
            hip_sys::hipError_t::hipErrorNotSupported => {
                sys::hipblasStatus_t::HIPBLAS_STATUS_NOT_SUPPORTED
            }
            hip_sys::hipError_t::hipErrorNoBinaryForGpu => {
                sys::hipblasStatus_t::HIPBLAS_STATUS_ARCH_MISMATCH
            }
            hip_sys::hipError_t::hipErrorInvalidHandle => {
                sys::hipblasStatus_t::HIPBLAS_STATUS_HANDLE_IS_NULLPTR
            }
            _ => sys::hipblasStatus_t::HIPBLAS_STATUS_UNKNOWN,
        };
        Self(status)
    }
}

impl std::fmt::Debug for HipblasLtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HipblasLtError({:?}: {})", self.0, self.description())
    }
}

impl std::fmt::Display for HipblasLtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({:?})", self.description(), self.0)
    }
}

impl std::error::Error for HipblasLtError {}

impl From<HipblasLtError> for HipError {
    fn from(error: HipblasLtError) -> Self {
        error.into_hip_error()
    }
}

impl From<HipError> for HipblasLtError {
    fn from(error: HipError) -> Self {
        Self::from_hip_error(error)
    }
}

/// Converts a raw `hipblasStatus_t` into a hipBLASLt result.
pub(crate) trait HipblasLtStatusExt {
    /// Treats `HIPBLAS_STATUS_SUCCESS` as `Ok(())`.
    fn result(self) -> HipblasLtResult<()>;
}

impl HipblasLtStatusExt for sys::hipblasStatus_t {
    fn result(self) -> HipblasLtResult<()> {
        HipblasLtError(self).result()
    }
}

/// Creates a hipBLASLt handle.
pub fn create_handle() -> HipblasLtResult<sys::hipblasLtHandle_t> {
    let mut handle = MaybeUninit::uninit();
    unsafe {
        sys::hipblasLtCreate(handle.as_mut_ptr()).result()?;
        Ok(handle.assume_init())
    }
}

/// Destroys a handle previously created with [`create_handle`].
///
/// # Safety
///
/// `handle` must be a live handle from [`create_handle`] that has not been
/// destroyed yet.
pub unsafe fn destroy_handle(handle: sys::hipblasLtHandle_t) -> HipblasLtResult<()> {
    unsafe { sys::hipblasLtDestroy(handle) }.result()
}

/// Creates a matrix layout descriptor.
pub fn create_matrix_layout(
    matrix_type: sys::hipDataType,
    rows: u64,
    cols: u64,
    ld: i64,
) -> HipblasLtResult<sys::hipblasLtMatrixLayout_t> {
    let mut layout = MaybeUninit::uninit();
    unsafe {
        sys::hipblasLtMatrixLayoutCreate(layout.as_mut_ptr(), matrix_type, rows, cols, ld)
            .result()?;
        Ok(layout.assume_init())
    }
}

/// Sets an attribute on a matrix layout descriptor.
///
/// # Safety
///
/// `layout` must be a live descriptor and `buf` must point to at least
/// `buf_size` readable bytes.
pub unsafe fn set_matrix_layout_attribute(
    layout: sys::hipblasLtMatrixLayout_t,
    attr: sys::hipblasLtMatrixLayoutAttribute_t,
    buf: *const c_void,
    buf_size: usize,
) -> HipblasLtResult<()> {
    unsafe { sys::hipblasLtMatrixLayoutSetAttribute(layout, attr, buf, buf_size) }.result()
}

/// Destroys a matrix layout descriptor.
///
/// # Safety
///
/// `layout` must be a live descriptor that has not been destroyed yet.
pub unsafe fn destroy_matrix_layout(layout: sys::hipblasLtMatrixLayout_t) -> HipblasLtResult<()> {
    unsafe { sys::hipblasLtMatrixLayoutDestroy(layout) }.result()
}

/// Creates a matrix multiply descriptor.
pub fn create_matmul_desc(
    compute_type: sys::hipblasComputeType_t,
    scale_type: sys::hipDataType,
) -> HipblasLtResult<sys::hipblasLtMatmulDesc_t> {
    let mut desc = MaybeUninit::uninit();
    unsafe {
        sys::hipblasLtMatmulDescCreate(desc.as_mut_ptr(), compute_type, scale_type).result()?;
        Ok(desc.assume_init())
    }
}

/// Sets an attribute on a matrix multiply descriptor.
///
/// # Safety
///
/// `desc` must be a live descriptor and `buf` must point to at least
/// `buf_size` readable bytes.
pub unsafe fn set_matmul_desc_attribute(
    desc: sys::hipblasLtMatmulDesc_t,
    attr: sys::hipblasLtMatmulDescAttributes_t,
    buf: *const c_void,
    buf_size: usize,
) -> HipblasLtResult<()> {
    unsafe { sys::hipblasLtMatmulDescSetAttribute(desc, attr, buf, buf_size) }.result()
}

/// Destroys a matrix multiply descriptor.
///
/// # Safety
///
/// `desc` must be a live descriptor that has not been destroyed yet.
pub unsafe fn destroy_matmul_desc(desc: sys::hipblasLtMatmulDesc_t) -> HipblasLtResult<()> {
    unsafe { sys::hipblasLtMatmulDescDestroy(desc) }.result()
}

/// Creates a matrix multiply heuristic preference descriptor.
pub fn create_matmul_pref() -> HipblasLtResult<sys::hipblasLtMatmulPreference_t> {
    let mut pref = MaybeUninit::uninit();
    unsafe {
        sys::hipblasLtMatmulPreferenceCreate(pref.as_mut_ptr()).result()?;
        Ok(pref.assume_init())
    }
}

/// Sets an attribute on a matrix multiply preference descriptor.
///
/// # Safety
///
/// `pref` must be a live descriptor and `buf` must point to at least
/// `buf_size` readable bytes.
pub unsafe fn set_matmul_pref_attribute(
    pref: sys::hipblasLtMatmulPreference_t,
    attr: sys::hipblasLtMatmulPreferenceAttributes_t,
    buf: *const c_void,
    buf_size: usize,
) -> HipblasLtResult<()> {
    unsafe { sys::hipblasLtMatmulPreferenceSetAttribute(pref, attr, buf, buf_size) }.result()
}

/// Destroys a matrix multiply preference descriptor.
///
/// # Safety
///
/// `pref` must be a live descriptor that has not been destroyed yet.
pub unsafe fn destroy_matmul_pref(pref: sys::hipblasLtMatmulPreference_t) -> HipblasLtResult<()> {
    unsafe { sys::hipblasLtMatmulPreferenceDestroy(pref) }.result()
}

/// Retrieves the fastest algorithm for a matrix multiply operation.
///
/// The returned result carries the required `workspaceSize`.
///
/// # Safety
///
/// All handles must be live and the layouts must describe valid allocations.
#[allow(clippy::too_many_arguments)]
pub unsafe fn get_matmul_algo_heuristic(
    handle: sys::hipblasLtHandle_t,
    matmul_desc: sys::hipblasLtMatmulDesc_t,
    a_layout: sys::hipblasLtMatrixLayout_t,
    b_layout: sys::hipblasLtMatrixLayout_t,
    c_layout: sys::hipblasLtMatrixLayout_t,
    d_layout: sys::hipblasLtMatrixLayout_t,
    matmul_pref: sys::hipblasLtMatmulPreference_t,
) -> HipblasLtResult<sys::hipblasLtMatmulHeuristicResult_t> {
    let mut heuristic = MaybeUninit::uninit();
    let mut algo_count = 0;

    unsafe {
        sys::hipblasLtMatmulAlgoGetHeuristic(
            handle,
            matmul_desc,
            a_layout,
            b_layout,
            c_layout,
            d_layout,
            matmul_pref,
            1,
            heuristic.as_mut_ptr(),
            &mut algo_count,
        )
    }
    .result()?;

    if algo_count == 0 {
        return Err(HipblasLtError(
            sys::hipblasStatus_t::HIPBLAS_STATUS_NOT_SUPPORTED,
        ));
    }

    let heuristic = unsafe { heuristic.assume_init() };
    heuristic.state.result()?;
    Ok(heuristic)
}

/// Computes `D = alpha * (A * B) + beta * C`.
///
/// # Safety
///
/// All handles must be live, the pointers must describe valid allocations
/// matching their layouts, and `workspace` must point to `workspace_size`
/// writable bytes.
#[allow(clippy::too_many_arguments)]
pub unsafe fn matmul(
    handle: sys::hipblasLtHandle_t,
    matmul_desc: sys::hipblasLtMatmulDesc_t,
    alpha: *const c_void,
    a: *const c_void,
    a_layout: sys::hipblasLtMatrixLayout_t,
    b: *const c_void,
    b_layout: sys::hipblasLtMatrixLayout_t,
    beta: *const c_void,
    c: *const c_void,
    c_layout: sys::hipblasLtMatrixLayout_t,
    d: *mut c_void,
    d_layout: sys::hipblasLtMatrixLayout_t,
    algo: *const sys::hipblasLtMatmulAlgo_t,
    workspace: *mut c_void,
    workspace_size: usize,
    stream: sys::hipStream_t,
) -> HipblasLtResult<()> {
    unsafe {
        sys::hipblasLtMatmul(
            handle,
            matmul_desc,
            alpha,
            a,
            a_layout,
            b,
            b_layout,
            beta,
            c,
            c_layout,
            d,
            d_layout,
            algo,
            workspace,
            workspace_size,
            stream,
        )
    }
    .result()
}
