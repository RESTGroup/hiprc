#![cfg(feature = "rocblas")]

//! GPU test for the `rocblas` module: dgemm on small matrices.

#![allow(clippy::undocumented_unsafe_blocks)]

mod common;
use hiprc::hip::safe::{HipContext, HipSlice};
use hiprc::rocblas::result as rt;
use hiprc::rocblas::sys;

/// Row-major 2x3 times 3x2; column-major layout in device memory.
fn host_a() -> Vec<f64> {
    vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0] // 2x3 column-major
}

fn host_b() -> Vec<f64> {
    vec![7.0, 9.0, 11.0, 8.0, 10.0, 12.0] // 3x2 column-major
}

#[test]
fn dgemm_matches_reference() {
    if common::require_devices(1) || common::require_lib("rocblas") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();

    let mut handle = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::rocblas_create_handle(handle.as_mut_ptr()).expect("create handle");
    }
    let handle = unsafe { handle.assume_init() };
    unsafe {
        rt::rocblas_set_stream(handle, stream.hip_stream()).expect("set stream");
    }

    let a = stream.clone_htod(&host_a()).expect("a");
    let b = stream.clone_htod(&host_b()).expect("b");
    let c: HipSlice<f64> = stream.alloc_zeros(4).expect("c");
    let alpha = 1.0f64;
    let beta = 0.0f64;

    unsafe {
        rt::rocblas_dgemm(
            handle,
            sys::rocblas_operation_::rocblas_operation_none,
            sys::rocblas_operation_::rocblas_operation_none,
            2,
            2,
            3,
            &alpha,
            a.device_ptr_raw().cast(),
            2,
            b.device_ptr_raw().cast(),
            3,
            &beta,
            c.device_ptr_raw().cast(),
            2,
        )
    }
    .expect("dgemm");
    stream.synchronize().expect("sync");

    let found = stream.clone_dtoh(&c).expect("dtoh");
    // C = A·B (column-major): [[58, 64], [139, 154]]
    let expected = [58.0, 139.0, 64.0, 154.0];
    for (index, value) in found.iter().enumerate() {
        assert!(
            (value - expected[index]).abs() < 1e-12,
            "index {index}: {value}"
        );
    }

    unsafe {
        rt::rocblas_destroy_handle(handle).expect("destroy");
    }
    ctx.check_err().expect("deferred errors");
}
