//! Compile-time and CPU-only checks for `hiprc::import_as_cuda`:
//! version constant, alias type identity, translated `CUdeviceptr`,
//! renamed enum constants, and rebuilt flag/bitfield types.

#![cfg(feature = "import-as-cuda")]

use core::any::TypeId;
use core::mem::{align_of, size_of};
use hiprc::import_as_cuda as cudarc;

#[test]
fn cudarc_version_constant_matches_pin() {
    assert_eq!(cudarc::CUDARC_VERSION, "0.19.10");
}

#[test]
fn types_module_aliases_type_name_trait() {
    fn assert_cuda_type_name<T: cudarc::types::CudaTypeName>() {}
    assert_cuda_type_name::<f32>();
    assert_cuda_type_name::<f64>();
    assert_cuda_type_name::<i32>();
}

#[cfg(feature = "hip")]
#[test]
fn driver_type_identities_and_translated_deviceptr() {
    use cudarc::driver::safe::{
        CudaContext, CudaEvent, CudaFunction, CudaGraph, CudaModule, CudaSlice, CudaStream,
        CudaView, CudaViewMut,
    };
    use cudarc::driver::sys::{
        CUdeviceptr, CUevent_flags, CUevent_wait_flags, CUgraphInstantiate_flags,
        CUmemAllocationHandleType, CUresult, CUstream, cuMemAlloc_v2, cuMemFree_v2,
        cuMemcpyHtoDAsync_v2,
    };
    use hiprc::hip::safe::{
        HipContext, HipEvent, HipFunction, HipGraph, HipModule, HipSlice, HipStream, HipView,
        HipViewMut,
    };
    use hiprc::hip::sys::{
        hipDeviceptr_t, hipError_t, hipEventDefault, hipEventDisableTiming, hipEventWaitDefault,
        hipMemAllocationHandleType, hipStream_t,
    };

    // Safe and sys aliases share identical Rust `TypeId`s.
    assert_eq!(TypeId::of::<CudaContext>(), TypeId::of::<HipContext>());
    assert_eq!(TypeId::of::<CudaStream>(), TypeId::of::<HipStream>());
    assert_eq!(TypeId::of::<CudaEvent>(), TypeId::of::<HipEvent>());
    assert_eq!(TypeId::of::<CudaFunction>(), TypeId::of::<HipFunction>());
    assert_eq!(TypeId::of::<CudaModule>(), TypeId::of::<HipModule>());
    assert_eq!(TypeId::of::<CudaGraph>(), TypeId::of::<HipGraph>());
    assert_eq!(
        TypeId::of::<CudaSlice<f32>>(),
        TypeId::of::<HipSlice<f32>>()
    );
    assert_eq!(
        TypeId::of::<CudaView<'static, f32>>(),
        TypeId::of::<HipView<'static, f32>>()
    );
    assert_eq!(
        TypeId::of::<CudaViewMut<'static, f32>>(),
        TypeId::of::<HipViewMut<'static, f32>>()
    );
    assert_eq!(TypeId::of::<CUstream>(), TypeId::of::<hipStream_t>());
    assert_eq!(TypeId::of::<CUresult>(), TypeId::of::<hipError_t>());
    let default_stream: CUstream = cudarc::driver::result::stream::null();
    assert!(default_stream.is_null());
    assert_eq!(
        TypeId::of::<CUmemAllocationHandleType>(),
        TypeId::of::<hipMemAllocationHandleType>()
    );

    // Translated `CUdeviceptr`: integer alias matching pointer size and alignment.
    assert_eq!(
        TypeId::of::<CUdeviceptr>(),
        TypeId::of::<core::ffi::c_ulonglong>()
    );
    assert_eq!(size_of::<CUdeviceptr>(), 8);
    assert_eq!(size_of::<CUdeviceptr>(), size_of::<hipDeviceptr_t>());
    assert_eq!(align_of::<CUdeviceptr>(), align_of::<hipDeviceptr_t>());

    // Generated translated wrappers take `CUdeviceptr` / `*mut CUdeviceptr`.
    let _: unsafe fn(*mut CUdeviceptr, usize) -> CUresult = cuMemAlloc_v2;
    let _: unsafe fn(CUdeviceptr) -> CUresult = cuMemFree_v2;
    let _: unsafe fn(CUdeviceptr, *const core::ffi::c_void, usize, CUstream) -> CUresult =
        cuMemcpyHtoDAsync_v2;

    // Renamed associated constants.
    assert_eq!(CUresult::CUDA_SUCCESS, hipError_t::hipSuccess);
    assert_eq!(
        CUresult::CUDA_ERROR_INVALID_VALUE,
        hipError_t::hipErrorInvalidValue
    );
    assert!(CUresult::CUDA_SUCCESS.result().is_ok());
    assert!(CUresult::CUDA_ERROR_INVALID_VALUE.result().is_err());

    // Rebuilt flag enums (`#[repr(u32)]`).
    assert_eq!(CUevent_flags::CU_EVENT_DEFAULT as u32, hipEventDefault);
    assert_eq!(
        CUevent_flags::CU_EVENT_DISABLE_TIMING as u32,
        hipEventDisableTiming
    );
    assert_eq!(
        CUevent_wait_flags::CU_EVENT_WAIT_DEFAULT as u32,
        hipEventWaitDefault
    );

    // Rebuilt bitfield newtype (`CUgraphInstantiate_flags`) supports bitwise ops.
    let mut gflags = CUgraphInstantiate_flags::CUDA_GRAPH_INSTANTIATE_FLAG_AUTO_FREE_ON_LAUNCH
        | CUgraphInstantiate_flags::CUDA_GRAPH_INSTANTIATE_FLAG_UPLOAD;
    assert_eq!(gflags.0, 1 | 2);
    gflags |= CUgraphInstantiate_flags::CUDA_GRAPH_INSTANTIATE_FLAG_DEVICE_LAUNCH;
    assert_eq!(gflags.0, 1 | 2 | 4);
    gflags &= CUgraphInstantiate_flags::CUDA_GRAPH_INSTANTIATE_FLAG_UPLOAD;
    assert_eq!(
        gflags,
        CUgraphInstantiate_flags::CUDA_GRAPH_INSTANTIATE_FLAG_UPLOAD
    );

    // Aliased bitfield newtype (`CUmemAllocationHandleType`) with renamed consts.
    let hflags = CUmemAllocationHandleType::CU_MEM_HANDLE_TYPE_POSIX_FILE_DESCRIPTOR
        | CUmemAllocationHandleType::CU_MEM_HANDLE_TYPE_WIN32;
    assert_eq!(hflags.0, 1 | 2);

    // Associated constants on an aliased enum, each gated to the nodes HIP has it on.
    let attr = cudarc::driver::sys::CUdevice_attribute::CU_DEVICE_ATTRIBUTE_MULTIPROCESSOR_COUNT;
    assert_eq!(
        attr,
        hiprc::hip::sys::hipDeviceAttribute_t::hipDeviceAttributeMultiprocessorCount
    );
    let launch = cudarc::driver::sys::CUlaunchAttributeID::CU_LAUNCH_ATTRIBUTE_COOPERATIVE;
    assert_eq!(
        launch,
        hiprc::hip::sys::hipLaunchAttributeID::hipLaunchAttributeCooperative
    );
}

// `cuGraphMemFreeNodeGetParams` takes `*mut CUdeviceptr` in cudarc and
// `*mut c_void` in hiprc: the generated wrapper casts and keeps the cudarc shape.
#[cfg(all(
    feature = "hip",
    any(
        feature = "rocm-07020",
        feature = "rocm-07140",
        feature = "rocm-10000",
        feature = "rocm-10010",
        feature = "rocm-10020",
        feature = "dtk-26100"
    )
))]
#[test]
fn deviceptr_out_parameter_is_wrapped() {
    use cudarc::driver::sys::{CUdeviceptr, CUresult, cuGraphMemFreeNodeGetParams};
    use hiprc::hip::sys::hipGraphNode_t;

    let _: unsafe fn(hipGraphNode_t, *mut CUdeviceptr) -> CUresult = cuGraphMemFreeNodeGetParams;
}

#[cfg(feature = "hip")]
#[test]
fn runtime_renamed_constants_match_hip() {
    use cudarc::runtime::sys::cudaError_t;
    use hiprc::hip::sys::hipError_t;

    assert_eq!(TypeId::of::<cudaError_t>(), TypeId::of::<hipError_t>());
    assert_eq!(cudaError_t::cudaSuccess, hipError_t::hipSuccess);
}

#[cfg(feature = "hipblas")]
#[test]
fn cublas_type_identities_and_constants() {
    use cudarc::cublas::result::CublasError;
    use cudarc::cublas::safe::CudaBlas;
    use cudarc::cublas::sys::cublasOperation_t;
    use hiprc::hipblas::result::HipblasError;
    use hiprc::hipblas::safe::HipBlas;
    use hiprc::hipblas::sys::hipblasOperation_t;

    assert_eq!(TypeId::of::<CudaBlas>(), TypeId::of::<HipBlas>());
    assert_eq!(TypeId::of::<CublasError>(), TypeId::of::<HipblasError>());
    assert_eq!(
        cublasOperation_t::CUBLAS_OP_N,
        hipblasOperation_t::HIPBLAS_OP_N
    );
    assert_eq!(
        cublasOperation_t::CUBLAS_OP_T,
        hipblasOperation_t::HIPBLAS_OP_T
    );
}

#[cfg(feature = "hipblaslt")]
#[test]
fn cublaslt_type_identities() {
    use cudarc::cublaslt::result::CublasError;
    use cudarc::cublaslt::safe::CudaBlasLT;
    use hiprc::hipblaslt::result::HipblasLtError;
    use hiprc::hipblaslt::safe::HipBlasLt;

    assert_eq!(TypeId::of::<CudaBlasLT>(), TypeId::of::<HipBlasLt>());
    assert_eq!(TypeId::of::<CublasError>(), TypeId::of::<HipblasLtError>());
}

#[cfg(feature = "hipsolver")]
#[test]
fn cusolver_type_identities() {
    use cudarc::cusolver::result::CusolverError;
    use cudarc::cusolver::safe::DnHandle;
    use hiprc::hipsolver::result::HipsolverError;
    use hiprc::hipsolver::safe::HipsolverHandle;

    assert_eq!(TypeId::of::<DnHandle>(), TypeId::of::<HipsolverHandle>());
    assert_eq!(
        TypeId::of::<CusolverError>(),
        TypeId::of::<HipsolverError>()
    );
}

#[cfg(feature = "hipsparse")]
#[test]
fn cusparse_type_identities() {
    use cudarc::cusparse::result::CusparseError;
    use hiprc::hipsparse::result::HipsparseError;

    assert_eq!(
        TypeId::of::<CusparseError>(),
        TypeId::of::<HipsparseError>()
    );
}

#[cfg(feature = "hiprand")]
#[test]
fn curand_type_identities() {
    use cudarc::curand::result::CurandError;
    use cudarc::curand::safe::CudaRng;
    use hiprc::hiprand::result::HiprandError;
    use hiprc::hiprand::safe::HipRand;

    assert_eq!(TypeId::of::<CudaRng>(), TypeId::of::<HipRand>());
    assert_eq!(TypeId::of::<CurandError>(), TypeId::of::<HiprandError>());
}

#[cfg(feature = "hipfft")]
#[test]
fn cufft_type_identities() {
    use cudarc::cufft::result::CufftError;
    use cudarc::cufft::safe::CudaFft;
    use hiprc::hipfft::result::HipfftError;
    use hiprc::hipfft::safe::HipFft;

    assert_eq!(TypeId::of::<CudaFft>(), TypeId::of::<HipFft>());
    assert_eq!(TypeId::of::<CufftError>(), TypeId::of::<HipfftError>());
}

#[cfg(feature = "hiptensor")]
#[test]
fn cutensor_type_identities_and_constants() {
    use cudarc::cutensor::result::CutensorError;
    use cudarc::cutensor::sys::cudaDataType_t;
    use hiprc::hiptensor::result::HiptensorError;
    use hiprc::hiptensor::sys::hiptensorDataType_t;

    assert_eq!(
        TypeId::of::<CutensorError>(),
        TypeId::of::<HiptensorError>()
    );
    assert_eq!(
        cudaDataType_t::CUDA_R_32F,
        hiptensorDataType_t::HIPTENSOR_R_32F
    );
}

#[cfg(feature = "hiprtc")]
#[test]
fn nvrtc_type_identities_and_constants() {
    use cudarc::nvrtc::result::NvrtcError;
    use cudarc::nvrtc::safe::Ptx;
    use cudarc::nvrtc::sys::nvrtcResult;
    use hiprc::hip::safe::CodeObject;
    use hiprc::hiprtc::result::HipRtcError;
    use hiprc::hiprtc::sys::hiprtcResult;

    assert_eq!(TypeId::of::<Ptx>(), TypeId::of::<CodeObject>());
    assert_eq!(TypeId::of::<NvrtcError>(), TypeId::of::<HipRtcError>());
    assert_eq!(nvrtcResult::NVRTC_SUCCESS, hiprtcResult::HIPRTC_SUCCESS);
    assert!(nvrtcResult::NVRTC_SUCCESS.result().is_ok());

    // cudarc's `Ptx` conveniences are inherent on `CodeObject`, not compat adapters.
    let src = Ptx::from_src("extern \"C\" __global__ void k() {}");
    assert!(src.as_bytes().is_none());
    assert_eq!(src.to_src(), "extern \"C\" __global__ void k() {}");
    assert_eq!(Ptx::from_binary(vec![1, 2]).as_bytes(), Some(&[1u8, 2][..]));
    assert!(Ptx::from_file("missing.co").as_bytes().is_none());

    let opts: cudarc::nvrtc::safe::CompileOptions = Default::default();
    assert_ne!(
        opts,
        cudarc::nvrtc::safe::CompileOptions {
            name: Some("k".into()),
            ..Default::default()
        }
    );
}

#[cfg(feature = "rccl")]
#[test]
fn nccl_type_identities() {
    use cudarc::nccl::result::NcclError;
    use cudarc::nccl::safe::Comm;

    assert_eq!(
        TypeId::of::<Comm>(),
        TypeId::of::<hiprc::rccl::safe::Comm>()
    );
    assert_eq!(
        TypeId::of::<NcclError>(),
        TypeId::of::<hiprc::rccl::result::NcclError>()
    );
}
