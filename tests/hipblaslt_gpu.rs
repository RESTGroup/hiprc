#![cfg(feature = "hipblaslt")]

//! GPU tests for the hipBLASLt module. They skip when no device is present;
//! run with `cargo test` on a machine with a HIP device.

mod common;
use hiprc::hip::{HipContext, HipSlice};
use hiprc::hipblaslt::{HipBlasLt, Matmul, MatmulConfig};

#[test]
fn matmul_f32() {
    if common::require_devices(1) || common::require_lib("hipblaslt") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let blas = HipBlasLt::new(stream.clone()).expect("hipblaslt handle");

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
        blas.matmul(
            MatmulConfig {
                transa: false,
                transb: false,
                transc: false,
                m: M as u64,
                n: N as u64,
                k: K as u64,
                alpha: 1.0,
                lda: M as i64,
                ldb: K as i64,
                beta: 0.0,
                ldc: M as i64,
                stride_a: None,
                stride_b: None,
                stride_c: None,
                stride_bias: None,
                batch_size: None,
            },
            &a,
            &b,
            &mut c,
            None::<&HipSlice<f32>>,
            None,
        )
        .expect("matmul");
    }

    stream.synchronize().expect("synchronize");
    let found = stream.clone_dtoh(&c).expect("dtoh");
    for (index, (found, expected)) in found.iter().zip(expected.iter()).enumerate() {
        assert!(
            (found - expected).abs() <= 1e-5,
            "index {index}: found={found}, expected={expected}"
        );
    }
    ctx.check_err().expect("deferred errors");
}
