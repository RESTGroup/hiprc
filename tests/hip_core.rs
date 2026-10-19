#![cfg(feature = "hip")]

//! GPU tests for the core HIP module. Ignored by default; run with
//! `cargo test -- --ignored` on a machine with a HIP device.

use hiprc::hip::{HipContext, LaunchConfig, PushKernelArg};

#[test]
#[ignore = "requires a HIP device"]
fn allocations_and_copies() {
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let host = vec![1.0f32, 2.0, 3.0, 4.0];
    let device = stream.clone_htod(&host).expect("htod");
    assert_eq!(device.len(), 4);
    let back = stream.clone_dtoh(&device).expect("dtoh");
    assert_eq!(back, host);
    ctx.check_err().expect("deferred errors");
}

#[test]
#[ignore = "requires a HIP device"]
fn owned_streams_and_events() {
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.new_stream().expect("stream");
    let slice = stream.alloc_zeros::<f32>(1024).expect("alloc");
    stream.synchronize().expect("sync");
    let host = stream.clone_dtoh(&slice).expect("dtoh");
    assert!(host.iter().all(|value| *value == 0.0));
    let start = stream.record_event(Some(0)).expect("event");
    let end = stream.record_event(Some(0)).expect("event");
    let elapsed = start.elapsed_ms(&end).expect("elapsed");
    assert!(elapsed >= 0.0);
    ctx.check_err().expect("deferred errors");
}

#[test]
#[ignore = "requires a HIP device"]
fn all_devices_copy() {
    let count = hiprc::hip::result::device::get_count().expect("device count");
    assert!(count > 0);
    for ordinal in 0..count as usize {
        let ctx = HipContext::new(ordinal).expect("context");
        let stream = ctx.default_stream();
        let host = vec![ordinal as f32; 128];
        let device = stream.clone_htod(&host).expect("htod");
        let back = stream.clone_dtoh(&device).expect("dtoh");
        assert_eq!(back, host);
        ctx.check_err().expect("deferred errors");
    }
}

#[test]
#[ignore = "requires a HIP device"]
fn pinned_memory_and_views() {
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let mut pinned = unsafe { ctx.alloc_pinned::<f32>(8) }.expect("pinned");
    unsafe {
        std::ptr::copy_nonoverlapping(
            [3.0f32; 8].as_ptr(),
            pinned.as_mut_ptr().expect("pinned pointer"),
            8,
        )
    };
    let mut device = stream.clone_htod(&pinned).expect("htod");
    let back = stream.clone_dtoh(&device).expect("dtoh");
    assert_eq!(back, [3.0f32; 8]);

    let mut tail = device.try_slice_mut(4..).expect("tail view");
    let zeros = [0.0f32; 4];
    stream.memcpy_htod(&zeros, &mut tail).expect("copy to view");
    let result = stream.clone_dtoh(&device).expect("dtoh");
    assert_eq!(result, [3.0, 3.0, 3.0, 3.0, 0.0, 0.0, 0.0, 0.0]);

    assert!(ctx.runtime_version().expect("runtime version") > 0);
    ctx.check_err().expect("deferred errors");
}

#[cfg(feature = "hiprtc")]
#[test]
#[ignore = "requires a HIP device"]
fn cross_stream_kernel() {
    let source = r#"
extern "C" __global__ void fill(float value, float* out) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < 1024) {
        out[i] = value;
    }
}
"#;
    let ctx = HipContext::new(0).expect("context");
    let writer = ctx.new_stream().expect("writer");
    let reader = ctx.new_stream().expect("reader");

    let object = hiprc::hiprtc::compile_for_device(&ctx, source, &[]).expect("compile");
    let module = ctx.load_module(object).expect("load");
    let function = module.load_function("fill").expect("function");

    let mut slice = writer.alloc_zeros::<f32>(1024).expect("alloc");
    let value = 7.0f32;
    unsafe {
        writer
            .launch_builder(&function)
            .arg(&value)
            .arg(&mut slice)
            .launch(LaunchConfig::for_num_elems(1024))
            .expect("launch")
    };
    // Reading on another stream must wait for the recorded write event.
    let host = reader.clone_dtoh(&slice).expect("dtoh");
    assert!(host.iter().all(|value| *value == 7.0));
    ctx.check_err().expect("deferred errors");
}

#[cfg(feature = "hiprtc")]
#[test]
#[ignore = "requires a HIP device"]
fn hiprtc_saxpy() {
    let source = r#"
extern "C" __global__ void saxpy(float a, const float* x, float* y) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < 1024) {
        y[i] = a * x[i] + y[i];
    }
}
"#;
    let ctx = HipContext::new(0).expect("context");
    let object = hiprc::hiprtc::compile(source).expect("compile");
    let module = ctx.load_module(object).expect("load");
    let function = module.load_function("saxpy").expect("function");

    let stream = ctx.default_stream();
    let x_host = vec![1.0f32; 1024];
    let y_host = vec![2.0f32; 1024];
    let x = stream.clone_htod(&x_host).expect("x");
    let mut y = stream.clone_htod(&y_host).expect("y");
    let a = 3.0f32;

    unsafe {
        stream
            .launch_builder(&function)
            .arg(&a)
            .arg(&x)
            .arg(&mut y)
            .launch(LaunchConfig::for_num_elems(1024))
            .expect("launch")
    };
    let y_back = stream.clone_dtoh(&y).expect("dtoh");
    assert!(y_back.iter().all(|value| *value == 5.0));
    ctx.check_err().expect("deferred errors");
}
