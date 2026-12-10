# 2026-12-09 — hipSOLVER module: generated result tier, thin handle

Status: accepted. Implements the `hipsolver` row of the
[module inventory](2026-12-09-module-inventory.md); the tier follows
[2026-12-09 Generated result tier](2026-12-09-generated-result-tier.md).

## Context

- hipSOLVER ships in every supported ROCm release: `hipsolver-dev` (mainline)
  and `amdrocm-solver-dev` (Radeon channels). The header splits into types,
  dense, 64-bit-integer (`hipsolverDnX*`), refactor, and sparse surfaces,
  added at different ROCm versions — the generator's
  header-history gating covers them (63 items gate to ROCm 10.2, 19 to 10.1,
  11 to 7.14, and so on).
- 580 result wrappers, all returning `hipsolverStatus_t`; the cusolver-shaped
  workspace-query + supplied-workspace idiom means callers keep allocation
  control, so a safe layer above the routine surface would only hide knobs.
- The header reuses hipBLAS enums (fill/diag/side/operation) and hip complex
  types; `hipsolver` therefore depends on `hipblas` and `hipblaslt` for the
  shared type identity.

## Decision

- `sys` + generated `result` + thin safe handle (`HipsolverHandle`).
- `hipsolver = ["hip", "hipblas", "hipblaslt"]`, opt-in, no ABI-node floor.
- GPU test: `dpotrf_bufferSize` → `dpotrf` → `dpotrs` on a host-factored SPD
  system with an exact solution.

## Consequences

- rstsr's CUDA cusolver usage (potrf/syevd/sygvd) can translate against
  `hipsolver::result` mechanically; the cuSOLVER machine-layer idioms (info
  on device, workspace queries) map one to one.
- The 64-bit-integer and sparse surfaces are wrapped at the result level only;
  higher-level wrappers come later with consumer demand.
