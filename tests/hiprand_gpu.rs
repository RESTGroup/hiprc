#![cfg(feature = "hiprand")]

//! GPU tests for the hipRAND module. Ignored by default; run with
//! `cargo test -- --ignored` on a machine with a HIP device.

use hiprc::hip::HipContext;
use hiprc::hiprand::HipRand;

#[test]
#[ignore = "requires a HIP device"]
fn uniform_fill_f32() {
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
