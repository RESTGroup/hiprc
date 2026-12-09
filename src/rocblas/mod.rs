//! [rocBLAS](https://rocm.docs.amd.com/projects/rocBLAS/en/latest/)
//! bindings: the native BLAS backend under hipBLAS.
//!
//! The module has the generated [`result`] level and [`sys`] raw bindings;
//! there is no `safe` layer. Higher-level consumers go through the
//! [`hipblas`](crate::hipblas) wrapper, which normalizes over
//! cuBLAS/rocBLAS; the native surface exists for rocBLAS-only entry points
//! (GEMM-ex style APIs, batched routines beyond hipBLAS's subset).
//!
//! Enabled by the opt-in `rocblas` feature and depends on `hip`.

pub mod result;
#[allow(warnings)]
#[rustfmt::skip]
pub mod sys;
