# 2026-12-09 — hipSPARSE module: generated result tier, no safe layer

Status: accepted. Implements the `hipsparse` row of the
[module inventory](2026-12-09-module-inventory.md); the tier follows
[2026-12-09 Generated result tier](2026-12-09-generated-result-tier.md).

## Context

- hipSPARSE ships in every supported ROCm release (`hipsparse-dev` mainline,
  `amdrocm-sparse-dev` Radeon channels); the headers are already part of
  every snapshot as hipsparselt's include dependency.
- The surface mirrors cusparse's generic API: 558 entry points returning
  `hipsparseStatus_t`, spanning generic sparse-dense operations (SpMV, SpMM,
  dot, axpby, gather/scatter/rot), sparse-sparse and sparse-dense
  conversions, preconditioners, dense-to-sparse and sparse-to-dense
  conversions, and the legacy API.
- cudarc's cusparse is `sys` + `result` with no safe layer.

## Decision

- `sys` + generated `result` (the result-tier generator's second user), no
  safe layer, matching cudarc. `hipsparse = ["hip"]`, opt-in, no ABI-node
  floor. Descriptors, matrices, and buffers stay with the caller.
- Reused types from `hip::sys`: streams, `hipDataType`, complex vectors,
  opaque arrays.

## Consequences

- Numeric verification of generic SpMV on the local install is pending: the
  library returns `INVALID_VALUE` for the probed descriptor combination on
  gfx1201 (see tmp-record). The module surface compiles and the create/query
  paths succeed; CDNA hardware or a diagnostic pass can settle it.
- A future safe layer (RAII descriptors) can be added without touching the
  generated files.
