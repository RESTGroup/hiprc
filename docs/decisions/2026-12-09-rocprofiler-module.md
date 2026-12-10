# 2026-12-09 — rocprofiler-sdk module: generated result tier, tool-mode limits

Status: accepted. Implements the `rocprofiler` row of the
[module inventory](2026-12-09-module-inventory.md); the tier follows
[2026-12-09 Generated result tier](2026-12-09-generated-result-tier.md).
Amended by
[2026-12-10 Review-driven FFI fixes](2026-12-10-review-driven-ffi-fixes.md):
the feature now depends on `hip`, `hipfile`, `rccl`, and `roctx` because its
sys layer re-exports their types.

## Context

- rocprofiler-sdk is the AMD counterpart to CUPTI: the collection tier that
  profiling tools (rocprof, Omniperf, omnitrace) are built on. It exists
  from ROCm 7.14 (mainline `rocprofiler-dev`; Radeon `amdrocm-profiler-base`
  for roctracer-era headers). ~57 bound entry points returning
  `rocprofiler_status_t`, plus hundreds of callback/variant struct types.
- The library-side obligation is roctx annotation (already a module); the
  collection tier belongs to tooling. A library that self-instruments with
  a profiler context cannot be profiled by external `rocprof` — one
  configuration lock per process. The user chose to bind it anyway for
  future in-process metrics work.
- Context creation fails with `CONFIGURATION_LOCKED` outside the SDK's tool
  launcher environment; passive queries (version, agent enumeration) work
  in any process.
- The SDK headers pull `hsakmt/` and `hsa/` as include dependencies; both
  ship in rocm-dev (mainline) and amdrocm-core-dev (Radeon channel) and are
  now part of the snapshots.

## Decision

- `rocprofiler = []` (no `hip` dependency: process-level instrumentation,
  not HIP-device work), opt-in, gated to ROCm 7.14+ by header availability.
- sys + generated result, no safe layer. The callback/buffer/service model
  stays at the result level; a safe layer only makes sense together with a
  concrete in-process metrics feature.
- Reused types: none (the SDK is self-contained apart from hsakmt/hsa, whose
  declarations are excluded by the `rocprofiler` allowlists).

## Consequences

- CPU tests cover version + agent enumeration (passive) and skip context
  creation outside tool mode; a rocprof-driven session can extend them.
- `hip::sys` consumers do not get the SDK transitively; the feature is
  strictly opt-in.
