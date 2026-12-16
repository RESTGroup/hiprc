#![cfg(feature = "hip")]

//! GPU tests for the core HIP module. They skip when no HIP device is
//! present; run with `cargo test -- --test-threads=1` on a GPU host.

mod common;
use hiprc::hip::HipContext;
#[cfg(feature = "hiprtc")]
use hiprc::hip::{LaunchConfig, PushKernelArg};

#[test]
fn allocations_and_copies() {
    if common::require_devices(1) {
        return;
    }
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
fn owned_streams_and_events() {
    if common::require_devices(1) {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.new_stream().expect("stream");
    let slice = stream.alloc_zeros::<f32>(1024).expect("alloc");
    stream.synchronize().expect("sync");
    let host = stream.clone_dtoh(&slice).expect("dtoh");
    assert!(host.iter().all(|value| *value == 0.0));
    let start = stream.record_event(Some(0)).expect("event");
    let end = stream.record_event(Some(0)).expect("event");
    let elapsed = start.elapsed_ms(&end).expect("elapsed");
    assert!(
        elapsed.is_finite() && elapsed < 60_000.0,
        "implausible event elapsed time: {elapsed}"
    );
    ctx.check_err().expect("deferred errors");
}

#[test]
fn all_devices_copy() {
    if common::require_devices(1) {
        return;
    }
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
fn peer_access_wrappers_copy_between_devices() {
    if common::require_devices(2) {
        return;
    }
    use hiprc::hip::result;

    let source = 0i32;
    let dest = 1i32;
    result::device::can_access_peer(source, dest).expect("query reverse capability");
    if !result::device::can_access_peer(dest, source).expect("query peer capability") {
        println!("skip: device {dest} cannot directly access device {source}");
        return;
    }

    result::device::set(source).expect("select source");
    let host = vec![1.25f32, -2.5, 3.75, 4.0];
    let bytes = core::mem::size_of_val(host.as_slice());
    let src_ptr = unsafe { result::malloc(bytes) }.expect("source allocation");
    unsafe {
        result::memcpy_htod_async(src_ptr, host.as_ptr().cast(), bytes, result::stream::null())
    }
    .expect("host to source");
    unsafe { result::stream::synchronize(result::stream::null()) }.expect("source sync");

    result::device::set(dest).expect("select destination");
    let dst_ptr = unsafe { result::malloc(bytes) }.expect("destination allocation");
    let newly_enabled = match result::device::enable_peer_access(source, 0) {
        Ok(()) => true,
        Err(err) if err.code() == hiprc::hip::sys::hipError_t::hipErrorPeerAccessAlreadyEnabled => {
            false
        }
        Err(err) => panic!("enable peer access: {err}"),
    };
    unsafe {
        result::memcpy_peer_async(
            dst_ptr,
            dest,
            src_ptr.cast_const(),
            source,
            bytes,
            result::stream::null(),
        )
    }
    .expect("peer copy");
    unsafe { result::stream::synchronize(result::stream::null()) }.expect("destination sync");
    let mut back = vec![0.0f32; host.len()];
    unsafe {
        result::memcpy_dtoh_async(
            back.as_mut_ptr().cast(),
            dst_ptr.cast_const(),
            bytes,
            result::stream::null(),
        )
    }
    .expect("destination to host");
    unsafe { result::stream::synchronize(result::stream::null()) }.expect("readback sync");
    assert_eq!(back, host);

    unsafe { result::free(dst_ptr) }.expect("free destination");
    if newly_enabled {
        result::device::disable_peer_access(source).expect("disable peer access");
    }
    result::device::set(source).expect("restore source");
    unsafe { result::free(src_ptr) }.expect("free source");
}

#[test]
fn pinned_memory_and_views() {
    if common::require_devices(1) {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let mut pinned = unsafe { ctx.alloc_pinned::<f32>(8) }.expect("pinned");
    assert_eq!(pinned.event().context().ordinal(), 0);
    assert_eq!(pinned.byte_len(), 32);
    assert_eq!(pinned.uninit_bytes().len(), 32);
    assert_eq!(pinned.uninit_bytes_mut().len(), 32);
    pinned.record(&stream).expect("record pinned event");
    pinned.wait(&stream).expect("wait pinned event");
    pinned.synchronize().expect("sync pinned event");
    unsafe {
        std::ptr::copy_nonoverlapping(
            [3.0f32; 8].as_ptr(),
            pinned.as_mut_ptr().expect("pinned pointer"),
            8,
        )
    };
    assert_eq!(
        pinned.raw_ptr(),
        pinned.as_mut_ptr().expect("pinned pointer")
    );
    let mut device = stream.clone_htod(&pinned).expect("htod");
    let back = stream.clone_dtoh(&device).expect("dtoh");
    assert_eq!(back, [3.0f32; 8]);

    let mut tail = device.try_slice_mut(4..).expect("tail view");
    let zeros = [0.0f32; 4];
    stream.memcpy_htod(&zeros, &mut tail).expect("copy to view");
    let result = stream.clone_dtoh(&device).expect("dtoh");
    assert_eq!(result, [3.0, 3.0, 3.0, 3.0, 0.0, 0.0, 0.0, 0.0]);

    #[repr(C)]
    #[allow(dead_code)]
    struct HostOnly {
        value: u32,
    }
    let host_only = unsafe { ctx.alloc_pinned::<HostOnly>(2) }.expect("host-only pinned");
    assert_eq!(host_only.uninit_bytes().len(), 8);

    let empty = unsafe { ctx.alloc_pinned::<f32>(0) }.expect("empty pinned");
    assert!(empty.is_empty());
    assert!(empty.uninit_bytes().is_empty());

    assert!(ctx.runtime_version().expect("runtime version") > 0);
    ctx.check_err().expect("deferred errors");
}

#[cfg(feature = "hiprtc")]
#[test]
fn cross_stream_kernel() {
    if common::require_devices(1) || common::require_lib("hiprtc") {
        return;
    }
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

#[test]
fn slice_helpers_and_stream_fork() {
    if common::require_devices(1) {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let host = vec![1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let mut device = stream.clone_htod(&host).expect("htod");

    let (left, right) = device.split_at(4);
    assert_eq!(left.len(), 4);
    assert_eq!(right.len(), 4);
    assert_eq!(stream.clone_dtoh(&left).expect("left"), host[..4]);

    let roundtrip: Vec<f32> = stream
        .clone_htod(&host)
        .expect("htod")
        .try_into()
        .expect("vec conversion");
    assert_eq!(roundtrip, host);

    let mut tail = device.slice_mut(4..);
    stream.memcpy_htod(&[9.0f32; 4], &mut tail).expect("tail");
    assert_eq!(
        stream.clone_dtoh(&device).expect("device"),
        [1.0, 2.0, 3.0, 4.0, 9.0, 9.0, 9.0, 9.0]
    );

    let bytes = unsafe { device.transmute::<u8>(32) }.expect("transmute");
    assert_eq!(bytes.len(), 32);

    let (head, tail) = device.as_view().split_at(4);
    assert_eq!(head.len(), 4);
    assert_eq!(tail.len(), 4);
    assert_eq!(device.as_view().chunks_exact(2).count(), 4);
    {
        let mut view = device.as_view_mut();
        let (mut first, mut second) = view.split_at_mut(4);
        stream.memcpy_htod(&[5.0f32; 4], &mut first).expect("first");
        stream
            .memcpy_htod(&[6.0f32; 4], &mut second)
            .expect("second");
    }
    assert_eq!(
        stream.clone_dtoh(&device).expect("device"),
        [5.0, 5.0, 5.0, 5.0, 6.0, 6.0, 6.0, 6.0]
    );

    let forked = stream.fork().expect("fork");
    assert_eq!(
        forked.clone_dtoh(&device).expect("fork read"),
        [5.0, 5.0, 5.0, 5.0, 6.0, 6.0, 6.0, 6.0]
    );
    stream.join(&forked).expect("join");

    #[allow(deprecated)]
    let alias = stream.memcpy_stod(&host).expect("memcpy_stod");
    assert_eq!(stream.clone_dtoh(&alias).expect("alias"), host);
    drop(alias);

    let leaked = device.leak();
    let restored = unsafe { stream.upgrade_device_ptr::<f32>(leaked, 8) };
    assert_eq!(
        stream.clone_dtoh(&restored).expect("restored"),
        [5.0, 5.0, 5.0, 5.0, 6.0, 6.0, 6.0, 6.0]
    );
    #[allow(deprecated)]
    let via_alias = stream.memcpy_dtov(&restored).expect("memcpy_dtov");
    assert_eq!(via_alias, [5.0, 5.0, 5.0, 5.0, 6.0, 6.0, 6.0, 6.0]);
}

#[test]
fn context_queries() {
    if common::require_devices(1) {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    assert!(HipContext::device_count().expect("device count") > 0);
    assert!(!ctx.name().expect("name").is_empty());
    assert!(ctx.total_mem().expect("total memory") > 0);
    assert_eq!(ctx.uuid().expect("uuid").bytes.len(), 16);
    let (major, _minor) = ctx.compute_capability().expect("compute capability");
    assert!(major > 0, "compute capability major {major}");
    assert!(
        ctx.get_limit(hiprc::hip::sys::hipLimit_t::hipLimitStackSize)
            .expect("stack limit")
            > 0
    );
    let _ = ctx.get_cache_config().expect("cache config");
    ctx.set_flags(0).expect("device flags");
    unsafe { ctx.disable_event_tracking() };
    assert!(!ctx.is_event_tracking());
    unsafe { ctx.enable_event_tracking() };
    assert!(ctx.is_event_tracking());
    ctx.check_err().expect("deferred errors");
}

#[test]
fn unified_memory_views_and_copies() {
    if common::require_devices(1) {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let mut unified = unsafe { ctx.alloc_unified::<f32>(8, true) }.expect("unified");
    for (index, value) in unified
        .as_mut_slice()
        .expect("host write")
        .iter_mut()
        .enumerate()
    {
        *value = index as f32;
    }

    {
        let (left, right) = unified.split_at(4);
        assert_eq!(left.len(), 4);
        assert_eq!(right.len(), 4);
        assert_eq!(
            stream.clone_dtoh(&left).expect("left copy"),
            [0.0, 1.0, 2.0, 3.0]
        );
    }

    {
        let mut tail = unified.slice_mut(4..);
        stream
            .memcpy_htod(&[9.0f32; 4], &mut tail)
            .expect("copy to unified view");
    }
    assert_eq!(
        unified.as_slice().expect("host read"),
        [0.0, 1.0, 2.0, 3.0, 9.0, 9.0, 9.0, 9.0]
    );

    let (_, mut mutable_tail) = unified.split_at_mut(4);
    stream
        .memcpy_htod(&[7.0f32; 4], &mut mutable_tail)
        .expect("copy to split view");
    assert_eq!(
        stream.clone_dtoh(&unified).expect("device read"),
        [0.0, 1.0, 2.0, 3.0, 7.0, 7.0, 7.0, 7.0]
    );
    ctx.check_err().expect("deferred errors");
}

#[cfg(feature = "hiprtc")]
#[test]
fn module_globals_attributes_and_cooperative_launch() {
    if common::require_devices(1) || common::require_lib("hiprtc") {
        return;
    }
    let source = r#"
__constant__ float coeffs[4] = {1.0f, 2.0f, 3.0f, 4.0f};
extern "C" __global__ void fill(float* out) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < 1024) {
        out[i] = coeffs[i % 4];
    }
}
"#;
    let ctx = HipContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let object = hiprc::hiprtc::compile_for_device(&ctx, source, &[]).expect("compile");
    let module = ctx.load_module(object).expect("load");
    let function = module.load_function("fill").expect("function");

    let mut global = module.get_global("coeffs", &stream).expect("global");
    assert_eq!(global.len(), 16);
    let coeffs = unsafe { global.transmute_mut::<f32>(4) }.expect("coeffs view");
    assert_eq!(
        stream.clone_dtoh(&coeffs).expect("coeffs"),
        [1.0, 2.0, 3.0, 4.0]
    );

    assert!(function.num_regs().expect("registers") > 0);
    assert!(function.max_threads_per_block().expect("max threads") > 0);
    assert!(
        function
            .occupancy_max_active_blocks_per_multiprocessor(64, 0, None)
            .expect("occupancy")
            > 0
    );
    let (_, block_size) = function
        .occupancy_max_potential_block_size(0, 1024)
        .expect("potential block size");
    assert!(block_size > 0);

    let mut output = stream.alloc_zeros::<f32>(1024).expect("alloc");
    unsafe {
        stream
            .launch_builder(&function)
            .arg(&mut output)
            .launch_cooperative(LaunchConfig::for_num_elems(1024))
            .expect("cooperative launch");
    }
    let result = stream.clone_dtoh(&output).expect("dtoh");
    assert_eq!(result[0], 1.0);
    assert_eq!(result[1], 2.0);
    assert_eq!(result[2], 3.0);
    assert_eq!(result[3], 4.0);
    ctx.check_err().expect("deferred errors");
}

#[cfg(feature = "hiprtc")]
#[test]
fn compile_error_log_is_retained() {
    if common::require_devices(1) || common::require_lib("hiprtc") {
        return;
    }
    let ctx = HipContext::new(0).expect("context");
    let error = ctx
        .load_module(hiprc::hip::CodeObject::Src(
            r#"extern "C" __global__ void broken( {"#.to_string(),
        ))
        .expect_err("source must fail to compile");
    assert_eq!(error.0, hiprc::hip::sys::hipError_t::hipErrorInvalidValue);
    let log = ctx.take_last_compile_log().expect("compile log");
    assert!(
        log.to_ascii_lowercase().contains("error"),
        "unexpected compile log: {log}"
    );
    assert!(ctx.take_last_compile_log().is_none());
}

#[cfg(feature = "hiprtc")]
#[test]
fn hiprtc_saxpy() {
    if common::require_devices(1) || common::require_lib("hiprtc") {
        return;
    }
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
