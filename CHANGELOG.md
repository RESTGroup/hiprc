# Changelog

All notable changes to this project will be documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.1] - 2026-12-11

### Added

- DTK (Hygon DCU Toolkit) support as a second ABI family: `dtk-25040`,
  `dtk-26040`, and `dtk-26100` features, with DTK header snapshots and
  build-time detection (`HIPRC_DTK_VERSION`, `HIPRC_DTK_ROOT`, `/opt/dtk-*`);
  automatically detected roots are accepted only when they match the selected
  node.
- DTK bindings for `hip`, `hiprtc`, `hipblas`, `hipblaslt`, `hipfft`,
  `hiprand`, `hipsolver`, `hipsparse`, `rocblas`, `rocsolver`, `miopen`,
  `rccl`, and `roctx` on all three nodes. hipTensor, hipFile, hipSPARSELt, and
  rocprofiler-sdk are rejected for every DTK node.
- `hip::result::DeviceProperties` selects `hipDeviceProp_t_v2` on DTK and
  `hipDeviceProp_tR0600` on ROCm; `ABI_FAMILY` reports the active family.
- DTK builds honor `HIPRC_DTK_LIB_PATH` for runtime library lookup and never
  mix ROCm link roots. Unversioned DTK sonames are tried first so a ROCm
  `libamdhip64.so.7` cannot be loaded instead, and DTK's C++-mangled surface
  object exports are resolved through bindgen's `#[link_name]`.

### Changed

- ABI feature names and the registry are shared across two families; enabling
  more than one `rocm-*` or `dtk-*` feature is now a build error.
- `hipsparse` owns the shared sparse operand enums; `hipsparselt` reuses them.
  `hipsparse` no longer pulls in `hipsparselt` (`hipsparselt` now depends on
  `hipsparse`).
- DTK 25.04/26.04 hipBLAS `GemmEx`/`GemmStridedBatchedEx` wrappers convert the
  public `hipDataType`/`hipblasComputeType_t` arguments to the legacy
  `hipblasDatatype_t` these releases declare; hipRAND `set_ordering` is gated
  off for DTK 25.04, which lacks the symbol.
- `scripts/fetch-rocm-headers.sh --dtk` downloads the full DTK tarball instead
  of a 150 MiB prefix, extracts a curated set of public component include
  trees plus the archive's top-level include, and caches the archive under
  `sources/dtk-<version>.tar.gz`.

## [0.1.0] - 2026-12-10

Initial release.

### Added

- HIP runtime safe wrappers (`hip`): contexts, streams, events, slices and
  views, modules and functions, graphs, and unified memory.
- `hip` safe-wrapper parity with cudarc for portable APIs: slice/view
  splitting, transmute and leak helpers, stream fork/join, cooperative
  launches, module globals, device limits/cache/UUID queries, event-tracking
  toggles, occupancy queries, unified-memory device/host trait
  implementations, and profiler control.
- hipRTC compilation with automatic device architecture selection (`hiprtc`).
- Safe wrappers for hipBLAS (`hipblas`), hipBLASLt (`hipblaslt`), and
  hipRAND (`hiprand`).
- hipFFT (`hipfft`, opt-in): `Complex32`/`Complex64` types, classic plan and
  execution wrappers for C2C, R2C/C2R, Z2Z, and D2Z/Z2D, batched `plan_many`,
  and result-level `hipfftXt` descriptors, callbacks, and multi-device plans.
  ROCm 10.1+ adds JIT-callback and extended work-area entry points.
- hipTensor (`hiptensor`, opt-in, ROCm 7.2+): result-level wrappers over the
  C API's contraction, trinary contraction (ROCm 7.14+), reduction,
  permutation, and elementwise pipelines, plus plan and kernel cache
  management. Enabling the feature with `rocm-06040` or `rocm-07000` is a
  build error. The `hiptensorLogger*` family stays `sys`-only; the
  `hiptensorLoggerSetFile` entry point is not bound because it requires the
  glibc `FILE` layout.
- ROCTX annotations (`roctx`, opt-in, standalone): marks, pushed ranges, and
  an RAII range guard over the legacy `roctracer/roctx.h` surface served by
  `libroctx64`, matching cudarc's `nvtx` tier.
- RCCL collectives (`rccl`, opt-in): communicator ids, per-rank communicators
  (`from_rank`, and `from_devices` through `ncclCommInitAll` to avoid the
  sequential-init deadlock), broadcast/reduce/reduce-scatter/all-gather/
  all-reduce/send/recv, custom reduction operators, and group guards, in
  cudarc's `nccl` shape.
- hipFile (`hipfile`, opt-in, ROCm 7.14+): result-level wrappers over the
  GPU IO driver, file-handle and buffer registration, stream registration,
  synchronous and asynchronous reads/writes, batch IO queues, configuration
  parameters, and statistics. Enabling the feature with `rocm-07020` or
  older is a build error.
- hipSPARSELt (`hipsparselt`, opt-in): result-level wrappers over handle,
  dense and structured-sparse descriptors, matmul descriptor, algorithm
  selection, plan, workspace, execution, compression, and pruning. The
  SpMMA pipeline is CDNA-only upstream; unsupported GPUs report
  `HIPSPARSE_STATUS_NOT_SUPPORTED`.
- hipSOLVER (`hipsolver`, opt-in): generated result wrappers over the full
  dense, 64-bit-integer (`hipsolverDnX*`), refactor, and sparse surfaces
  (status mapped to `Result`, version-gated per ROCm release), plus a thin
  safe `HipsolverHandle` with stream binding. `hipsolver` implies `hipblas` for the shared enums.
- hipSPARSE (`hipsparse`, opt-in): generated result wrappers over the full
  sparse surface (generic SpMM/SpMV, conversions, preconditioners, dense-to-
  sparse and sparse-to-dense), matching cudarc's sys + result tier. No safe
  layer.
- rocBLAS (`rocblas`, opt-in) and rocSOLVER (`rocsolver`, opt-in, depends on
  `rocblas`): generated result wrappers over the native backend surfaces
  (~1220 and ~1053 result wrappers); rocSOLVER reuses the rocBLAS handle and
  status types via the reuse table's prefix patterns.
- MIOpen (`miopen`, opt-in): generated result wrappers over the deep-learning
  primitive surface (~226 entry points: handles, tensor/convolution
  descriptors, operators, fusion). MIOpen diverges from cuDNN, so a safe
  layer is deferred; the generated surface lands first.
- rocprofiler-sdk (`rocprofiler`, opt-in, ROCm 7.14+): generated result
  wrappers over the profiling SDK surface (contexts, buffers, callback and
  buffer tracing services, counters, PC sampling, agent queries). Passive
  queries work in any process; context creation requires the SDK's tool
  launcher environment.
- ABI-node features `rocm-06040` through `rocm-10020`, with bindings
  generated from ROCm header snapshots.
- ROCm 10.2 bindings (`rocm-10020`): GPUDirect RDMA flush, per-device
  kernel attributes, library-to-module lookup, and module function
  enumeration.
- Dynamic loading (default) and dynamic linking modes.

### Changed

- Shared ROCm base types are generated once and re-exported from the owning
  module: `hip::sys` owns the stream and library handles, `hipDataType`, the
  complex/vector types, and the JIT enums; the new `hipblas_common` module
  owns `hipblasStatus_t`, `hipblasOperation_t`, and `hipblasComputeType_t`.
  Library `sys` paths remain valid, and cross-module handles no longer need
  casts.
- ABI-node features use arithmetic ROCm version codes (`major * 1000 + minor *
  10`, zero-padded to five digits): `rocm-07020` (ROCm 7.2, was
  `rocm-07200`), `rocm-10010` (10.1, was `rocm-10100`), and `rocm-10020`
  (10.2, was `rocm-10200`).
- `hiprtc` now enables `hip`, matching its existing use of the HIP runtime.
- `sys::hipblasStatus_t::result()` is no longer inherent; use
  `HipblasError(status).result()` or `HipblasLtError(status).result()`.
