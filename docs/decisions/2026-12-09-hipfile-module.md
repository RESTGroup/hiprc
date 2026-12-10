# 2026-12-09 — hipFile module: result level, ROCm 7.14 floor

Status: accepted. Implements the `hipfile` row of the
[module inventory](2026-12-09-module-inventory.md).

## Context

- hipFile ships in Radeon channels from ROCm 7.14
  (`amdrocm-hipfile-dev<minor>`); the mainline repositories carry no hipfile
  packages at all. The header installs flat as `include/hipfile.h` (not in a
  subdirectory) and includes `hip/hip_runtime_api.h`, so the module depends
  on `hip` and reuses `hipError_t` and stream handles.
- The API mirrors cuFile: driver open/close and properties, file-handle and
  buffer registration, stream registration, synchronous read/write
  (returning `ssize_t`), asynchronous read/write with in/out size/offset
  parameters, batch IO queues, configuration parameters, and statistics.
- The 7.14 and 10.x headers differ in the stats structures; the stats entry
  points only exist from ROCm 10.1.
- The local install has `libhipfile.so.0` but no GPU IO driver, so the
  driver-open path fails cleanly with `hipFileDriverNotInitialized`.

## Decision

- Tier: `sys` + `result`, a result-level subset of cudarc's `cufile`
  surface; handle, buffer, and batch lifetimes stay with the caller.
- `hipfile = ["hip"]` is opt-in; `build.rs` rejects the feature with
  `rocm-06040`, `rocm-07000`, or `rocm-07020`. Stats wrappers gate to
  `rocm-10010`+.
- The `hipFileError_t` struct (library status plus embedded `hipError_t`) is
  surfaced as a two-field `HipfileError`; the sync read/write wrappers return
  the raw byte count like the C entry points.

## Consequences

- The fetch script gained `amdrocm-hipfile-dev` (Radeon) and optional
  `hipfile-dev` (mainline, absent today) snapshots, and copies the flat
  `hipfile.h` to the snapshot root.
- CPU tests cover the version/error surface and assert the driver-open path
  fails cleanly without a GPU IO driver; real IO coverage needs a machine
  with the GPU IO driver installed.
