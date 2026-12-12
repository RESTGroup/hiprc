//! Compile-time and runtime checks for normalized FFI layouts and bitfield enums.

#[cfg(feature = "hip")]
#[test]
fn hip_vector_types_have_portable_c_layout() {
    use core::mem::{align_of, offset_of, size_of};
    use hiprc::hip::sys::{double2, float2, hipDoubleComplex, hipFloatComplex};

    assert_eq!(size_of::<float2>(), 8);
    assert_eq!(align_of::<float2>(), 8);
    assert_eq!(offset_of!(float2, x), 0);
    assert_eq!(offset_of!(float2, y), 4);

    assert_eq!(size_of::<double2>(), 16);
    assert_eq!(align_of::<double2>(), 16);
    assert_eq!(offset_of!(double2, x), 0);
    assert_eq!(offset_of!(double2, y), 8);

    let f: hipFloatComplex = float2 { x: 1.5, y: -2.5 };
    assert_eq!((f.x, f.y), (1.5, -2.5));

    let d: hipDoubleComplex = double2 { x: 3.25, y: -4.75 };
    assert_eq!((d.x, d.y), (3.25, -4.75));
    assert_eq!(double2::new(3.25, -4.75), d);
    assert_eq!((d.x(), d.y()), (3.25, -4.75));
    assert_eq!(double2::default(), double2 { x: 0.0, y: 0.0 });
}

#[cfg(feature = "hip")]
#[test]
fn hip_mem_allocation_handle_type_is_bitfield() {
    use core::mem::size_of;
    use hiprc::hip::sys::hipMemAllocationHandleType;

    assert_eq!(size_of::<hipMemAllocationHandleType>(), 4);
    let mut flags = hipMemAllocationHandleType::hipMemHandleTypePosixFileDescriptor
        | hipMemAllocationHandleType::hipMemHandleTypeWin32;
    assert_eq!(flags.0, 1 | 2);
    flags |= hipMemAllocationHandleType::hipMemHandleTypeWin32Kmt;
    assert_eq!(flags.0, 1 | 2 | 4);
    flags &= hipMemAllocationHandleType::hipMemHandleTypePosixFileDescriptor;
    assert_eq!(
        flags,
        hipMemAllocationHandleType::hipMemHandleTypePosixFileDescriptor
    );
}

#[cfg(feature = "hipblas")]
#[test]
fn hipblas_gemm_flags_is_bitfield() {
    use core::mem::size_of;
    use hiprc::hipblas::sys::hipblasGemmFlags_t;

    assert_eq!(size_of::<hipblasGemmFlags_t>(), 4);
    let flags = hipblasGemmFlags_t::HIPBLAS_GEMM_FLAGS_USE_CU_EFFICIENCY
        | hipblasGemmFlags_t::HIPBLAS_GEMM_FLAGS_FP16_ALT_IMPL;
    assert_eq!(flags.0, 2 | 4);
    assert_eq!(
        flags & hipblasGemmFlags_t::HIPBLAS_GEMM_FLAGS_FP16_ALT_IMPL,
        hipblasGemmFlags_t::HIPBLAS_GEMM_FLAGS_FP16_ALT_IMPL
    );
}

#[cfg(feature = "hiprand")]
#[test]
fn hiprand_half_is_copy_and_two_bytes() {
    use core::mem::{align_of, size_of};
    use hiprc::hiprand::sys::{__half, half};

    fn assert_copy<T: Copy + Clone>() {}
    assert_copy::<__half>();
    assert_copy::<half>();
    assert_eq!(size_of::<__half>(), 2);
    assert_eq!(align_of::<__half>(), 2);

    let h = __half { __x: 0x3c00 };
    let copy = h;
    assert_eq!(h.__x, copy.__x);
}

#[cfg(feature = "rocprofiler")]
#[test]
fn rocprofiler_uint3_and_nccl_config_v22800_layout() {
    use core::mem::{align_of, size_of};
    use hiprc::rocprofiler::sys::{ncclConfig_t, ncclConfig_v22800, uint3};

    assert_eq!(size_of::<uint3>(), 12);
    assert_eq!(align_of::<uint3>(), 4);
    let v = uint3 { x: 1, y: 2, z: 3 };
    assert_eq!((v.x, v.y, v.z), (1, 2, 3));

    // rocprofiler-sdk bundles ncclConfig_v22800, which extends rccl's v22700.
    let cfg: ncclConfig_t = unsafe { core::mem::zeroed() };
    let _: ncclConfig_v22800 = cfg;
    assert_eq!(cfg.numRmaCtx, 0);
    assert!(size_of::<ncclConfig_t>() > size_of::<hiprc::rccl::sys::ncclConfig_t>());
}
