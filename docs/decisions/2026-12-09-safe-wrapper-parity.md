# 2026-12-09 — hip::safe parity with cudarc

Status: accepted.

Narrowed by [2026-12-12 cudarc-compatible names behind `import-as-cuda`](2026-12-12-cudarc-compat-layer.md):
"HIP-native raw accessors rather than CUDA-named aliases" applies to `hip::safe`
itself. The `import_as_cuda` module may add feature-gated CUDA-named raw
accessors (`cu_stream`, `cu_event`, `cu_function`, `DnHandle::cu`) as inherent
methods on `hip::safe` types.

## Context

An audit against cudarc's current safe layer found that hiprc's `hip::safe`
layer was missing several portable conveniences: slice/view splitting and
transmutes, stream fork/join, cooperative launches, module globals, device
limits/cache configuration, event-tracking toggles, profiler control, and the
unified-memory trait implementations. The audit also confirmed that some
cudarc APIs are specific to CUDA contexts and driver handles.

This record covers `hip::safe` only. The `hipblas`, `hipblaslt`, `hiprand`,
and `hiprtc` safe layers map to different cudarc modules and are out of
scope here. cudarc is not pinned to a particular release: each parity pass
compares against the cudarc revision in use and may add APIs introduced
after the previous pass.

## Decision

- Mirror cudarc's safe API names and semantics where HIP has a portable
  equivalent.
- Do not add CUDA-context-only concepts: raw `cu_ctx`/`cu_device` access,
  primary/non-primary contexts, CiG contexts, and `from_raw_context`.
  Keep HIP-native raw accessors (`hip_stream`, `hip_event`, `hip_function`)
  rather than CUDA-named aliases.
- Allocations create event-tracking events whenever event tracking is
  enabled, not only after the first owned stream. The context still
  synchronizes the device when entering multi-stream mode, and
  `is_managing_stream_synchronization` requires both multi-stream mode and
  event tracking.
- Implement `HipStream::fork` and `join` with a new non-blocking stream and
  an event wait; HIP has no dedicated fork/join primitive.
- Launch cooperative kernels through `hipModuleLaunchCooperativeKernel`,
  including functions loaded through `hipLibrary`.
- Use the `hipModuleOccupancy*` family for loaded functions. The
  `occupancy_max_potential_block_size` signature takes HIP's fixed dynamic
  shared-memory size instead of cudarc's callback, because HIP has no
  callback-based variant.
- Do not expose cluster-occupancy or dynamic-shared-memory occupancy queries:
  HIP only accepts runtime kernel pointers for them, while hiprc loads
  modules and libraries and has no runtime kernel pointer to pass. The
  module-handle variants used above cover the queries HIP supports for
  loaded functions.
- Implement `DeviceSlice`, `DevicePtr`, `DevicePtrMut`, `HostSlice`, and
  `PushKernelArg` for unified-memory slices and views, matching cudarc's
  managed-memory integration.
- Expose `Profiler`, `profiler_start`, and `profiler_stop`, following
  cudarc's profiler-control API.

## Consequences

- The portable `hip::safe` surface is close to name-level parity with cudarc.
  Remaining differences are CUDA-context APIs, CUDA-named raw accessors, and
  the HIP ABI limitations described above.
- Event tracking adds two events per allocation while enabled. Callers that
  manage cross-stream ordering themselves can use
  `disable_event_tracking`, but must accept the documented safety
  obligations.
