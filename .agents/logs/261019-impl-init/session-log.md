# Implementation session — hiprc v0.1 scaffold (2026-10-19)

Starting point: design settled in `.agents/logs/261019-grill-init/` (three
grilling rounds, no code yet). This session implemented the crate skeleton,
bindings generation, the core `hip` and `hiprtc` modules, examples, tests,
CI, and README. Work is on `main` by explicit session exception; no push.

## Layout

- `Cargo.toml` — package + workspace (`bindings_generator`), edition 2024,
  MIT OR Apache-2.0, rust-version 1.85.
- `releases.rs` — single-sourced ABI-node registry, `include!`d by `build.rs`
  and the generator.
- `build.rs` — resolves the ABI node (env > explicit feature > detection),
  emits the `rocm-*` cfg, locates the installation for runtime library
  lookup, and handles dynamic loading/linking selection.
- `bindings_generator/` — bindgen + syn post-processing. Module configs live
  in `src/modules.rs`; per-release header snapshots are loaded from
  `manifest.tsv` by `src/snapshots.rs`.
- `src/hip/{sys,result,safe}` — unified HIP runtime module.
- `src/hiprtc/{sys,result,safe}` — hipRTC with automatic device architecture.
- `examples/` — alloc, streams, threading, unified_memory, saxpy.
- `tests/hip_core.rs` — ignored-by-default GPU tests.

## Decisions and traps discovered during implementation

- **`hipLibraryLoadData` does not copy the code image.** Freeing the Rust
  buffer after loading corrupts later `hipLibraryGetKernel` calls with
  `hipErrorInvalidImage`. `HipModule` now owns `image: Option<Vec<u8>>`.
  This is why `HipFunction` also holds `Arc<HipModule>`.
- Bindgen's `blocklist_function` did not exclude `hip_impl_hip_init`; the
  generator now applies module blocklists during merging as well.
- HIP null stream is `null`, per-thread is `(hipStream_t)2`, and legacy is
  `(hipStream_t)1`; `HIP_STREAM_PER_THREAD` is a macro, so bindgen does not
  emit it. The safe layer constructs the sentinel with
  `std::ptr::without_provenance_mut(2)`.
- Event timing is disabled by default (`hipEventDisableTiming`);
  `elapsed_ms` needs events created with timing enabled.
- Edition 2024 makes `unsafe_op_in_unsafe_fn` an error; generated adapters
  wrap extern calls and `extern "C"` blocks in `unsafe`.
- `hipModuleLoadFatBinary` appears at `hip_7.2` and `hipLaunchKernelExC` at
  `hip_6.5`; both are cfg-gated in the result layer so every ABI node from
  6.4 compiles.
- Special-stream Arcs are cached in `HipContext` behind `Mutex<Option<Weak>>`
  to avoid the context/stream reference cycle.
- Slices allocate read/write events only once multi-stream mode is active;
  entering multi-stream mode synchronizes the device first, so earlier slices
  need no events.

## Verification

- All five `rocm-*` features compile with all five modules; clippy
  `-D warnings` and rustdoc `-D warnings` are clean.
- GPU tests on gfx1201: allocations/copies, owned streams/events, cross-stream
  event tracking, hipRTC saxpy — all pass.
- Examples run on device 0 (RX 9070).

## Snapshot-driven generation (restructure in the same session)

The generator was restructured to follow cudarc: bindings are produced from
header snapshots, not from an installed ROCm, so generation works on a machine
without ROCm.

- `scripts/fetch-rocm-headers.sh` sparse-cloned the `rocm-6.4.4`, `rocm-7.0.2`
  and `rocm-7.2.4` tags of HIP/hipBLAS/hipBLAS-common/hipBLASLt/hipRAND/
  rocRAND over SSH, plus `ROCm/clr` for `hip/amd_detail`, into
  `~/rocm/downloads/hiprc-rocm-headers`. It normalized the include trees and
  synthesized the CMake-generated headers (`hip_version.h`, `*-version.h`,
  `hipblas-export.h`, `hipblaslt-export.h`). `--from-install <root>` copied
  an installed tree; this produced the 7.14.60850 snapshot, which has no
  upstream tag. Package-based sourcing replaced this default later in the
  session (see the last section); the Git path remains as `--source git`.
- `manifest.tsv` maps each release to a relative include directory, so the
  tree can be moved.
- The generator runs bindgen once per snapshot per module, then merges
  declarations into a union. Each run of releases with an identical
  declaration is emitted separately; a run reaching the newest snapshot is
  enabled from its first release onward, while replaced or removed
  declarations are limited to their own releases.
- The `rocm-10000` feature extends every gate. At that point no 10.0
  snapshot was available, so its surface equaled 7.14; a later section
  replaces this with a real ROCm 10.0 package snapshot.
- Safe-layer adjustments for older releases: hipBLAS 6.4 uses
  `hipblasDatatype_t` in `hipblasGemmEx` (converted from `hipDataType` and
  `hipblasComputeType_t`); hipRTC 6.4 takes `*mut *const c_char` option
  arrays; `hipKernelGet*Attribute`/`GetFunction` arrive at 7.14, so those
  result functions are gated and library kernel lookup returns
  `hipErrorNotSupported` at 7.2; the hipBLASLt
  `BIAS_BATCH_STRIDE` attribute returns `HIPBLAS_STATUS_NOT_SUPPORTED` before
  7.14.
- The generated hipBLAS union is about 4.5 MB because the 6.4 and 7.x APIs
  differ for hundreds of functions; still under the 10 MB per-file limit.

## Build-script and CI fixes found during verification

- `require_linking_mode` now returns early when no module feature is enabled,
  so `--no-default-features --features rocm-07140` builds the empty crate.
- The CI matrix previously omitted a loading mode for every row, which the
  build script rejects; rows now name `fallback-dynamic-loading` explicitly
  (except the `dynamic-linking` row).

## Module status at end of session

`hip`, `hiprtc`, `hipblas`, `hipblaslt`, and `hiprand` are implemented and
GPU-tested. The three math modules were written in parallel subagent tasks
and integrated here; each has its own result layer and cudarc-mirrored safe
surface. Deviations recorded by those tasks:

- hipBLAS has no grouped-batched entry point in these bindings; `GroupedGemm`
  issues one `hipblasGemmEx` per problem while keeping cuBLAS's config shape.
- hipBLASLt has no `hipblasLtSetStream`; the stream is fixed on the handle
  and passed to each matmul.
- hipRAND has no bfloat16 entry points; safe bf16 support is absent and
  documented, while f16 works under the `f16` feature.
- hipBLAS/hipRAND statuses are mapped to the nearest `hipError_t` when
  deferred through `HipContext::record_err`.

## Header sourcing after ROCm 7.2

Upstream Git tags stop at `rocm-7.2.4`, which is why the previous session
fell back to `--from-install` for 7.14. That was not a missing download: ROCm
publishes each release as component packages.

- Releases through 7.2 are in `repo.radeon.com/rocm/apt/<release>` as
  `hip-dev`, `hipblas-dev`, `hipblas-common-dev`, `hipblaslt-dev`,
  `hiprand-dev`, and `rocrand-dev`.
- Later releases are in the Radeon Software channels
  `repo.radeon.com/rocmradeon/apt/<channel>` as `amdrocm-*-dev` packages:
  26.12 = 7.13, 26.13 = 7.14, 26.14 = 10.0, 26.16 = 10.1.
- The `-dev` archives contain complete include trees, including generated
  version/export headers, so extraction is just `dpkg-deb -x`.
- `scripts/fetch-rocm-headers.sh` now defaults to this package source,
  discovers the Radeon channel for a requested release, and keeps the Git and
  installed-tree paths behind `--source git` and `--from-install`.

Snapshots generated from packages changed two things:

- Manifest labels for channel-sourced releases use the package version
  (7.14.0, 10.0.0), while mainline tags stay 6.4.4/7.0.2/7.2.4. ROCm 10 is
  never labeled with HIP's 7.15, since the ABI feature is selected from the
  ROCm release.
- Version macros are now the real ones. In particular hipBLAS 6.4 is 2.4.0
  (not 6.4), hipBLASLt 6.4 is 0.12.1, and 10.0 has hipBLAS 3.6.0. The old
  synthetic headers had encoded the ROCm tag instead.
- hipBLAS 6.4 has soname `libhipblas.so.2` and hipBLASLt 6.4
  `libhipblaslt.so.0`; the runtime candidate lists now include both old and new
  majors.

Regenerating with 7.14 and 10.0 package snapshots adds
`hipMemGetDefaultMemPool` at `rocm-10000`; all feature sets compile.

### ROCm 10.1 ABI node

Inspecting `libamdhip64` settles the version axis for the newer releases:

- ROCm 7.13 (`libamdhip64.so.7.13`) still defines only up to `hip_7.2`,
  so it is not a new node. Its Radeon channel (26.12) also ships core
  headers only — no hipBLAS/hipBLASLt/hipRAND — so it is not in the default
  snapshot set.
- ROCm 10.0 defines `hip_7.15`; ROCm 10.1 defines `hip_10.1`. The latter is
  a new ABI node, added as feature `rocm-10100`.

The generator now selects one snapshot per ABI node, preferring the newest
release in the node's interval and skipping snapshots missing a module's
header. With the default set this yields one snapshot per feature:
6.4.4, 7.0.2, 7.2.4, 7.14.0, 10.0.0, 10.1.0.

10.1 additions: `hipDeviceAttributeHostAllocDmaBufSupported`, hipBLAS
grouped-batched GEMM entry points (`hipblas{S,D}gemmGroupedBatched`,
`hipblasGemmGroupedBatchedEx`, and `_WithFlags`), and hipBLASLt
uniform-summation-order setters/getters.
