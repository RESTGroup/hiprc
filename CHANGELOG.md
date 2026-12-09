# Changelog

All notable changes to this project will be documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

Initial v0.1 development; the crate is not published yet.

### Added

- HIP runtime safe wrappers (`hip`): contexts, streams, events, slices and
  views, modules and functions, graphs, and unified memory.
- `hip` safe-wrapper parity with cudarc for portable APIs: slice/view
  splitting, transmute and leak helpers, stream fork/join, cooperative
  launches, module globals, device limits/cache/UUID queries, event-tracking
  toggles, occupancy queries, unified-memory device/host trait
  implementations, and profiler control.
- hipRTC compilation with automatic device architecture selection (`hiprtc`).
- Safe wrappers for hipBLAS (`hipblas`), hipBLASLt (`hipblaslt`), and
  hipRAND (`hiprand`).
- hipFFT (`hipfft`, opt-in): `Complex32`/`Complex64` types, classic plan and
  execution wrappers for C2C, R2C/C2R, Z2Z, and D2Z/Z2D, batched `plan_many`,
  and result-level `hipfftXt` descriptors, callbacks, and multi-device plans.
  ROCm 10.1+ adds JIT-callback and extended work-area entry points.
- ABI-node features `rocm-06040` through `rocm-10200`, with bindings
  generated from ROCm header snapshots.
- ROCm 10.2 bindings (`rocm-10200`): GPUDirect RDMA flush, per-device
  kernel attributes, library-to-module lookup, and module function
  enumeration.
- Dynamic loading (default) and dynamic linking modes.
