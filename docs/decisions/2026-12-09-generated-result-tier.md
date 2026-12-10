# 2026-12-09 — Generated result tier for large libraries

Status: accepted. Amends the three-level module structure in
[2026-10-19 Initial design](2026-10-19-initial-design.md) for modules whose
`result` surface is mechanical.

## Context

- hipSOLVER exposes 580 result wrappers, and every one returns the same status
  code; hipSPARSE and the native roc* layers follow the same shape. Hand
  writing thousands of one-line wrappers that map a status to `Result` adds
  no information and cannot stay in sync with the generated `sys`.
- The merge already parses the merged `sys` with `syn`, so the same parse
  yields every entry point's name, cfg gate, signature, and return type.
- cudarc hand-writes its `cusolver` result layer, but at a fraction of the
  surface (their cusolver binds a curated subset).

## Decision

- `ModuleConfig::result_status_type` opts a module into a **generated**
  `result.rs`: one wrapper per `sys` entry point, same name and signature,
  the status return mapped to `HipsolverResult<()>`; non-status returns pass
  through unchanged. The file header marks it generated and must not be
  hand-edited.
- The generated file carries the module's error type (status enum name
  parsed from `sys`, `SUCCESS` variant detected by name, per-variant
  `description()`), a crate-private `StatusExt`, and the wrapper bodies call
  through the qualified `sys::` path so identically named entry points never
  shadow the glob import of reused types.
- Hand-written `result.rs` files (hip, hiprtc, hipblas, hipblaslt, hipfft,
  hiprand, hiptensor, hipsparselt, hipfile, roctx) remain the norm for small
  modules: generation is for uniform-status libraries only.
- The `hipsolver` safe tier is thin handles only
  (`HipsolverHandle::new/stream/set_stream`), mirroring cudarc's `cusolver`
  tier; the routine surface stays at the generated `result` level where
  callers query and supply workspace sizes.
- `hipsolver = ["hip", "hipblas", "hipblaslt"]`: the sys layer reuses the
  hipBLAS fill/diag/side/operation enums, so the features must be on.

## Consequences

- Wrapper docs are one line pointing at `sys`; richer per-routine
  documentation would require parsing the header comments — deferred until a
  consumer asks.
- hipsparse and the native roc* modules will reuse the same mechanism.
- A hand edit to `src/hipsolver/result.rs` will be overwritten by the next
  generation run; durable changes go through the generator.
