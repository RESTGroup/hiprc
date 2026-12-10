#![cfg(feature = "rocsolver")]

//! GPU test for the `rocsolver` module: dpotrf on a small SPD matrix.

#![allow(clippy::undocumented_unsafe_blocks)]

mod common;
use hiprc::hip::safe::{HipContext, HipSlice};
use hiprc::rocblas::sys;
use hiprc::rocsolver::result as rt;

/// Host-factored SPD system: M = L·L^T with unit-diagonal L, b = M·1.
fn spd_system(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut l = vec![0.0f64; n * n];
    for i in 0..n {
        for j in 0..=i {
            l[i * n + j] = if i == j {
                1.0
            } else {
                1.0 / (1.0 + (i + j) as f64)
            };
        }
    }
    let mut m = vec![0.0f64; n * n];
    for i in 0..n {
        for j in 0..n {
            let lo = i.min(j);
            // M[i][j] = sum_{k<=lo} l[i][k] * l[j][k]
            m[i * n + j] = (0..=lo).map(|k| l[i * n + k] * l[j * n + k]).sum::<f64>();
        }
    }
    let mut b = vec![0.0f64; n];
    for i in 0..n {
        for k in 0..n {
            b[i] += m[i * n + k];
        }
    }
    (m, b)
}

#[test]
fn dpotrf_factors_spd_matrix() {
    if common::require_devices(1) || common::require_lib("rocsolver") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let n = 16usize;

    let mut handle = core::mem::MaybeUninit::uninit();
    unsafe {
        rt::rocsolver_create_handle(handle.as_mut_ptr()).expect("create handle");
    }
    let handle = unsafe { handle.assume_init() };
    unsafe {
        rt::rocsolver_set_stream(handle, stream.hip_stream()).expect("set stream");
    }

    let (m, _b) = spd_system(n);
    let a = stream.clone_htod(&m).expect("a");
    let info: HipSlice<i32> = stream.alloc_zeros(1).expect("info");

    unsafe {
        rt::rocsolver_dpotrf(
            handle,
            sys::rocblas_fill_::rocblas_fill_lower,
            n as i32,
            a.device_ptr_raw().cast(),
            n as i32,
            info.device_ptr_raw().cast(),
        )
    }
    .expect("dpotrf");
    stream.synchronize().expect("sync");

    let found = stream.clone_dtoh(&a).expect("dtoh");
    let info_host = stream.clone_dtoh(&info).expect("info dtoh");
    assert_eq!(info_host[0], 0, "dpotrf reported info={}", info_host[0]);
    // Lower factor must be L: check the unit diagonal and one entry.
    for i in 0..n {
        assert!(
            (found[i * n + i] - 1.0).abs() < 1e-12,
            "diag[{i}] = {}",
            found[i * n + i]
        );
    }
    assert!((found[n] - 1.0 / 2.0).abs() < 1e-12, "L[1][0]");

    unsafe {
        rt::rocsolver_destroy_handle(handle).expect("destroy handle");
    }
    ctx.check_err().expect("deferred errors");
}
