//! CUDA-named `sys` aliases of `hiptensor::sys` plus the runtime-version cast adapter.
#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

include!("sys_gen.rs");

/// Returns the HIP runtime version reported by hipTensor, cast to `usize` to
/// match cudarc's `cutensorGetCudartVersion` signature.
///
/// Negative error returns saturate to `0`.
///
/// # Safety
///
/// Calls into the underlying hipTensor C library.
pub unsafe fn cutensorGetCudartVersion() -> usize {
    usize::try_from(unsafe { crate::hiptensor::sys::hiptensorGetHiprtVersion() }).unwrap_or(0)
}
