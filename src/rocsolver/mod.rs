//! [rocSOLVER](https://rocm.docs.amd.com/projects/rocSOLVER/en/latest/)
//! bindings: the native LAPACK backend under hipSOLVER.
//!
//! The module has the generated [`result`] level and [`sys`] raw bindings;
//! there is no `safe` layer. Higher-level consumers go through
//! [`hipsolver`](crate::hipsolver), which normalizes over cuSOLVER;
//! rocSOLVER-only surfaces (LU refactorization, sparse solvers, geqrf
//! getrf-batched variants beyond hipSOLVER's subset) live here. The status
//! type and handles are reused from [`rocblas`](crate::rocblas).
//!
//! Enabled by the opt-in `rocsolver` feature and depends on `hip` and
//! `rocblas`.

pub mod result;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;
