#![cfg(feature = "hiprand")]

//! GPU tests for the hipRAND module. They skip when no device is present;
//! run with `cargo test` on a machine with a HIP device.

mod common;
use hiprc::hip::HipContext;
use hiprc::hiprand::HipRand;

#[test]
fn uniform_fill_f32() {
    if common::require_devices(1) || common::require_lib("hiprand") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let mut values = stream.alloc_zeros::<f32>(1024).expect("alloc");

    let rng = HipRand::new(1234, stream.clone()).expect("rng");
    rng.fill_with_uniform(&mut values).expect("fill");

    let host = stream.clone_dtoh(&values).expect("dtoh");
    assert!(
        host.iter().all(|value| *value > 0.0 && *value <= 1.0),
        "uniform values must lie in (0, 1]"
    );
    let first = host[0];
    assert!(
        host.iter().any(|value| *value != first),
        "uniform values must not all be identical"
    );
    ctx.check_err().expect("deferred errors");
}

#[test]
fn normal_fill_f32_has_expected_moments() {
    if common::require_devices(1) || common::require_lib("hiprand") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let mut values = stream.alloc_zeros::<f32>(4096).expect("alloc");

    let rng = HipRand::new(99, stream.clone()).expect("rng");
    rng.fill_with_normal(&mut values, 0.0, 1.0).expect("fill");

    let host = stream.clone_dtoh(&values).expect("dtoh");
    assert!(host.iter().all(|value| value.is_finite()));
    let mean = host.iter().sum::<f32>() / host.len() as f32;
    let variance = host.iter().map(|value| (value - mean).powi(2)).sum::<f32>() / host.len() as f32;
    assert!(mean.abs() < 0.2, "normal mean was {mean}");
    assert!(
        (0.7..1.3).contains(&variance),
        "normal variance was {variance}"
    );
    ctx.check_err().expect("deferred errors");
}
