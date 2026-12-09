# 2026-12-09 — hipFFT module: classic safe layer, result-level Xt

Status: accepted. Implements the `hipfft` row of the
[module inventory](2026-12-09-module-inventory.md), which the
[initial design](2026-10-19-initial-design.md) had staged as
`hipfft ≈ cufft (plan_1d/2d/3d/many + exec)` for a later release.

## Context

- hipFFT is the cuFFT-compatible front end over rocFFT. It ships in every
  ROCm release hiprc supports (6.4 through 10.2) as `libhipfft.so.0`, which
  depends on `librocfft.so.0`. The FFTW compatibility layer is a separate
  `libhipfftw.so.0`.
- The classic `hipfft.h` declarations are unchanged across 6.4–10.2. The
  extended `hipfftXt.h` API adds descriptors, callbacks, multi-device plans,
  and, on ROCm 10.1 and newer, `hipfftXtSetWorkArea` and
  `hipfftXtSetJITCallback`.
- cudarc's `cufft` module is opt-in, and its safe layer exposes raw
  `float2`/`double2` buffers. hiprc needs a Rust-facing complex type that
  does not add a dependency, and a result tier broad enough for the extended
  API.
- A local ROCm 10.2 probe found that `hipfftXtMalloc` rejects a
  single-device plan with `HIPFFT_INVALID_PLAN`; a two-device, batched plan
  works. On this backend the Xt descriptor path is therefore multi-device.
  The GPU smoke test uses two devices and skips itself when only one is
  present.

## Decision

The four settled choices:

1. **Scope and tier.** The classic `hipfft.h` API gets `sys`, `result`, and
   `safe` layers. The extended `hipfftXt.h` API stops at `sys` and `result`:
   descriptor, callback, and multi-device lifetimes stay with the caller.
   The safe FFT surface is the cudarc-shaped set: `plan_1d`, `plan_2d`,
   `plan_3d`, `plan_many`, and out-of-place `exec_c2c`, `exec_r2c`,
   `exec_c2r`, `exec_z2z`, `exec_d2z`, `exec_z2d`.
2. **Complex buffers.** Add `hiprc::types::Complex32` and `Complex64` with
   `#[repr(C, align(8))]` and `#[repr(C, align(16))]`, matching
   `hipfftComplex`/`float2` and `hipfftDoubleComplex`/`double2`. Both
   implement `DeviceRepr`; with the `hip` feature they also implement
   `ValidAsZeroBits`, so `HipSlice::alloc_zeros` and the usual
   `HipSlice`/`HipView` abstractions work. The generated raw
   `hipfftComplex`/`hipfftDoubleComplex` aliases stay in `sys`. No
   `num-complex` dependency is added.
3. **Feature staging.** `hipfft = ["hip"]` is opt-in, not a default feature.
   docs.rs builds with it, the CI module matrix includes it, and the
   `examples/fft.rs` example is gated with `required-features = ["hipfft"]`.
4. **Workspace and scale controls.** The safe `HipFft` lets hipFFT manage
   its work area. `set_auto_allocation`, `set_work_area`,
   `ext_plan_scale_factor`, and the `get_size*` queries remain result-level
   knobs. The safe layer does not hide or reallocate a workspace.

Further implementation decisions:

- Safe plans are created with `hipfftCreate`, then `hipfftMakePlan*`, then
  `hipfftSetStream`. This avoids the combined creation-and-initialization
  entry points and leaves room for a later multi-device path. Plan creation
  cleans up the handle if initialization or stream association fails.
- `HipFft` owns `Arc<HipStream>`, is `Send + Sync`, and defers destroy
  errors to the context. `FftDirection` is hiprc's own
  `Forward = -1`/`Inverse = 1` enum.
- The safe layer is out-of-place. In-place execution and Xt descriptors use
  the result layer.
- `hipfftMp*` is not exported by `libhipfft`, `hipfftw*` is a separate
  library, and `hipfftSetCompatibilityMode` is commented out in the header;
  none is bound.
- The only ABI-node gates are the 10.1+ Xt work-area and JIT-callback
  functions. No pre-7.0 normalization is needed because the classic
  declarations do not change.

## Consequences

- `Complex32` and `Complex64` are available from `hiprc::types` even when
  the `hipfft` feature is off; their `ValidAsZeroBits` implementations
  follow the `hip` feature.
- FFT code can now be ported from cudarc's `Cufft`/`CudaFft` shape by
  renaming, with the hiprc complex types in place of raw `float2`/`double2`.
- Xt callers must manage descriptor and callback lifetimes and must not
  assume a single-device descriptor plan.
- GPU tests are ignored by default and run with `--test-threads=1`. The Xt
  descriptor test exercises `hipfftXtMalloc`/`hipfftXtMemcpy`/
  `hipfftXtExecDescriptorC2C`/`hipfftXtFree` on two devices and skips when
  fewer are available.
- The root README status table and changelog now list `hipfft` as
  implemented; the inventory record remains the historical snapshot.
