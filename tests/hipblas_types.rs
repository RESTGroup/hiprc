#![cfg(feature = "hipblas")]

//! Compile-time checks for hipBLAS complex ABI types.

use hiprc::hipblas::sys;
use std::os::raw::c_int;

type Cgemm = unsafe fn(
    sys::hipblasHandle_t,
    sys::hipblasOperation_t,
    sys::hipblasOperation_t,
    c_int,
    c_int,
    c_int,
    *const sys::hipComplex,
    *const sys::hipComplex,
    c_int,
    *const sys::hipComplex,
    c_int,
    *const sys::hipComplex,
    *mut sys::hipComplex,
    c_int,
) -> sys::hipblasStatus_t;

type Zgemm = unsafe fn(
    sys::hipblasHandle_t,
    sys::hipblasOperation_t,
    sys::hipblasOperation_t,
    c_int,
    c_int,
    c_int,
    *const sys::hipDoubleComplex,
    *const sys::hipDoubleComplex,
    c_int,
    *const sys::hipDoubleComplex,
    c_int,
    *const sys::hipDoubleComplex,
    *mut sys::hipDoubleComplex,
    c_int,
) -> sys::hipblasStatus_t;

#[test]
fn classic_complex_entry_points_accept_hip_complex_types() {
    let _: Cgemm = sys::hipblasCgemm;
    let _: Zgemm = sys::hipblasZgemm;
}
