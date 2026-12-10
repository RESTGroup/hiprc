//! Thin `Result` wrappers over [`crate::hiptensor::sys`].
//!
//! The wrappers cover the tensor-semantics pipeline of the C API: handle,
//! descriptors, plan preference, plan, and the execute entry points. The
//! `hiptensorLogger*` family is not wrapped: it carries no tensor semantics.
//! Functions that accept raw handles or device pointers are `unsafe`; the
//! caller must uphold the assumptions of the corresponding hipTensor routine.
#![allow(clippy::missing_safety_doc)]
// The create_* wrappers mirror the C entry points one to one; collapsing the
// operands into structs would deviate from the sys layer the module exists to
// mirror.
#![allow(clippy::too_many_arguments)]

use super::sys;
use core::ffi::{CStr, c_void};
use core::mem::MaybeUninit;

pub type HiptensorResult<T> = Result<T, HiptensorError>;

/// A hipTensor status code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct HiptensorError(pub sys::hiptensorStatus_t);

impl HiptensorError {
    /// Treats `HIPTENSOR_STATUS_SUCCESS` as `Ok(())`.
    pub fn result(self) -> HiptensorResult<()> {
        if self.0 == sys::hiptensorStatus_t::HIPTENSOR_STATUS_SUCCESS {
            Ok(())
        } else {
            Err(self)
        }
    }

    /// The raw status code.
    pub fn code(&self) -> sys::hiptensorStatus_t {
        self.0
    }

    /// The library's own error string.
    pub fn description(&self) -> String {
        let text = unsafe { sys::hiptensorGetErrorString(self.0) };
        if text.is_null() {
            return format!("{:?}", self.0);
        }
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }
}

impl std::fmt::Debug for HiptensorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HiptensorError({:?}: {})", self.0, self.description())
    }
}

impl std::fmt::Display for HiptensorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.description())
    }
}

impl std::error::Error for HiptensorError {}

trait StatusExt {
    fn result(self) -> HiptensorResult<()>;
}

impl StatusExt for sys::hiptensorStatus_t {
    fn result(self) -> HiptensorResult<()> {
        HiptensorError(self).result()
    }
}

/// The hipTensor library version as `(major, minor, patch)`.
#[must_use]
pub fn version() -> (u32, u32, u32) {
    decode_version(unsafe { sys::hiptensorGetVersion() })
}

fn decode_version(raw: usize) -> (u32, u32, u32) {
    (
        (raw / 1_000_000) as u32,
        ((raw % 1_000_000) / 1_000) as u32,
        (raw % 1_000) as u32,
    )
}

/// The HIP runtime version hipTensor was built against, as `(major, minor)`.
#[must_use]
pub fn hiprt_version() -> (u32, u32) {
    decode_hiprt_version(unsafe { sys::hiptensorGetHiprtVersion() })
}

fn decode_hiprt_version(raw: i32) -> (u32, u32) {
    if raw < 0 {
        return (0, 0);
    }
    let raw = raw as u32;
    (raw / 10_000_000, (raw % 10_000_000) / 100_000)
}

/// Creates a hipTensor handle bound to the current device.
pub fn create() -> HiptensorResult<sys::hiptensorHandle_t> {
    let mut handle = MaybeUninit::uninit();
    unsafe { sys::hiptensorCreate(handle.as_mut_ptr()) }.result()?;
    Ok(unsafe { handle.assume_init() })
}

/// Destroys a handle created by [`create`].
///
/// # Safety
///
/// `handle` must not have been destroyed already.
pub unsafe fn destroy(handle: sys::hiptensorHandle_t) -> HiptensorResult<()> {
    unsafe { sys::hiptensorDestroy(handle) }.result()
}

/// Resizes the handle's plan cache to `num_entries`.
///
/// # Safety
///
/// `handle` must be valid.
pub unsafe fn handle_resize_plan_cache(
    handle: sys::hiptensorHandle_t,
    num_entries: u32,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorHandleResizePlanCache(handle, num_entries) }.result()
}

/// Writes the handle's plan cache to `file_name`.
///
/// # Safety
///
/// `handle` must be valid and `file_name` must be a valid C string.
pub unsafe fn handle_write_plan_cache_to_file(
    handle: sys::hiptensorHandle_t,
    file_name: &CStr,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorHandleWritePlanCacheToFile(handle, file_name.as_ptr()) }.result()
}

/// Reads plan-cache entries from `file_name` into the handle.
///
/// # Safety
///
/// `handle` must be valid and `file_name` must be a valid C string.
pub unsafe fn handle_read_plan_cache_from_file(
    handle: sys::hiptensorHandle_t,
    file_name: &CStr,
) -> HiptensorResult<u32> {
    let mut lines = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorHandleReadPlanCacheFromFile(handle, file_name.as_ptr(), lines.as_mut_ptr())
    }
    .result()?;
    Ok(unsafe { lines.assume_init() })
}

/// Writes the kernel cache to `file_name`.
///
/// # Safety
///
/// `handle` must be valid and `file_name` must be a valid C string.
pub unsafe fn write_kernel_cache_to_file(
    handle: sys::hiptensorHandle_t,
    file_name: &CStr,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorWriteKernelCacheToFile(handle, file_name.as_ptr()) }.result()
}

/// Reads kernel-cache entries from `file_name`.
///
/// # Safety
///
/// `handle` must be valid and `file_name` must be a valid C string.
pub unsafe fn read_kernel_cache_from_file(
    handle: sys::hiptensorHandle_t,
    file_name: &CStr,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorReadKernelCacheFromFile(handle, file_name.as_ptr()) }.result()
}

/// Creates a tensor descriptor.
///
/// `lens` and `strides` must both contain `num_modes` entries; strides are in
/// elements, not bytes.
///
/// # Safety
///
/// `handle` must be valid; `lens` and `strides` must point to `num_modes`
/// readable entries.
pub unsafe fn create_tensor_descriptor(
    handle: sys::hiptensorHandle_t,
    num_modes: u32,
    lens: &[i64],
    strides: &[i64],
    data_type: sys::hiptensorDataType_t,
    alignment_requirement: u32,
) -> HiptensorResult<sys::hiptensorTensorDescriptor_t> {
    if lens.len() != num_modes as usize || strides.len() != num_modes as usize {
        return Err(HiptensorError(
            sys::hiptensorStatus_t::HIPTENSOR_STATUS_INVALID_VALUE,
        ));
    }
    let mut desc = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorCreateTensorDescriptor(
            handle,
            desc.as_mut_ptr(),
            num_modes,
            lens.as_ptr(),
            strides.as_ptr(),
            data_type,
            alignment_requirement,
        )
    }
    .result()?;
    Ok(unsafe { desc.assume_init() })
}

/// Destroys a tensor descriptor.
///
/// # Safety
///
/// `desc` must not have been destroyed already.
pub unsafe fn destroy_tensor_descriptor(
    desc: sys::hiptensorTensorDescriptor_t,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorDestroyTensorDescriptor(desc) }.result()
}

/// Creates an operation descriptor for `D = alpha * opA(A) opB(B) + beta * opC(C)`.
///
/// Each modes slice must match its descriptor's mode count.
///
/// # Safety
///
/// `handle` and every descriptor must be valid; each modes slice must contain
/// the descriptor's mode count of entries.
pub unsafe fn create_contraction(
    handle: sys::hiptensorHandle_t,
    desc_a: sys::hiptensorTensorDescriptor_t,
    mode_a: &[i32],
    op_a: sys::hiptensorOperator_t,
    desc_b: sys::hiptensorTensorDescriptor_t,
    mode_b: &[i32],
    op_b: sys::hiptensorOperator_t,
    desc_c: sys::hiptensorTensorDescriptor_t,
    mode_c: &[i32],
    op_c: sys::hiptensorOperator_t,
    desc_d: sys::hiptensorTensorDescriptor_t,
    mode_d: &[i32],
    desc_compute: sys::hiptensorComputeDescriptor_t,
) -> HiptensorResult<sys::hiptensorOperationDescriptor_t> {
    let mut desc = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorCreateContraction(
            handle,
            desc.as_mut_ptr(),
            desc_a,
            mode_a.as_ptr(),
            op_a,
            desc_b,
            mode_b.as_ptr(),
            op_b,
            desc_c,
            mode_c.as_ptr(),
            op_c,
            desc_d,
            mode_d.as_ptr(),
            desc_compute,
        )
    }
    .result()?;
    Ok(unsafe { desc.assume_init() })
}

/// Creates an operation descriptor for a trinary contraction
/// `E = alpha * opA(A) opB(B) opC(C) + beta * opD(D)`.
///
/// Available from ROCm 7.14 (hipTensor 2.3.0) only.
///
/// # Safety
///
/// Same contract as [`create_contraction`], with the extra `descD`/`modeD`
/// operand and `descE` output.
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn create_contraction_trinary(
    handle: sys::hiptensorHandle_t,
    desc_a: sys::hiptensorTensorDescriptor_t,
    mode_a: &[i32],
    op_a: sys::hiptensorOperator_t,
    desc_b: sys::hiptensorTensorDescriptor_t,
    mode_b: &[i32],
    op_b: sys::hiptensorOperator_t,
    desc_c: sys::hiptensorTensorDescriptor_t,
    mode_c: &[i32],
    op_c: sys::hiptensorOperator_t,
    desc_d: sys::hiptensorTensorDescriptor_t,
    mode_d: &[i32],
    op_d: sys::hiptensorOperator_t,
    desc_e: sys::hiptensorTensorDescriptor_t,
    mode_e: &[i32],
    desc_compute: sys::hiptensorComputeDescriptor_t,
) -> HiptensorResult<sys::hiptensorOperationDescriptor_t> {
    let mut desc = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorCreateContractionTrinary(
            handle,
            desc.as_mut_ptr(),
            desc_a,
            mode_a.as_ptr(),
            op_a,
            desc_b,
            mode_b.as_ptr(),
            op_b,
            desc_c,
            mode_c.as_ptr(),
            op_c,
            desc_d,
            mode_d.as_ptr(),
            op_d,
            desc_e,
            mode_e.as_ptr(),
            desc_compute,
        )
    }
    .result()?;
    Ok(unsafe { desc.assume_init() })
}

/// Creates an operation descriptor for `D = alpha * opA(A) + beta * opC(C)`,
/// reducing the modes of `A` that are absent from `C`.
///
/// # Safety
///
/// Same contract as [`create_contraction`], without the `B` operand.
pub unsafe fn create_reduction(
    handle: sys::hiptensorHandle_t,
    desc_a: sys::hiptensorTensorDescriptor_t,
    mode_a: &[i32],
    op_a: sys::hiptensorOperator_t,
    desc_c: sys::hiptensorTensorDescriptor_t,
    mode_c: &[i32],
    op_c: sys::hiptensorOperator_t,
    desc_d: sys::hiptensorTensorDescriptor_t,
    mode_d: &[i32],
    op_reduce: sys::hiptensorOperator_t,
    desc_compute: sys::hiptensorComputeDescriptor_t,
) -> HiptensorResult<sys::hiptensorOperationDescriptor_t> {
    let mut desc = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorCreateReduction(
            handle,
            desc.as_mut_ptr(),
            desc_a,
            mode_a.as_ptr(),
            op_a,
            desc_c,
            mode_c.as_ptr(),
            op_c,
            desc_d,
            mode_d.as_ptr(),
            op_reduce,
            desc_compute,
        )
    }
    .result()?;
    Ok(unsafe { desc.assume_init() })
}

/// Creates an operation descriptor for a permutation `B = alpha * opA(A)`.
///
/// # Safety
///
/// Same contract as [`create_contraction`].
pub unsafe fn create_permutation(
    handle: sys::hiptensorHandle_t,
    desc_a: sys::hiptensorTensorDescriptor_t,
    mode_a: &[i32],
    op_a: sys::hiptensorOperator_t,
    desc_b: sys::hiptensorTensorDescriptor_t,
    mode_b: &[i32],
    desc_compute: sys::hiptensorComputeDescriptor_t,
) -> HiptensorResult<sys::hiptensorOperationDescriptor_t> {
    let mut desc = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorCreatePermutation(
            handle,
            desc.as_mut_ptr(),
            desc_a,
            mode_a.as_ptr(),
            op_a,
            desc_b,
            mode_b.as_ptr(),
            desc_compute,
        )
    }
    .result()?;
    Ok(unsafe { desc.assume_init() })
}

/// Creates an elementwise binary operation descriptor
/// `D = opAC(alpha * opA(A), gamma * opC(C))`.
///
/// # Safety
///
/// Same contract as [`create_contraction`].
pub unsafe fn create_elementwise_binary(
    handle: sys::hiptensorHandle_t,
    desc_a: sys::hiptensorTensorDescriptor_t,
    mode_a: &[i32],
    op_a: sys::hiptensorOperator_t,
    desc_c: sys::hiptensorTensorDescriptor_t,
    mode_c: &[i32],
    op_c: sys::hiptensorOperator_t,
    desc_d: sys::hiptensorTensorDescriptor_t,
    mode_d: &[i32],
    op_ac: sys::hiptensorOperator_t,
    desc_compute: sys::hiptensorComputeDescriptor_t,
) -> HiptensorResult<sys::hiptensorOperationDescriptor_t> {
    let mut desc = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorCreateElementwiseBinary(
            handle,
            desc.as_mut_ptr(),
            desc_a,
            mode_a.as_ptr(),
            op_a,
            desc_c,
            mode_c.as_ptr(),
            op_c,
            desc_d,
            mode_d.as_ptr(),
            op_ac,
            desc_compute,
        )
    }
    .result()?;
    Ok(unsafe { desc.assume_init() })
}

/// Creates an elementwise trinary operation descriptor
/// `D = opABC(opAB(alpha * opA(A), beta * opB(B)), gamma * opC(C))`.
///
/// # Safety
///
/// Same contract as [`create_contraction`].
pub unsafe fn create_elementwise_trinary(
    handle: sys::hiptensorHandle_t,
    desc_a: sys::hiptensorTensorDescriptor_t,
    mode_a: &[i32],
    op_a: sys::hiptensorOperator_t,
    desc_b: sys::hiptensorTensorDescriptor_t,
    mode_b: &[i32],
    op_b: sys::hiptensorOperator_t,
    desc_c: sys::hiptensorTensorDescriptor_t,
    mode_c: &[i32],
    op_c: sys::hiptensorOperator_t,
    desc_d: sys::hiptensorTensorDescriptor_t,
    mode_d: &[i32],
    op_ab: sys::hiptensorOperator_t,
    op_abc: sys::hiptensorOperator_t,
    desc_compute: sys::hiptensorComputeDescriptor_t,
) -> HiptensorResult<sys::hiptensorOperationDescriptor_t> {
    let mut desc = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorCreateElementwiseTrinary(
            handle,
            desc.as_mut_ptr(),
            desc_a,
            mode_a.as_ptr(),
            op_a,
            desc_b,
            mode_b.as_ptr(),
            op_b,
            desc_c,
            mode_c.as_ptr(),
            op_c,
            desc_d,
            mode_d.as_ptr(),
            op_ab,
            op_abc,
            desc_compute,
        )
    }
    .result()?;
    Ok(unsafe { desc.assume_init() })
}

/// Destroys an operation descriptor.
///
/// # Safety
///
/// `desc` must not have been destroyed already.
pub unsafe fn destroy_operation_descriptor(
    desc: sys::hiptensorOperationDescriptor_t,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorDestroyOperationDescriptor(desc) }.result()
}

/// Writes `value` (read as `size_in_bytes` bytes) into an operation
/// descriptor attribute.
///
/// # Safety
///
/// `handle` and `desc` must be valid; `buf` must point to `size_in_bytes`
/// readable bytes matching the attribute's expected type.
pub unsafe fn operation_descriptor_set_attribute(
    handle: sys::hiptensorHandle_t,
    desc: sys::hiptensorOperationDescriptor_t,
    attr: sys::hiptensorOperationDescriptorAttribute_t,
    buf: *const c_void,
    size_in_bytes: usize,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorOperationDescriptorSetAttribute(handle, desc, attr, buf, size_in_bytes) }
        .result()
}

/// Reads an operation descriptor attribute into `buf`.
///
/// # Safety
///
/// `handle` and `desc` must be valid; `buf` must point to `size_in_bytes`
/// writable bytes.
pub unsafe fn operation_descriptor_get_attribute(
    handle: sys::hiptensorHandle_t,
    desc: sys::hiptensorOperationDescriptor_t,
    attr: sys::hiptensorOperationDescriptorAttribute_t,
    buf: *mut c_void,
    size_in_bytes: usize,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorOperationDescriptorGetAttribute(handle, desc, attr, buf, size_in_bytes) }
        .result()
}

/// Creates a plan preference limiting algorithm and JIT choices.
///
/// # Safety
///
/// `handle` must be valid.
pub unsafe fn create_plan_preference(
    handle: sys::hiptensorHandle_t,
    algo: sys::hiptensorAlgo_t,
    jit_mode: sys::hiptensorJitMode_t,
) -> HiptensorResult<sys::hiptensorPlanPreference_t> {
    let mut pref = MaybeUninit::uninit();
    unsafe { sys::hiptensorCreatePlanPreference(handle, pref.as_mut_ptr(), algo, jit_mode) }
        .result()?;
    Ok(unsafe { pref.assume_init() })
}

/// Destroys a plan preference.
///
/// # Safety
///
/// `pref` must not have been destroyed already.
pub unsafe fn destroy_plan_preference(pref: sys::hiptensorPlanPreference_t) -> HiptensorResult<()> {
    unsafe { sys::hiptensorDestroyPlanPreference(pref) }.result()
}

/// Writes `value` into a plan-preference attribute.
///
/// # Safety
///
/// `handle` and `pref` must be valid; `buf` must point to `size_in_bytes`
/// readable bytes matching the attribute's expected type.
pub unsafe fn plan_preference_set_attribute(
    handle: sys::hiptensorHandle_t,
    pref: sys::hiptensorPlanPreference_t,
    attr: sys::hiptensorPlanPreferenceAttribute_t,
    buf: *const c_void,
    size_in_bytes: usize,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorPlanPreferenceSetAttribute(handle, pref, attr, buf, size_in_bytes) }
        .result()
}

/// Estimates the workspace size a plan for `desc` may need.
///
/// # Safety
///
/// `handle`, `desc`, and `plan_pref` must be valid.
pub unsafe fn estimate_workspace_size(
    handle: sys::hiptensorHandle_t,
    desc: sys::hiptensorOperationDescriptor_t,
    plan_pref: sys::hiptensorPlanPreference_t,
    workspace_pref: sys::hiptensorWorksizePreference_t,
) -> HiptensorResult<u64> {
    let mut size = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorEstimateWorkspaceSize(
            handle,
            desc,
            plan_pref,
            workspace_pref,
            size.as_mut_ptr(),
        )
    }
    .result()?;
    Ok(unsafe { size.assume_init() })
}

/// Creates an execution plan for `desc`.
///
/// `workspace_size_limit` caps the workspace the plan may allocate; zero uses
/// the maximum available.
///
/// # Safety
///
/// `handle`, `desc`, and `pref` must be valid.
pub unsafe fn create_plan(
    handle: sys::hiptensorHandle_t,
    desc: sys::hiptensorOperationDescriptor_t,
    pref: sys::hiptensorPlanPreference_t,
    workspace_size_limit: u64,
) -> HiptensorResult<sys::hiptensorPlan_t> {
    let mut plan = MaybeUninit::uninit();
    unsafe {
        sys::hiptensorCreatePlan(handle, plan.as_mut_ptr(), desc, pref, workspace_size_limit)
    }
    .result()?;
    Ok(unsafe { plan.assume_init() })
}

/// Destroys a plan.
///
/// # Safety
///
/// `plan` must not have been destroyed already.
pub unsafe fn destroy_plan(plan: sys::hiptensorPlan_t) -> HiptensorResult<()> {
    unsafe { sys::hiptensorDestroyPlan(plan) }.result()
}

/// Reads a plan attribute into `buf`.
///
/// # Safety
///
/// `handle` and `plan` must be valid; `buf` must point to `size_in_bytes`
/// writable bytes.
pub unsafe fn plan_get_attribute(
    handle: sys::hiptensorHandle_t,
    plan: sys::hiptensorPlan_t,
    attr: sys::hiptensorPlanAttribute_t,
    buf: *mut c_void,
    size_in_bytes: usize,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorPlanGetAttribute(handle, plan, attr, buf, size_in_bytes) }.result()
}

/// Executes a contraction plan.
///
/// # Safety
///
/// All device pointers must reference memory whose layouts match the
/// operation descriptor the plan was built from; `alpha` and `beta` must point
/// to host scalars of the compute type; `workspace`/`workspace_size` must
/// match what [`estimate_workspace_size`] reported; `stream` must be a valid
/// stream handle.
pub unsafe fn contract(
    handle: sys::hiptensorHandle_t,
    plan: sys::hiptensorPlan_t,
    alpha: *const c_void,
    a: *const c_void,
    b: *const c_void,
    beta: *const c_void,
    c: *const c_void,
    d: *mut c_void,
    workspace: *mut c_void,
    workspace_size: u64,
    stream: sys::hipStream_t,
) -> HiptensorResult<()> {
    unsafe {
        sys::hiptensorContract(
            handle,
            plan,
            alpha,
            a,
            b,
            beta,
            c,
            d,
            workspace,
            workspace_size,
            stream,
        )
    }
    .result()
}

/// Executes a trinary contraction plan (ROCm 7.14 and newer).
///
/// # Safety
///
/// Same contract as [`contract`], with the extra `c` operand and `e` output.
#[cfg(any(
    feature = "rocm-07140",
    feature = "rocm-10000",
    feature = "rocm-10010",
    feature = "rocm-10020"
))]
pub unsafe fn contract_trinary(
    handle: sys::hiptensorHandle_t,
    plan: sys::hiptensorPlan_t,
    alpha: *const c_void,
    a: *const c_void,
    b: *const c_void,
    c: *const c_void,
    beta: *const c_void,
    d: *const c_void,
    e: *mut c_void,
    workspace: *mut c_void,
    workspace_size: u64,
    stream: sys::hipStream_t,
) -> HiptensorResult<()> {
    unsafe {
        sys::hiptensorContractTrinary(
            handle,
            plan,
            alpha,
            a,
            b,
            c,
            beta,
            d,
            e,
            workspace,
            workspace_size,
            stream,
        )
    }
    .result()
}

/// Executes a reduction plan.
///
/// # Safety
///
/// Same contract as [`contract`].
pub unsafe fn reduce(
    handle: sys::hiptensorHandle_t,
    plan: sys::hiptensorPlan_t,
    alpha: *const c_void,
    a: *const c_void,
    beta: *const c_void,
    c: *const c_void,
    d: *mut c_void,
    workspace: *mut c_void,
    workspace_size: u64,
    stream: sys::hipStream_t,
) -> HiptensorResult<()> {
    unsafe {
        sys::hiptensorReduce(
            handle,
            plan,
            alpha,
            a,
            beta,
            c,
            d,
            workspace,
            workspace_size,
            stream,
        )
    }
    .result()
}

/// Executes a permutation plan.
///
/// # Safety
///
/// `alpha` must point to a host scalar of the compute type; the device
/// pointers must match the permutation descriptor's layouts.
pub unsafe fn permute(
    handle: sys::hiptensorHandle_t,
    plan: sys::hiptensorPlan_t,
    alpha: *const c_void,
    a: *const c_void,
    b: *mut c_void,
    stream: sys::hipStream_t,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorPermute(handle, plan, alpha, a, b, stream) }.result()
}

/// Executes an elementwise binary plan.
///
/// # Safety
///
/// Same contract as [`contract`], without the workspace arguments.
pub unsafe fn elementwise_binary_execute(
    handle: sys::hiptensorHandle_t,
    plan: sys::hiptensorPlan_t,
    alpha: *const c_void,
    a: *const c_void,
    gamma: *const c_void,
    c: *const c_void,
    d: *mut c_void,
    stream: sys::hipStream_t,
) -> HiptensorResult<()> {
    unsafe { sys::hiptensorElementwiseBinaryExecute(handle, plan, alpha, a, gamma, c, d, stream) }
        .result()
}

/// Executes an elementwise trinary plan.
///
/// # Safety
///
/// Same contract as [`contract`], without the workspace arguments.
pub unsafe fn elementwise_trinary_execute(
    handle: sys::hiptensorHandle_t,
    plan: sys::hiptensorPlan_t,
    alpha: *const c_void,
    a: *const c_void,
    beta: *const c_void,
    b: *const c_void,
    gamma: *const c_void,
    c: *const c_void,
    d: *mut c_void,
    stream: sys::hipStream_t,
) -> HiptensorResult<()> {
    unsafe {
        sys::hiptensorElementwiseTrinaryExecute(
            handle, plan, alpha, a, beta, b, gamma, c, d, stream,
        )
    }
    .result()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_uses_six_digit_components() {
        assert_eq!(decode_version(2_004_000), (2, 4, 0));
        assert_eq!(decode_version(2_002_000), (2, 2, 0));
    }

    #[test]
    fn hiprt_version_uses_major_minor_patch_encoding() {
        assert_eq!(decode_hiprt_version(71_726_434), (7, 17));
        assert_eq!(decode_hiprt_version(-1), (0, 0));
    }
}
