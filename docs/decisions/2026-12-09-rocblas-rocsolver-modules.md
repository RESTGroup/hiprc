# 2026-12-09 — rocBLAS and rocSOLVER modules: native backends, generated result

Status: accepted. Implements the `rocblas` and `rocsolver` rows of the
[module inventory](2026-12-09-module-inventory.md); tier follows
[2026-12-09 Generated result tier](2026-12-09-generated-result-tier.md).

## Context

- rocBLAS ships in every supported ROCm release (mainline `rocblas-dev`,
  Radeon `amdrocm-blas-dev`); rocSOLVER likewise (`rocsolver-dev`,
  `amdrocm-solver-dev`). Surfaces: ~1220 and ~1053 result wrappers, all
  returning the rocBLAS status code (`rocblas_status`, an alias of the
  `rocblas_status_` enum).
- cudarc has no cusparse-native/cusolver-native counterpart tier for these —
  the CUDA side reaches cuBLAS/cuSOLVER through cublas/cusolver only. The
  native backends matter for rocBLAS-only entry points (GEMM-ex-style APIs,
  extra batched routines) and as the type provider for rocSOLVER.

## Decision

- `rocblas = ["hip"]`, `rocsolver = ["hip", "rocblas"]`; both at sys +
  generated result, no safe layer.
- The reuse table grows **prefix patterns** (`"rocblas_*"`, `"_rocblas_*"`):
  rocSOLVER's header vendors the rocBLAS headers and emits hundreds of its
  types; exact-name reuse entries would be unmaintainable. A wildcard claim
  falls back to local emission when the owner does not declare the type
  (vendor copies can lag the owner snapshot).
- The result generator resolves the status type through aliases:
  `rocblas_status` (functions' return type) is `pub use`d from the
  `rocblas_status_` enum, and `rocsolver_status` from rocBLAS's
  `rocblas_status`; both map onto one `RocblasError`/`RocsolverError`.
- GPU tests: rocBLAS `dgemm` verified numerically; rocSOLVER `dpotrf` on a
  host-factored SPD system with unit-diagonal factor checks.

## Consequences

- The generated `rocblas/result.rs` and `rocsolver/result.rs` are large
  (~31k and ~26k lines) but mechanical; richer docs stay one line each.
- rstsr-cuda's cublas_wrap/cusolver_wrap parity work can consult these
  surfaces for the AMD side; higher-level safe wrappers come with consumer
  demand, not speculatively.
