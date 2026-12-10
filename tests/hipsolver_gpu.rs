#![cfg(feature = "hipsolver")]

//! GPU test for the `hipsolver` module: Cholesky solve on a small SPD matrix.

#![allow(clippy::undocumented_unsafe_blocks)]

mod common;
use hiprc::hipsolver::safe::HipsolverHandle;
use hiprc::hipsolver::sys;

/// A @ A^T + n·I for an n×n SPD matrix with a known factor.
fn spd_system(n: usize) -> (Vec<f64>, Vec<f64>) {
    // Factor L: lower triangular, ones on the diagonal, decreasing entries.
    let mut a = vec![0.0f64; n * n];
    for i in 0..n {
        for j in 0..=i {
            a[i * n + j] = if i == j {
                1.0
            } else {
                1.0 / (1.0 + (i + j) as f64)
            };
        }
    }
    // Factor the matrix on the host: M = A · A^T is SPD by construction.
    let mut m = vec![0.0f64; n * n];
    for i in 0..n {
        for j in 0..n {
            let lo = i.min(j);
            m[i * n + j] = a[i * n + lo] * a[j * n + lo];
        }
    }
    // b = M · x_exact so potrf(M) + potrs(M) recovers x_exact exactly.
    let x_exact = vec![1.0f64; n];
    let mut b = vec![0.0f64; n];
    for i in 0..n {
        for k in 0..n {
            b[i] += m[i * n + k] * x_exact[k];
        }
    }
    (m, b)
}

#[test]
fn potrf_potrs_solve_matches_reference() {
    if common::require_devices(1) || common::require_lib("hipsolver") {
        return;
    }
    let ctx = hiprc::hip::safe::HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let handle = HipsolverHandle::new(stream.clone()).expect("handle");
    let n = 16usize;

    let (a, b) = spd_system(n);
    let a = stream.clone_htod(&a).expect("a");
    let b_dev = stream.clone_htod(&b).expect("b");

    let uplo = sys::hipsolverFillMode_t::HIPBLAS_FILL_MODE_LOWER;
    let mut lwork = 0i32;
    unsafe {
        hiprc::hipsolver::result::hipsolverDpotrf_bufferSize(
            handle.raw_handle(),
            uplo,
            n as i32,
            a.device_ptr_raw().cast(),
            n as i32,
            &mut lwork,
        )
    }
    .expect("buffer size");

    let work: hiprc::hip::safe::HipSlice<f64> = stream
        .alloc_zeros(lwork.max(1) as usize)
        .expect("workspace");
    let info = stream.alloc_zeros::<i32>(1).expect("info");
    unsafe {
        hiprc::hipsolver::result::hipsolverDpotrf(
            handle.raw_handle(),
            uplo,
            n as i32,
            a.device_ptr_raw().cast(),
            n as i32,
            work.device_ptr_raw().cast(),
            lwork,
            info.device_ptr_raw().cast(),
        )
    }
    .expect("potrf");
    unsafe {
        hiprc::hipsolver::result::hipsolverDpotrs(
            handle.raw_handle(),
            uplo,
            n as i32,
            1,
            a.device_ptr_raw().cast(),
            n as i32,
            b_dev.device_ptr_raw().cast(),
            n as i32,
            work.device_ptr_raw().cast(),
            lwork,
            info.device_ptr_raw().cast(),
        )
    }
    .expect("potrs");
    stream.synchronize().expect("sync");

    let found = stream.clone_dtoh(&b_dev).expect("dtoh");
    let info_host = stream.clone_dtoh(&info).expect("info dtoh");
    assert_eq!(info_host[0], 0, "potrf reported info={}", info_host[0]);
    for (index, value) in found.iter().enumerate() {
        assert!((value - 1.0).abs() < 1e-8, "index {index}: {value} != 1");
    }

    drop(handle);
    ctx.check_err().expect("deferred errors");
}
