//! Module definitions: headers, allowlists, and shared-library facts.

/// ABI-equivalent shape differences to rewrite in pre-7.0 bindings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreV7Rewrite {
    None,
    HipComplex,
    HipRuntime,
    HipRtc,
    HipBlasLtFp8,
}

/// Shared declarations re-exported from an owner module's `sys`.
pub struct Reuse {
    /// Module whose generated `sys` owns the declarations.
    pub owner: &'static str,
    /// Type names to strip from this module and re-export.
    pub types: &'static [&'static str],
}

pub struct ModuleConfig {
    pub name: &'static str,
    /// Header included by `src/<name>/sys/wrapper.h`.
    pub header: &'static str,
    pub allow_functions: &'static [&'static str],
    pub block_functions: &'static [&'static str],
    /// Type names blocked outright, for declarations that would drag
    /// platform-internal structs (glibc `FILE`) into the bindings.
    pub block_types: &'static [&'static str],
    /// C bitmask enum names to emit as `#[repr(transparent)]` bitfield newtypes
    /// instead of closed Rust enums.
    pub bitfield_enums: &'static [&'static str],
    pub allow_types: &'static [&'static str],
    pub allow_vars: &'static [&'static str],
    /// Logical library name used for runtime candidate lookup.
    pub logical_lib: &'static str,
    /// SONAME candidates, most specific first.
    pub sonames: &'static [&'static str],
    /// ABI-equivalent pre-7.0 shape rewrite.
    pub pre_v7_rewrite: PreV7Rewrite,
    /// Declarations owned by another module.
    pub reuse: &'static [Reuse],
    /// When set, `result.rs` is generated from `sys` with this status type;
    /// when empty, `result.rs` is hand-written.
    pub result_status_type: Option<&'static str>,
    /// Type names intentionally kept local to this module even when another
    /// module owns the same name (e.g. a vendored header with a newer layout).
    pub local_types: &'static [&'static str],
}

pub const MODULES: &[ModuleConfig] = &[
    ModuleConfig {
        name: "hip",
        header: "hip/hip_runtime_api.h",
        allow_functions: &["^hip.*"],
        allow_types: &["^hip.*", "^ihip.*", "^__hip.*"],
        allow_vars: &["^hip.*"],
        block_functions: &["^hip_impl_.*"],
        // Exclude C++ STL polyfill helpers pulled in by `^__hip.*`.
        block_types: &["^__hip_internal.*"],
        bitfield_enums: &["hipMemAllocationHandleType"],
        logical_lib: "amdhip64",
        sonames: &["libamdhip64.so.7", "libamdhip64.so.6", "libamdhip64.so"],
        pre_v7_rewrite: PreV7Rewrite::HipRuntime,
        result_status_type: None,
        local_types: &[],
        reuse: &[],
    },
    ModuleConfig {
        // `hipblas-common` has no functions, so the generator emits types only.
        // DTK ships no hipblas-common header and declares these enums inline in
        // hipblas.h, so bind the shared types from hipblas.h for both toolkits.
        name: "hipblas_common",
        header: "hipblas/hipblas.h",
        allow_functions: &[],
        allow_types: &[
            "hipblasStatus_t",
            "hipblasOperation_t",
            "hipblasComputeType_t",
        ],
        allow_vars: &[],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "hipblas_common",
        sonames: &[],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: None,
        local_types: &[],
        reuse: &[],
    },
    ModuleConfig {
        name: "hiprtc",
        header: "hip/hiprtc.h",
        allow_functions: &["^hiprtc.*"],
        allow_types: &["^hiprtc.*"],
        allow_vars: &["^hiprtc.*"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "hiprtc",
        sonames: &["libhiprtc.so.7", "libhiprtc.so.6", "libhiprtc.so"],
        pre_v7_rewrite: PreV7Rewrite::HipRtc,
        result_status_type: None,
        local_types: &[],
        reuse: &[Reuse {
            owner: "hip",
            types: &["hipJitOption", "hipJitInputType"],
        }],
    },
    ModuleConfig {
        name: "hipblas",
        header: "hipblas/hipblas.h",
        allow_functions: &["^hipblas.*"],
        allow_types: &["^hipblas.*"],
        allow_vars: &["^hipblas.*"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &["hipblasGemmFlags_t"],
        logical_lib: "hipblas",
        sonames: &["libhipblas.so.3", "libhipblas.so.2", "libhipblas.so"],
        pre_v7_rewrite: PreV7Rewrite::HipComplex,
        result_status_type: None,
        local_types: &[],
        reuse: &[
            Reuse {
                owner: "hip",
                types: &[
                    "hipStream_t",
                    "ihipStream_t",
                    "hipDataType",
                    "hipComplex",
                    "hipFloatComplex",
                    "hipDoubleComplex",
                    "float2",
                    "double2",
                ],
            },
            Reuse {
                owner: "hipblas_common",
                types: &[
                    "hipblasStatus_t",
                    "hipblasOperation_t",
                    "hipblasComputeType_t",
                ],
            },
        ],
    },
    ModuleConfig {
        name: "hipblaslt",
        header: "hipblaslt/hipblaslt.h",
        allow_functions: &["^hipblasLt.*"],
        allow_types: &["^hipblasLt.*", "^hipblaslt.*"],
        allow_vars: &["^hipblasLt.*", "^HIPBLASLT.*"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "hipblaslt",
        sonames: &["libhipblaslt.so.1", "libhipblaslt.so.0", "libhipblaslt.so"],
        pre_v7_rewrite: PreV7Rewrite::HipBlasLtFp8,
        result_status_type: None,
        local_types: &[],
        reuse: &[
            Reuse {
                owner: "hip",
                types: &["hipStream_t", "ihipStream_t", "hipDataType"],
            },
            Reuse {
                owner: "hipblas_common",
                types: &[
                    "hipblasStatus_t",
                    "hipblasOperation_t",
                    "hipblasComputeType_t",
                ],
            },
        ],
    },
    ModuleConfig {
        name: "hipfft",
        header: "hipfft/hipfft.h",
        allow_functions: &["^hipfft.*"],
        allow_types: &["^hipfft.*", "^hipLib.*", "^hipXt.*", "^hiplib.*"],
        allow_vars: &["^hipfft.*", "^HIPFFT.*", "^MAX_HIP.*"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "hipfft",
        sonames: &["libhipfft.so.0", "libhipfft.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: None,
        local_types: &[],
        reuse: &[Reuse {
            owner: "hip",
            types: &[
                "hipStream_t",
                "ihipStream_t",
                "hipDataType",
                "hipLibraryPropertyType",
                "hipComplex",
                "hipFloatComplex",
                "hipDoubleComplex",
                "float2",
                "double2",
                "hipLibrary_t",
                "ihipLibrary_t",
                "hipLibraryOption_e",
            ],
        }],
    },
    ModuleConfig {
        name: "hiprand",
        header: "hiprand/hiprand.h",
        allow_functions: &["^hiprand.*"],
        allow_types: &["^hiprand.*"],
        allow_vars: &["^hiprand.*"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "hiprand",
        sonames: &["libhiprand.so.1", "libhiprand.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: None,
        local_types: &[],
        reuse: &[Reuse {
            owner: "hip",
            types: &["hipStream_t", "ihipStream_t"],
        }],
    },
    ModuleConfig {
        // hipTensor ships a C API from ROCm 7.2 only; releases before that
        // carry no hiptensor header, so the module gates itself to
        // `rocm-07020` and newer snapshots.
        name: "hiptensor",
        header: "hiptensor/hiptensor.h",
        allow_functions: &["^hiptensor.*"],
        allow_types: &["^hiptensor.*"],
        allow_vars: &["^hiptensor.*", "^HIPTENSOR.*"],
        // `hiptensorLoggerSetFile(FILE*)` would pull the glibc `FILE` struct
        // into the bindings; `hiptensorLoggerOpenFile` covers file logging.
        block_functions: &["hiptensorLoggerSetFile"],
        block_types: &[
            "_IO_FILE",
            "FILE",
            "_IO_marker",
            "_IO_codecvt",
            "_IO_wide_data",
            "_IO_lock_t",
            "__off_t",
            "__off64_t",
            "__uint64_t",
        ],
        bitfield_enums: &[],
        logical_lib: "hiptensor",
        sonames: &["libhiptensor.so.0", "libhiptensor.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: None,
        local_types: &[],
        reuse: &[Reuse {
            owner: "hip",
            types: &["hipStream_t", "ihipStream_t"],
        }],
    },
    ModuleConfig {
        // The legacy `roctracer/roctx.h` surface is identical across every
        // supported ROCm release and served by libroctx64.
        name: "roctx",
        header: "roctracer/roctx.h",
        allow_functions: &["^roctx.*"],
        allow_types: &["^roctx.*"],
        allow_vars: &[],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "roctx64",
        sonames: &["libroctx64.so.4", "libroctx64.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: None,
        local_types: &[],
        reuse: &[],
    },
    ModuleConfig {
        // RCCL headers come from the mainline rccl-dev packages (6.4-7.2);
        // the Radeon channels ship none, so the bound surface is the 7.2-era
        // union of the NCCL 2.x ABI.
        name: "rccl",
        header: "rccl/rccl.h",
        allow_functions: &["^nccl[A-Z].*", "^nccl[^A-Z].*"],
        allow_types: &["^nccl.*"],
        allow_vars: &["^NCCL_[A-Z_]*$"],
        block_functions: &["^pnccl.*"],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "rccl",
        sonames: &["librccl.so.1", "librccl.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: None,
        local_types: &[],
        reuse: &[Reuse {
            owner: "hip",
            types: &["hipStream_t", "ihipStream_t"],
        }],
    },
    ModuleConfig {
        // hipFile ships from ROCm 7.14 only; the header installs flat at the
        // include root and the snapshot fetch copies it in.
        name: "hipfile",
        header: "hipfile.h",
        allow_functions: &["^hipFile[A-Z].*"],
        allow_types: &["^hipFile.*", "^hoff_t$"],
        allow_vars: &["^HIPFILE_[A-Z_]*$", "^HIP_FILE_[A-Z_]*$"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "hipfile",
        sonames: &["libhipfile.so.0", "libhipfile.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: None,
        local_types: &[],
        reuse: &[Reuse {
            owner: "hip",
            types: &["hipStream_t", "ihipStream_t", "hipError_t"],
        }],
    },
    ModuleConfig {
        // hipSPARSE matches cudarc's cusparse tier: sys + generated result,
        // no safe layer. hipsparse headers ship in every snapshot (they are
        // also an include dependency of hipsparselt.h).
        name: "hipsparse",
        header: "hipsparse/hipsparse.h",
        allow_functions: &["^hipsparse[A-Z].*"],
        allow_types: &["^hipsparse.*"],
        allow_vars: &["^HIPSPARSE_[A-Z_]*$"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "hipsparse",
        sonames: &["libhipsparse.so.4", "libhipsparse.so.3", "libhipsparse.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: Some("hipsparseStatus_t"),
        local_types: &[],
        reuse: &[Reuse {
            owner: "hip",
            types: &[
                "hipStream_t",
                "ihipStream_t",
                "hipDataType",
                "hipLibraryPropertyType",
                "float2",
                "double2",
                "hipComplex",
                "hipFloatComplex",
                "hipDoubleComplex",
            ],
        }],
    },
    ModuleConfig {
        // hipSPARSELt has no cudarc counterpart; the result tier covers the
        // structured-sparse matmul pipeline. Its header pulls a few hipSPARSE
        // enums, reused from the hipsparse module.
        name: "hipsparselt",
        header: "hipsparselt/hipsparselt.h",
        allow_functions: &["^hipsparseLt[A-Z].*"],
        allow_types: &["^hipsparseLt.*"],
        allow_vars: &["^HIPSPARSELT_[A-Z_]*$"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "hipsparselt",
        sonames: &["libhipsparselt.so.0", "libhipsparselt.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: None,
        local_types: &[],
        reuse: &[
            Reuse {
                owner: "hip",
                types: &[
                    "hipStream_t",
                    "ihipStream_t",
                    "hipDataType",
                    "hipLibraryPropertyType",
                ],
            },
            Reuse {
                // hipSPARSELt's header pulls the hipSPARSE operand enums;
                // hipsparse owns them and is generated first.
                owner: "hipsparse",
                types: &[
                    "hipsparseOperation_t",
                    "hipsparseOrder_t",
                    "hipsparseStatus_t",
                ],
            },
        ],
    },
    ModuleConfig {
        // hipSOLVER mirrors cusolver's tier: thin safe handles, everything
        // else at the result level. The dense64/refactor/sparse surfaces are
        // version-gated by the header history.
        name: "hipsolver",
        header: "hipsolver/hipsolver.h",
        allow_functions: &["^hipsolver[A-Z].*"],
        allow_types: &["^hipsolver.*"],
        allow_vars: &["^HIP_SOLVER_[A-Z_]*$", "^HIPSPARSE_[A-Z_]*$"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "hipsolver",
        sonames: &["libhipsolver.so.1", "libhipsolver.so.0", "libhipsolver.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        result_status_type: Some("hipsolverStatus_t"),
        local_types: &[],
        reuse: &[
            Reuse {
                owner: "hip",
                types: &[
                    "hipStream_t",
                    "ihipStream_t",
                    "float2",
                    "double2",
                    "hipDoubleComplex",
                    "hipFloatComplex",
                    "hipDataType",
                ],
            },
            Reuse {
                owner: "hipblas_common",
                types: &["hipblasOperation_t"],
            },
            Reuse {
                owner: "hipblas",
                types: &[
                    "hipblasDiagType_t",
                    "hipblasFillMode_t",
                    "hipblasSideMode_t",
                ],
            },
            Reuse {
                // The sparse surface references hipsparse descriptors; the
                // hipsparse module owns them. Wildcard entries fall back to
                // local emission when the owner does not declare the type.
                owner: "hipsparse",
                types: &["hipsparseMat*"],
            },
        ],
    },
    ModuleConfig {
        // rocBLAS is the native backend under hipblas; the native surface
        // (GEMM_ex-style APIs beyond the hipblas wrapper) is result-only.
        name: "rocblas",
        header: "rocblas/rocblas.h",
        allow_functions: &["^rocblas_[a-z].*"],
        allow_types: &["^rocblas.*"],
        allow_vars: &["^ROCBLAS_[A-Z_]*$", "^VERSION$"],
        // Variadic entry points cannot be exposed through a Rust `extern "C"`
        // wrapper; they are internal device-memory helpers driven by the C++
        // `rocblas_device_malloc.hpp` templates. Binding them without the
        // `...` list would be unsound, so they are excluded outright.
        block_functions: &[
            "rocblas_device_malloc_alloc",
            "rocblas_set_optimal_device_memory_size_impl",
        ],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "rocblas",
        sonames: &[
            "librocblas.so.5",
            "librocblas.so.4",
            "librocblas.so.0",
            "librocblas.so",
        ],
        pre_v7_rewrite: PreV7Rewrite::None,
        reuse: &[Reuse {
            owner: "hip",
            types: &["hipStream_t", "ihipStream_t", "hipEvent_t", "ihipEvent_t"],
        }],
        result_status_type: Some("rocblas_status"),
        local_types: &[],
    },
    ModuleConfig {
        // rocSOLVER is the native backend under hipsolver; result-only.
        name: "rocsolver",
        header: "rocsolver/rocsolver.h",
        allow_functions: &["^rocsolver_[a-z].*"],
        allow_types: &["^rocsolver.*", "^rocblas_[a-z].*"],
        allow_vars: &["^ROCSOLVER_[A-Z_]*$"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "rocsolver",
        sonames: &["librocsolver.so.0", "librocsolver.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        reuse: &[
            Reuse {
                owner: "hip",
                types: &["hipStream_t", "ihipStream_t"],
            },
            Reuse {
                owner: "rocblas",
                types: &["rocblas_*", "_rocblas_*"],
            },
        ],
        result_status_type: Some("rocsolver_status"),
        local_types: &[],
    },
    ModuleConfig {
        // MIOpen diverges from cuDNN: sys + generated result only for now;
        // a safe layer needs its own design (recorded in the ADR).
        name: "miopen",
        header: "miopen/miopen.h",
        allow_functions: &["^miopen[A-Z].*"],
        allow_types: &["^miopen.*"],
        allow_vars: &["^MIOPEN_[A-Z_]*$"],
        block_functions: &[],
        block_types: &[],
        bitfield_enums: &[],
        logical_lib: "MIOpen",
        sonames: &["libMIOpen.so.1", "libMIOpen.so"],
        pre_v7_rewrite: PreV7Rewrite::None,
        reuse: &[Reuse {
            owner: "hip",
            types: &["hipStream_t", "ihipStream_t"],
        }],
        result_status_type: Some("miopenStatus_t"),
        local_types: &[],
    },
    ModuleConfig {
        // rocprofiler-sdk is ROCm 7.14+ only; sys + generated result, no
        // cudarc counterpart, no hip dependency (process-level tracing).
        name: "rocprofiler",
        header: "rocprofiler-sdk/rocprofiler.h",
        allow_functions: &["^rocprofiler_[a-z].*"],
        allow_types: &["^rocprofiler.*"],
        block_types: &[],
        bitfield_enums: &[],
        allow_vars: &["^ROCPROFILER_[A-Z_]*$", "^ROCPROFILER_SDK_[A-Z_]*$"],
        block_functions: &[],
        logical_lib: "rocprofiler-sdk",
        sonames: &[
            "librocprofiler-sdk.so.4",
            "librocprofiler-sdk.so.1",
            "librocprofiler-sdk.so",
        ],
        pre_v7_rewrite: PreV7Rewrite::None,
        reuse: &[
            Reuse {
                // hipFile* types belong to the hipfile module; listed first
                // so the broad "hip*" claim below cannot shadow them.
                owner: "hipfile",
                types: &[
                    "hipFile*",
                    "hoff_t",
                    "off_t",
                    "sa_family_t",
                    "sockaddr",
                    "__off_t",
                    "__syscall_slong_t",
                    "__time_t",
                    "timespec",
                ],
            },
            Reuse {
                // RCCL datatypes appear in the collector tracing records;
                // the SDK's vendored nccl.h defines ncclConfig_v22800 (88 B)
                // while rccl binds ncclConfig_v22700 (72 B), so ncclConfig_t
                // stays local to rocprofiler.
                owner: "rccl",
                types: &[
                    "ncclDataType_t",
                    "ncclRedOp_t",
                    "ncclResult_t",
                    "ncclScalarResidence_t",
                    "ncclComm",
                    "ncclUniqueId",
                    "ncclComm_t",
                ],
            },
            Reuse {
                // The roctx interceptor records reference roctx ids.
                owner: "roctx",
                types: &["roctx*"],
            },
            Reuse {
                // Tracing records reference HIP runtime structures (HIP_ARRAY*
                // and friends); they are declared by the hip module.
                owner: "hip",
                types: &[
                    // HIP runtime structures referenced by the tracing records.
                    "HIP_*",
                    "HIPaddress_*",
                    "HIPprofiling_*",
                    "HIPfilter_*",
                    "HIPtexture_*",
                    "HIPresourcetype_*",
                    "HIPresourceViewFormat_*",
                    "HIP_RESOURCE_DESC_st__bindgen_ty_1",
                    "HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_1",
                    "HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_2",
                    "HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_3",
                    "HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_4",
                    "HIP_RESOURCE_DESC_st__bindgen_ty_1__bindgen_ty_5",
                    // hsakmt/hsa-flavored types have no owning module; the
                    // wildcard fallback keeps them local.
                    "HSA__bindgen_ty_*",
                    "__hip*",
                    "_hip*",
                    "dim3",
                    // glibc internals and time types leak through the SDK
                    // headers; hipfile owns the same set from its flat header.
                    // bindgen helper structs live in the hip module's sys.
                    "__Bindgen*",
                    // Everything else hip-prefixed in the tracing records,
                    // including the internal ihip structs and legacy
                    // texture/graphics names.
                    "hip*",
                    "ihip*",
                    "textureReference",
                ],
            },
        ],
        result_status_type: Some("rocprofiler_status_t"),
        local_types: &["ncclConfig_t"],
    },
];
