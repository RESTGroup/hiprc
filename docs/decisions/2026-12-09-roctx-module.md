# 2026-12-09 — ROCTX module: legacy surface, standalone feature

Status: accepted. Implements the `roctx` row of the
[module inventory](2026-12-09-module-inventory.md).

## Context

- Two ROCTX header generations ship side by side: the legacy
  `roctracer/roctx.h` served by `libroctx64.so.4`, and the newer
  `rocprofiler-sdk-roctx/roctx.h` served by `librocprofiler-sdk-roctx.so.1`
  with extra profiler pause/resume and naming entry points. The legacy
  surface (mark, range push/pop, range start/stop) is byte-identical from
  ROCm 6.4 through 10.2.
- Header packages: `roctracer-dev<release>` on mainline repositories;
  `amdrocm-profiler-base<minor>` carries both generations on Radeon channels.
- cudarc's counterpart is `nvtx` (safe tier over annotation calls with no
  status codes). ROCTX has no event-attributes API, so cudarc's
  `Event`/`Payload` machinery has no counterpart.

## Decision

- Bind the legacy `roctracer/roctx.h` surface for every supported ROCm
  release; one ungated binding set, `libroctx64.so.4` soname. The
  `rocprofiler-sdk-roctx` additions stay out until a consumer needs them.
- `roctx = []` is opt-in and standalone: the header includes only
  `<stdint.h>`, so the feature does not imply `hip`.
- `safe` layer mirrors cudarc's nvtx shape: `mark`, `range_push`/
  `range_pop`, and an RAII `Range` guard (`scoped_range`) built on
  `roctxRangeStartA`/`roctxRangeStop`. `Range` is `Send`: range ids are
  process-wide and stoppable from any thread.
- `result` wrappers are plain functions (no status codes to map); they exist
  so callers can stay off `sys`.

## Consequences

- Annotation-only consumers can depend on `roctx` without pulling in the HIP
  runtime feature.
- Tests are CPU-only (`tests/roctx_cpu.rs`): annotations need `libroctx64`
  present but no GPU work, so they are not `#[ignore]`d.
