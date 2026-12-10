#![cfg(feature = "hipblas")]

//! GPU tests for the hipBLAS module. They skip when no device is present;
//! run with `cargo test` on a machine with a HIP device.

mod common;
use hiprc::hip::HipContext;
use hiprc::hipblas::{Gemm, GemmConfig, HipBlas, sys};

#[test]
fn gemm_f32() {
    if common::require_devices(1) || common::require_lib("hipblas") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let blas = HipBlas::new(stream.clone()).expect("hipblas handle");

    const M: usize = 3;
    const K: usize = 4;
    const N: usize = 5;

    // Column-major A (M x K) and B (K x N).
    let a_host: Vec<f32> = (0..M * K).map(|i| ((i % 7) as f32 - 3.0) * 0.5).collect();
    let b_host: Vec<f32> = (0..K * N).map(|i| ((i % 5) as f32 - 2.0) * 0.25).collect();

    let mut expected = [0.0f32; M * N];
    for n in 0..N {
        for m in 0..M {
            expected[n * M + m] = (0..K).map(|k| a_host[k * M + m] * b_host[n * K + k]).sum();
        }
    }

    let a = stream.clone_htod(&a_host).expect("a");
    let b = stream.clone_htod(&b_host).expect("b");
    let mut c = stream.alloc_zeros::<f32>(M * N).expect("c");

    unsafe {
        blas.gemm(
            GemmConfig {
                transa: sys::hipblasOperation_t::HIPBLAS_OP_N,
                transb: sys::hipblasOperation_t::HIPBLAS_OP_N,
                m: M as i32,
                n: N as i32,
                k: K as i32,
                alpha: 1.0,
                lda: M as i32,
                ldb: K as i32,
                beta: 0.0,
                ldc: M as i32,
            },
            &a,
            &b,
            &mut c,
        )
        .expect("gemm");
    }

    stream.synchronize().expect("synchronize");
    let found = stream.clone_dtoh(&c).expect("dtoh");
    for (index, (found, expected)) in found.iter().zip(expected.iter()).enumerate() {
        assert!(
            (found - expected).abs() <= 1e-5,
            "index {index}: found={found}, expected={expected}"
        );
    }
    drop(blas);
    ctx.check_err().expect("deferred errors");
}
