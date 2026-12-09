# Changelog

All notable changes to this project will be documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

Initial v0.1 development; the crate is not published yet.

### Added

- HIP runtime safe wrappers (`hip`): contexts, streams, events, slices and
  views, modules and functions, graphs, and unified memory.
- hipRTC compilation with automatic device architecture selection (`hiprtc`).
- Safe wrappers for hipBLAS (`hipblas`), hipBLASLt (`hipblaslt`), and
  hipRAND (`hiprand`).
- ABI-node features `rocm-06040` through `rocm-10100`, with bindings
  generated from ROCm header snapshots.
- Dynamic loading (default) and dynamic linking modes.
