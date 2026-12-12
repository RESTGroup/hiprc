//! cudarc-shaped GPU integration test over `hiprc::import_as_cuda`.
//!
//! Written using the documented consumer recipe (`use hiprc::import_as_cuda as cudarc;`).
//! Skips itself cleanly on hosts without a HIP GPU or the required library.

#![cfg(all(feature = "import-as-cuda", feature = "hip"))]
#![allow(clippy::undocumented_unsafe_blocks)]

mod common;

use hiprc::import_as_cuda as cudarc;

#[test]
fn driver_context_transfers_deviceptr_and_events() {
    if common::require_devices(1) {
        return;
    }

    use cudarc::driver::result as drv_res;
    use cudarc::driver::safe::{CudaContext, DevicePtr, DevicePtrMut};
    use cudarc::driver::sys::{
        CUdeviceptr, CUevent_flags, CUevent_wait_flags, cuMemcpyDtoHAsync_v2, cuMemsetD8Async,
    };

    let ctx = CudaContext::new(0).expect("context");
    let stream = ctx.default_stream();
    assert_eq!(stream.cu_stream(), stream.hip_stream());
    let owned_stream = ctx.new_stream().expect("new_stream");
    assert!(!owned_stream.cu_stream().is_null());

    // Safe HtoD / DtoH and cudarc-shaped DevicePtr / DevicePtrMut returning integer CUdeviceptr.
    let src = [1.0f32, 2.5, -3.25, 4.75];
    let a = stream.clone_htod(&src).expect("clone_htod");
    let mut b = stream.alloc_zeros::<f32>(src.len()).expect("alloc_zeros");

    {
        let (a_ptr, _a_guard): (CUdeviceptr, _) = a.device_ptr(&stream);
        let (b_ptr, _b_guard): (CUdeviceptr, _) = b.device_ptr_mut(&stream);
        assert_ne!(a_ptr, 0);
        assert_ne!(b_ptr, 0);

        // Result-tier adapter taking integer CUdeviceptr endpoints.
        unsafe {
            drv_res::memcpy_dtod_async(
                b_ptr,
                a_ptr,
                core::mem::size_of_val(&src),
                stream.cu_stream(),
            )
        }
        .expect("memcpy_dtod_async");

        // Generated translated sys wrapper (`cuMemcpyDtoHAsync_v2`) taking integer CUdeviceptr.
        let mut via_sys = [0.0f32; 4];
        unsafe {
            cuMemcpyDtoHAsync_v2(
                via_sys.as_mut_ptr().cast(),
                b_ptr,
                core::mem::size_of_val(&via_sys),
                stream.cu_stream(),
            )
        }
        .result()
        .expect("cuMemcpyDtoHAsync_v2");
        stream.synchronize().expect("sync after sys copy");
        assert_eq!(via_sys, src);

        // Generated translated sys wrapper (`cuMemsetD8Async`) zeroing `b`.
        unsafe { cuMemsetD8Async(b_ptr, 0, core::mem::size_of_val(&src), stream.cu_stream()) }
            .result()
            .expect("cuMemsetD8Async");
    }

    let zeroed = stream.clone_dtoh(&b).expect("clone_dtoh");
    assert_eq!(zeroed, [0.0f32; 4]);

    // Result-tier event/stream adapters with rebuilt flag enums.
    let ev = drv_res::event::create(CUevent_flags::CU_EVENT_DISABLE_TIMING).expect("event create");
    unsafe { drv_res::event::record(ev, stream.cu_stream()) }.expect("event record");
    unsafe {
        drv_res::stream::wait_event(
            stream.cu_stream(),
            ev,
            CUevent_wait_flags::CU_EVENT_WAIT_DEFAULT,
        )
    }
    .expect("stream wait_event");
    stream.synchronize().expect("sync");
    unsafe { drv_res::event::destroy(ev) }.expect("event destroy");

    // Raw event accessor via CudaEvent::cu_event.
    let safe_ev = ctx.new_event(None).expect("safe event");
    assert!(!safe_ev.cu_event().is_null());

    ctx.check_err().expect("deferred errors");
}

#[cfg(feature = "hiprtc")]
#[test]
fn nvrtc_compile_and_launch_kernel() {
    if common::require_devices(1) || common::require_lib("hiprtc") {
        return;
    }

    use cudarc::driver::safe::{CudaContext, LaunchConfig, PushKernelArg};
    use cudarc::nvrtc::safe::{CompileOptions, compile_ptx_with_opts};

    let ctx = CudaContext::new(0).expect("context");
    let stream = ctx.default_stream();

    let src = r#"
extern "C" __global__ void add_one(float* x, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) {
        x[i] += 1.0f;
    }
}
"#;
    // Options HIPRTC cannot express are rejected before any GPU work.
    let unsupported = CompileOptions {
        prec_sqrt: Some(true),
        ..Default::default()
    };
    assert!(matches!(
        compile_ptx_with_opts(src, unsupported),
        Err(cudarc::nvrtc::safe::CompileError::CompileError { .. })
    ));

    let ptx = compile_ptx_with_opts(src, CompileOptions::default()).expect("compile_ptx_with_opts");
    assert!(ptx.as_bytes().is_some_and(|b| !b.is_empty()));

    let module = ctx.load_module(ptx).expect("load_module");
    let func = module.load_function("add_one").expect("load_function");
    assert!(!func.cu_function().is_null());

    let mut data = stream.clone_htod(&[1.0f32, 2.0, 3.0, 4.0]).expect("htod");
    let n = 4i32;
    let cfg = LaunchConfig::for_num_elems(4);
    let mut launch = stream.launch_builder(&func);
    launch.arg(&mut data);
    launch.arg(&n);
    unsafe { launch.launch(cfg) }.expect("launch");

    let out = stream.clone_dtoh(&data).expect("dtoh");
    assert_eq!(out, [2.0, 3.0, 4.0, 5.0]);
    ctx.check_err().expect("deferred errors");
}

#[cfg(feature = "hipblas")]
#[test]
fn cublas_sgemm_through_compat_names() {
    if common::require_devices(1) || common::require_lib("hipblas") {
        return;
    }

    use cudarc::cublas::safe::{CudaBlas, Gemm, GemmConfig};
    use cudarc::cublas::sys::cublasOperation_t;
    use cudarc::driver::safe::CudaContext;

    let ctx = CudaContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let blas = CudaBlas::new(stream.clone()).expect("CudaBlas::new");

    // 2x2 column-major: A = [[1, 3], [2, 4]], B = [[5, 7], [6, 8]], A * B = [[23, 31], [34, 46]].
    let a = stream.clone_htod(&[1.0f32, 2.0, 3.0, 4.0]).expect("a");
    let b = stream.clone_htod(&[5.0f32, 6.0, 7.0, 8.0]).expect("b");
    let mut c = stream.alloc_zeros::<f32>(4).expect("c");

    let cfg = GemmConfig {
        transa: cublasOperation_t::CUBLAS_OP_N,
        transb: cublasOperation_t::CUBLAS_OP_N,
        m: 2,
        n: 2,
        k: 2,
        alpha: 1.0f32,
        lda: 2,
        ldb: 2,
        beta: 0.0f32,
        ldc: 2,
    };
    unsafe { blas.gemm(cfg, &a, &b, &mut c) }.expect("gemm");

    let out = stream.clone_dtoh(&c).expect("dtoh");
    assert_eq!(out, [23.0, 34.0, 31.0, 46.0]);
    ctx.check_err().expect("deferred errors");
}

#[cfg(feature = "hipsolver")]
#[test]
fn cusolver_dnhandle_and_helpers() {
    if common::require_devices(1) || common::require_lib("hipsolver") {
        return;
    }

    use cudarc::cusolver::safe::DnHandle;
    use cudarc::driver::safe::CudaContext;

    #[cfg(feature = "dynamic-loading")]
    assert!(unsafe { cudarc::cusolver::sys::is_culib_present() });

    let ctx = CudaContext::new(0).expect("context");
    let stream = ctx.default_stream();
    let handle = DnHandle::new(stream).expect("DnHandle::new");
    assert!(!handle.cu().is_null());
    // `Debug` is the native impl, shared through the alias.
    let dbg = format!("{handle:?}");
    assert!(dbg.contains("HipsolverHandle"), "{dbg}");
    drop(handle);
    ctx.check_err().expect("deferred errors");
}
