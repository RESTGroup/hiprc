# 2026-12-09 — Module inventory amendment: hipTensor

Status: accepted. Amends the module set in
[2026-10-19 Initial design](2026-10-19-initial-design.md), which recorded
hipTensor (the cuTENSOR counterpart) as having no HIP equivalent and therefore
permanently out of scope.

## Context

The initial design's module survey predates the current ROCm libraries:

- hipTensor now ships a C API. The library predates it: the 1.x line and
  hipTensor 2.0.0 are C++-only (`.hpp`); ROCm 6.4 ships 1.5.0 and ROCm 7.0
  ships 2.0.0. ROCm 7.2 ships 2.2.0, which adds `hiptensor.h` and
  `hiptensor_types.h`; hipTensor 2.3.0 (ROCm 7.14) adds trinary contraction,
  and 2.4.0 (ROCm 10.x) keeps the same C function set.
- The C API exposes the cuTENSOR-2.x-shaped pipeline (handle, tensor and
  operation descriptors, plan preference, plan, workspace estimate, execute)
  for contraction, trinary contraction (2.3+), reduction, permutation, and
  elementwise binary/trinary operations, plus plan and kernel cache
  management.
- cudarc has a `cutensor` module (`sys` + `result`, no `safe` layer), and
  rstsr-cuda consumes it: `cutensor_wrap` drives einsum through
  `cudarc::cutensor::sys`. The HIP counterpart therefore has a concrete
  consumer rather than being a completeness goal.
- hipDNN now ships headers and `libhipdnn_backend.so`, but its public frontend
  is C++; MIOpen remains the C-API route. hipDNN stays out of the FFI module
  set.

## Decision

- Add `hiptensor` to the module inventory as the cuTENSOR counterpart.
  - Tier: `sys` + `result` first, matching cudarc's tier. A `safe` layer is a
    later extension only if a consumer needs one.
  - Availability: only where `hiptensor.h` exists, that is `rocm-07020` and
    later. The module must not compile against `rocm-06040` or `rocm-07000`.
  - `hiptensorContractTrinary` and `hiptensorCreateContractionTrinary` gate to
    `rocm-07140` and later (hipTensor 2.3.0+).
  - Dynamic-loading candidates: `libhiptensor.so.0`, then `libhiptensor.so`.
- Module inventory after this amendment:

| hiprc | cudarc | target tier | status |
| --- | --- | --- | --- |
| `hip` | `driver` + `runtime` | safe | implemented |
| `hiprtc` | `nvrtc` | safe | implemented |
| `hipblas` | `cublas` | safe | implemented |
| `hipblaslt` | `cublaslt` | safe | implemented |
| `hiprand` | `curand` | safe | implemented |
| `hipfft` | `cufft` | safe | implemented |
| `hipsparse` | `cusparse` | result | implemented |
| `hipsparselt` | — | result | implemented |
| `hipsolver` | `cusolver` | result + thin safe handles | implemented |
| `hiptensor` | `cutensor` | result | implemented |
| `miopen` | `cudnn` | safe | result implemented |
| `rccl` | `nccl` | safe | implemented |
| `roctx` | `nvtx` | safe | implemented |
| `rocprofiler` | `cupti` | sys + result | planned |
| `hipfile` | `cufile` | sys + result | implemented |
| `rocblas` | — (native under `hipblas`) | result | implemented |
| `rocsolver` | — (native under `hipsolver`) | result | implemented |

- `cusolverMg` remains permanently out: HIP has no counterpart.

## hipTensor availability

| ROCm | hipTensor | `hiptensor.h` | notes |
| --- | --- | --- | --- |
| 6.4 | 1.5.0 | no | C++ `.hpp` only |
| 7.0–7.1 | 2.0.0 | no | 2.x API, C++ `.hpp` only |
| 7.2 | 2.2.0 | yes | first C API; no trinary contraction |
| 7.14 | 2.3.0 | yes | trinary contraction added |
| 10.0–10.2 | 2.4.0 | yes | same C functions as 2.3 |

Checked against the `hiptensor-dev` and `amdrocm-hiptensor-dev` packages for
6.4.4, 7.0.2, 7.2.2, 7.14, 10.0, 10.1, and 10.2.

## Consequences

- `hiptensor` is not a 0.1 module: the crate floor stays at ROCm 6.4, but the
  module starts at 7.2. Pairing the feature with an older ABI node must fail
  at build time, not at `dlopen`.
- Binding snapshots must add hipTensor from 7.2 onward: mainline repositories
  ship `hiptensor-dev<release>`, Radeon channels ship
  `amdrocm-hiptensor-dev<minor>`.
- rstsr's `cutensor_wrap` is a safe wrapper over `cudarc::cutensor::sys` that
  mirrors this API, so an AMD port can be translated against `hiptensor::sys`
  and hiprc's thin `result` tier, without a safe layer in hiprc.
