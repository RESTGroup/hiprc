# 2026-12-09 — hipSPARSELt module: result level, no cudarc counterpart

Status: accepted. Implements the `hipsparselt` row of the
[module inventory](2026-12-09-module-inventory.md). Superseded in part
2026-12-10: feature closure now makes `hipsparselt` depend on `hipsparse`;
see [DTK family follow-ups](2026-12-10-dtk-family-followups.md).

## Context

- hipSPARSELt (structured 50%-sparsity matmul) ships in every supported ROCm
  release; there is no cudarc counterpart, so there is no parity oracle and
  no `safe` tier. The header includes `hipsparse/hipsparse.h` for operand
  enums, and ships alongside `hipsparselt-dev` (mainline) /
  `amdrocm-sparse-dev` (Radeon channels) — the same package that carries the
  `hipsparse` headers, which are now part of every snapshot as an include
  dependency.
- The handle and descriptor types are inline opaque structs (not pointers):
  11 KB before ROCm 10.1, 512 bytes align-16 from 10.1, version-gated by the
  generator's union.
- The SpMMA pipeline (prune, compress, matmul) is CDNA-only upstream. On the
  local gfx1201 the library returns `HIPSPARSE_STATUS_NOT_SUPPORTED` at
  prune; the version/query surface works everywhere.
- The 7.0-era hip headers (fp8, bf16 warp-sync builtins) break the C++17
  bindgen parse; the generator now disables those blocks
  (`HIP_DISABLE_WARP_SYNC_BUILTINS`, fp8 include-guard define).

## Decision

- Tier: `sys` + `result` only. Wrappers cover the lifecycle and operation
  surface; query and legacy entry points remain `sys`-only. Handle,
  descriptor, plan, and algorithm lifetimes stay with the caller.
- `hipsparselt = ["hip"]` is opt-in, no ABI-node floor (the header exists
  across 6.4–10.2). The version-gated inline struct shapes stay inside `sys`.
- Descriptor-taking wrappers use Rust references (`&T`) for initialized
  descriptors and raw `*mut` for out-params that the C API initializes; a
  later `hipsparse` module will take ownership of the `hipsparse*` enums
  currently emitted here.

## Consequences

- The GPU test runs the version surface everywhere and the prune →
  prune-check pipeline only where the library supports it (CDNA); unsupported
  devices skip with the status message.
- `hipsparse` headers in snapshots are a prerequisite for the later
  `hipsparse` module.
