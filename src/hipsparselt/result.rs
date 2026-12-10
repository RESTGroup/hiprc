//! Thin `Result` wrappers over [`crate::hipsparselt::sys`].
//!
//! hipSPARSELt has no cudarc counterpart; the wrappers mirror the C entry
//! points one to one, and descriptor, plan, and algorithm lifetimes stay with
//! the caller. Functions taking raw buffers are `unsafe`: the caller must
//! uphold the hipSPARSELt contract (structured-sparse operands, aligned
//! device memory, matched descriptors).
#![allow(clippy::missing_safety_doc)]
#![allow(clippy::too_many_arguments)]

use super::sys;
use core::ffi::{CStr, c_int, c_void};
use core::mem::MaybeUninit;

pub type HipsparseltResult<T> = Result<T, HipsparseltError>;

/// A hipSPARSELt status code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HipsparseltError(pub sys::hipsparseStatus_t);

impl HipsparseltError {
    /// Treats `HIPSPARSE_STATUS_SUCCESS` as `Ok(())`.
    pub fn result(self) -> HipsparseltResult<()> {
        if self.0 == sys::hipsparseStatus_t::HIPSPARSE_STATUS_SUCCESS {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// The raw status code.
    pub fn code(&self) -> sys::hipsparseStatus_t {
        self.0
    }

    /// The hipSPARSE error string for this status (hipSPARSELt shares the
    /// hipSPARSE status domain).
    #[must_use]
    pub fn description(&self) -> &'static str {
        match self.0 {
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_SUCCESS => "success",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_NOT_INITIALIZED => "not initialized",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_ALLOC_FAILED => "allocation failed",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_INVALID_VALUE => "invalid value",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_ARCH_MISMATCH => "architecture mismatch",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_MAPPING_ERROR => "mapping error",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_EXECUTION_FAILED => "execution failed",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_INTERNAL_ERROR => "internal error",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_MATRIX_TYPE_NOT_SUPPORTED => {
                "matrix type not supported"
            }
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_ZERO_PIVOT => "zero pivot",
            sys::hipsparseStatus_t::HIPSPARSE_STATUS_NOT_SUPPORTED => "not supported",
            _ => "unknown status",
        }
    }
}

impl std::fmt::Debug for HipsparseltError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HipsparseltError({:?}: {})", self.0, self.description())
    }
}

impl std::fmt::Display for HipsparseltError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.description())
    }
}

impl std::error::Error for HipsparseltError {}

trait StatusExt {
    fn result(self) -> HipsparseltResult<()>;
}

impl StatusExt for sys::hipsparseStatus_t {
    fn result(self) -> HipsparseltResult<()> {
        HipsparseltError(self).result()
    }
}

/// The library version as `(major, minor, patch)`.
pub fn version(handle: &sys::hipsparseLtHandle_t) -> HipsparseltResult<(u32, u32, u32)> {
    let mut raw = MaybeUninit::uninit();
    unsafe { sys::hipsparseLtGetVersion(handle, raw.as_mut_ptr()) }.result()?;
    let raw = unsafe { raw.assume_init() };
    // hipSPARSELt encodes major * 100 + minor * 10 + patch (2.0.9 -> 209).
    Ok((
        (raw / 100) as u32,
        ((raw % 100) / 10) as u32,
        (raw % 10) as u32,
    ))
}

/// The device architecture name the library was built for; the returned
/// string is owned by the library.
pub fn arch_name() -> HipsparseltResult<String> {
    let mut name = MaybeUninit::uninit();
    unsafe { sys::hipsparseLtGetArchName(name.as_mut_ptr()) }.result()?;
    let name = unsafe { name.assume_init() };
    if name.is_null() {
        return Ok(String::new());
    }
    Ok(unsafe { CStr::from_ptr(name) }
        .to_string_lossy()
        .into_owned())
}

/// Initializes a library handle.
pub fn init() -> HipsparseltResult<sys::hipsparseLtHandle_t> {
    let mut handle = MaybeUninit::uninit();
    unsafe { sys::hipsparseLtInit(handle.as_mut_ptr()) }.result()?;
    Ok(unsafe { handle.assume_init() })
}

/// Destroys a library handle.
///
/// # Safety
///
/// `handle` must not have been destroyed already.
pub unsafe fn destroy(handle: sys::hipsparseLtHandle_t) -> HipsparseltResult<()> {
    unsafe { sys::hipsparseLtDestroy(&handle) }.result()
}

/// Initializes a dense matrix descriptor.
///
/// # Safety
///
/// `mat_descr` must point to uninitialized descriptor memory and `handle`
/// must be valid.
pub unsafe fn dense_descriptor_init(
    handle: &sys::hipsparseLtHandle_t,
    mat_descr: *mut sys::hipsparseLtMatDescriptor_t,
    rows: i64,
    cols: i64,
    ld: i64,
    alignment: u32,
    value_type: sys::hipDataType,
    order: sys::hipsparseOrder_t,
) -> HipsparseltResult<()> {
    unsafe {
        sys::hipsparseLtDenseDescriptorInit(
            handle, mat_descr, rows, cols, ld, alignment, value_type, order,
        )
    }
    .result()
}

/// Initializes a structured-sparse matrix descriptor.
///
/// # Safety
///
/// Same contract as [`dense_descriptor_init`], with the sparsity format.
pub unsafe fn structured_descriptor_init(
    handle: &sys::hipsparseLtHandle_t,
    mat_descr: *mut sys::hipsparseLtMatDescriptor_t,
    rows: i64,
    cols: i64,
    ld: i64,
    alignment: u32,
    value_type: sys::hipDataType,
    order: sys::hipsparseOrder_t,
    sparsity: sys::hipsparseLtSparsity_t,
) -> HipsparseltResult<()> {
    unsafe {
        sys::hipsparseLtStructuredDescriptorInit(
            handle, mat_descr, rows, cols, ld, alignment, value_type, order, sparsity,
        )
    }
    .result()
}

/// Destroys a matrix descriptor.
///
/// # Safety
///
/// `mat_descr` must not have been destroyed already.
pub unsafe fn mat_descriptor_destroy(
    mat_descr: &sys::hipsparseLtMatDescriptor_t,
) -> HipsparseltResult<()> {
    unsafe { sys::hipsparseLtMatDescriptorDestroy(mat_descr) }.result()
}

/// Initializes a matmul operation descriptor.
///
/// # Safety
///
/// `matmul_descr` must point to uninitialized descriptor memory; all matrix
/// descriptors must be valid.
pub unsafe fn matmul_descriptor_init(
    handle: &sys::hipsparseLtHandle_t,
    matmul_descr: *mut sys::hipsparseLtMatmulDescriptor_t,
    op_a: sys::hipsparseOperation_t,
    op_b: sys::hipsparseOperation_t,
    mat_a: &sys::hipsparseLtMatDescriptor_t,
    mat_b: &sys::hipsparseLtMatDescriptor_t,
    mat_c: &sys::hipsparseLtMatDescriptor_t,
    mat_d: &sys::hipsparseLtMatDescriptor_t,
    compute_type: sys::hipsparseLtComputetype_t,
) -> HipsparseltResult<()> {
    unsafe {
        sys::hipsparseLtMatmulDescriptorInit(
            handle,
            matmul_descr,
            op_a,
            op_b,
            mat_a,
            mat_b,
            mat_c,
            mat_d,
            compute_type,
        )
    }
    .result()
}

/// Writes a scalar attribute of a matmul descriptor.
///
/// # Safety
///
/// `buf` must point to `size` readable bytes matching the attribute type.
pub unsafe fn matmul_desc_set_attribute(
    handle: &sys::hipsparseLtHandle_t,
    matmul_descr: &mut sys::hipsparseLtMatmulDescriptor_t,
    attribute: sys::hipsparseLtMatmulDescAttribute_t,
    buf: *const c_void,
    size: usize,
) -> HipsparseltResult<()> {
    unsafe { sys::hipsparseLtMatmulDescSetAttribute(handle, matmul_descr, attribute, buf, size) }
        .result()
}

/// Initializes an algorithm-selection object.
///
/// # Safety
///
/// `alg_selection` must point to uninitialized memory; the matmul descriptor
/// must be valid.
pub unsafe fn alg_selection_init(
    handle: &sys::hipsparseLtHandle_t,
    alg_selection: *mut sys::hipsparseLtMatmulAlgSelection_t,
    matmul_descr: &sys::hipsparseLtMatmulDescriptor_t,
    alg: sys::hipsparseLtMatmulAlg_t,
) -> HipsparseltResult<()> {
    unsafe { sys::hipsparseLtMatmulAlgSelectionInit(handle, alg_selection, matmul_descr, alg) }
        .result()
}

/// Destroys an algorithm-selection object.
///
/// # Safety
///
/// `alg_selection` must not have been destroyed already.
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn alg_selection_destroy(
    alg_selection: &sys::hipsparseLtMatmulAlgSelection_t,
) -> HipsparseltResult<()> {
    unsafe { sys::hipsparseLtMatmulAlgSelectionDestroy(alg_selection) }.result()
}

/// Writes an algorithm-selection attribute.
///
/// # Safety
///
/// `buf` must point to `size` readable bytes matching the attribute type.
pub unsafe fn alg_set_attribute(
    handle: &sys::hipsparseLtHandle_t,
    alg_selection: &mut sys::hipsparseLtMatmulAlgSelection_t,
    attribute: sys::hipsparseLtMatmulAlgAttribute_t,
    buf: *const c_void,
    size: usize,
) -> HipsparseltResult<()> {
    unsafe { sys::hipsparseLtMatmulAlgSetAttribute(handle, alg_selection, attribute, buf, size) }
        .result()
}

/// Initializes an execution plan.
///
/// # Safety
///
/// `plan` must point to uninitialized memory; all inputs must be valid.
pub unsafe fn plan_init(
    handle: &sys::hipsparseLtHandle_t,
    plan: *mut sys::hipsparseLtMatmulPlan_t,
    matmul_descr: &sys::hipsparseLtMatmulDescriptor_t,
    alg_selection: &sys::hipsparseLtMatmulAlgSelection_t,
) -> HipsparseltResult<()> {
    unsafe { sys::hipsparseLtMatmulPlanInit(handle, plan, matmul_descr, alg_selection) }.result()
}

/// Reports the workspace size an execution plan needs.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn matmul_get_workspace(
    handle: &sys::hipsparseLtHandle_t,
    plan: &sys::hipsparseLtMatmulPlan_t,
) -> HipsparseltResult<usize> {
    let mut size = MaybeUninit::uninit();
    unsafe { sys::hipsparseLtMatmulGetWorkspace(handle, plan, size.as_mut_ptr()) }.result()?;
    Ok(unsafe { size.assume_init() })
}

/// Destroys an execution plan.
///
/// # Safety
///
/// `plan` must not have been destroyed already and no matmul may be in
/// flight.
pub unsafe fn plan_destroy(plan: &sys::hipsparseLtMatmulPlan_t) -> HipsparseltResult<()> {
    unsafe { sys::hipsparseLtMatmulPlanDestroy(plan) }.result()
}

/// Runs the planned structured-sparse matmul.
///
/// # Safety
///
/// All device pointers must match the descriptors' layouts and value types;
/// `alpha`/`beta` point to host scalars of the compute type; `workspace` must
/// hold [`matmul_get_workspace`] bytes; `streams` must contain `num_streams`
/// valid stream handles.
pub unsafe fn matmul(
    handle: &sys::hipsparseLtHandle_t,
    plan: &sys::hipsparseLtMatmulPlan_t,
    alpha: *const c_void,
    a: *const c_void,
    b: *const c_void,
    beta: *const c_void,
    c: *const c_void,
    d: *mut c_void,
    workspace: *mut c_void,
    streams: *mut sys::hipStream_t,
    num_streams: c_int,
) -> HipsparseltResult<()> {
    unsafe {
        sys::hipsparseLtMatmul(
            handle,
            plan,
            alpha,
            a,
            b,
            beta,
            c,
            d,
            workspace,
            streams,
            num_streams,
        )
    }
    .result()
}

/// Reports the compressed-matrix and compression-buffer sizes for a plan.
///
/// # Safety
///
/// `plan` must be valid.
pub unsafe fn compressed_size(
    handle: &sys::hipsparseLtHandle_t,
    plan: &sys::hipsparseLtMatmulPlan_t,
) -> HipsparseltResult<(usize, usize)> {
    let mut compressed = MaybeUninit::uninit();
    let mut buffer = MaybeUninit::uninit();
    unsafe {
        sys::hipsparseLtSpMMACompressedSize(
            handle,
            plan,
            compressed.as_mut_ptr(),
            buffer.as_mut_ptr(),
        )
    }
    .result()?;
    Ok((unsafe { compressed.assume_init() }, unsafe {
        buffer.assume_init()
    }))
}

/// Reports compressed sizes for a structured descriptor (2-argument form).
///
/// # Safety
///
/// `sparse_mat` must be a valid structured descriptor.
pub unsafe fn compressed_size2(
    handle: &sys::hipsparseLtHandle_t,
    sparse_mat: &sys::hipsparseLtMatDescriptor_t,
) -> HipsparseltResult<(usize, usize)> {
    let mut compressed = MaybeUninit::uninit();
    let mut buffer = MaybeUninit::uninit();
    unsafe {
        sys::hipsparseLtSpMMACompressedSize2(
            handle,
            sparse_mat,
            compressed.as_mut_ptr(),
            buffer.as_mut_ptr(),
        )
    }
    .result()?;
    Ok((unsafe { compressed.assume_init() }, unsafe {
        buffer.assume_init()
    }))
}

/// Compresses a dense structured-sparse matrix on the device.
///
/// # Safety
///
/// `d_dense` and `d_compressed` must be device allocations of the sizes
/// reported by [`compressed_size`].
pub unsafe fn compress(
    handle: &sys::hipsparseLtHandle_t,
    sparse_mat: &sys::hipsparseLtMatDescriptor_t,
    is_sparse_a: bool,
    op: sys::hipsparseOperation_t,
    d_dense: *const c_void,
    d_compressed: *mut c_void,
    d_compress_buffer: *mut c_void,
    stream: sys::hipStream_t,
) -> HipsparseltResult<()> {
    unsafe {
        sys::hipsparseLtSpMMACompress2(
            handle,
            sparse_mat,
            is_sparse_a as c_int,
            op,
            d_dense,
            d_compressed,
            d_compress_buffer,
            stream,
        )
    }
    .result()
}

/// Prunes a dense matrix to the structured-sparsity pattern on the device.
///
/// # Safety
///
/// `d_in` and `d_out` must be device allocations with the descriptor's
/// layout; they may not alias.
pub unsafe fn prune(
    handle: &sys::hipsparseLtHandle_t,
    sparse_mat: &sys::hipsparseLtMatDescriptor_t,
    is_sparse_a: bool,
    op: sys::hipsparseOperation_t,
    d_in: *const c_void,
    d_out: *mut c_void,
    prune_alg: sys::hipsparseLtPruneAlg_t,
    stream: sys::hipStream_t,
) -> HipsparseltResult<()> {
    unsafe {
        sys::hipsparseLtSpMMAPrune2(
            handle,
            sparse_mat,
            is_sparse_a as c_int,
            op,
            d_in,
            d_out,
            prune_alg,
            stream,
        )
    }
    .result()
}

/// Checks structured sparsity on the device; `d_valid` receives 1 when the
/// matrix matches the sparsity pattern.
///
/// # Safety
///
/// `d_in` and `d_valid` must be writable device allocations.
pub unsafe fn prune_check(
    handle: &sys::hipsparseLtHandle_t,
    sparse_mat: &sys::hipsparseLtMatDescriptor_t,
    is_sparse_a: bool,
    op: sys::hipsparseOperation_t,
    d_in: *const c_void,
    d_valid: *mut c_int,
    stream: sys::hipStream_t,
) -> HipsparseltResult<()> {
    unsafe {
        sys::hipsparseLtSpMMAPruneCheck2(
            handle,
            sparse_mat,
            is_sparse_a as c_int,
            op,
            d_in,
            d_valid,
            stream,
        )
    }
    .result()
}
