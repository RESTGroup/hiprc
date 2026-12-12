# 2026-10-19 — Initial hiprc design

Status: accepted. This is a dated decision record; later changes get their own
record in this directory (see `README.md`).

Amended by [2026-12-09 Module inventory](2026-12-09-module-inventory.md):
hipTensor is a planned module from ROCm 7.2 onward; the statements below that
give it no HIP counterpart are superseded.

Amended by [2026-12-10 Review-driven FFI fixes](2026-12-10-review-driven-ffi-fixes.md):
`rocm-07020` uses the hipModule* route, because ROCm 7.2 has no
`hipKernelGetFunction`/`hipLibraryGetGlobal`.

Amended by [2026-12-10 ABI-node features use arithmetic version codes](2026-12-10-abi-node-feature-names.md):
the `rocm-*` labels are arithmetic ROCm version codes (`major * 1000 + minor *
10`, zero-padded; ROCm 7.2 is `rocm-07020`), not ad-hoc five-digit names.

Amended 2026-12-10: the explicit-path load API and the null-stream
environment-knob docs were not implemented in v0.1. `HIPRC_ROCM_LIB_PATH`
remains the supported runtime lookup override, and an explicit `rocm-*`
feature takes precedence over version environment variables. The crate now
declares Rust 1.88 as MSRV, and the docs.rs metadata selects one ABI node
(`rocm-10020`); multiple `rocm-*` features are rejected because their
declarations collide. The `hiprtcLink*` entry points are bound at `sys` level;
the JIT-link/fatbin helper remains deferred.

Amended by [2026-12-12 Exclude `bindings_generator` from `hiprc` workspace](2026-12-12-standalone-bindings-generator.md):
`hiprc` drops its root `[workspace]` table and keeps `bindings_generator` as a
standalone crate, matching `cudarc`.

Amended by [2026-12-12 cudarc-compatible names behind `import-as-cuda`](2026-12-12-cudarc-compat-layer.md):
"trait-level cudarc compatibility" is no longer only the consumer's job. hiprc
ships `import_as_cuda`, generated cudarc-compatible names behind the
`import-as-cuda` feature, with no API stability promised across releases.

Three-round grilling on writing hiprc (Rust HIP/ROCm FFI binding + wrapper, cudarc counterpart). Grounding notes: cudarc v0.19.10 comprehension, ROCm 7.14 survey, and ROCm release history were produced during this session as local scratch records (not git-tracked). ROCm/HIP facts cited below are established there.

## Positioning
- General-purpose public crate from day one (cudarc's positioning). rstsr is the motivating consumer but does not gate design; no vendor-abstraction trait layer inside hiprc — cudarc naming/shape kinship only (port-by-rename friendliness).
- Fresh independent crate. rocmrc (MIT/Apache-2.0) + cubecl/cubecl-hip-sys studied as reference; rocmrc's sys machinery patterns may be adapted with attribution. Known rocmrc traps to avoid: unversioned HIP snapshot (7.2.4 cliff), version list duplicated in 4 places, Drop panics, closed GfxVersion enum, ROCm-major-derived sonames.

## Module structure
- Unified `hip` module (sys/result/safe) — no driver/runtime split (HIP is one runtime; hipModule*/hipCtx* live in libamdhip64).
- Single crate + unpublished `bindings_generator` workspace member (cudarc shape). FFI-only consumers: `default-features = false` + sys re-exports. Extracting a -sys crate later is forward-compatible.
- Module set: `hip`, `hiprtc`, `hipblas`, `hipblaslt`, `hiprand`, `hipfft`, `hipsparse`, `hipsparselt`, `hipsolver`, `miopen`, `rccl`, `roctx`, `rocprofiler`, `hipfile`, plus native `rocblas` and `rocsolver`. No counterparts exist for cusolverMg/cutensor — permanently out.

## Version scheme (ROCm reality: 8/9 skipped; 7.3–7.13 never shipped; ROCm 10.x = HIP 7.15+)
- Floor: ROCm 6.4 (2025-04; RDNA4 enablement — local GPUs are gfx1201).
- Axis: ABI-node features named by introducing release: `rocm-06040` (floor), `rocm-07000` (+hip_6.5), `rocm-07020` (+hip_7.2), `rocm-07140` (+hip_7.14), `rocm-10000` (+HIP 7.15 content; ROCm 10.0). Never derive HIP version from ROCm ≥ 10.
- Detection order: env `HIPRC_ROCM_VERSION` > `hipconfig --version` > `/opt/rocm*/.info/version` (classic + TheRock layouts) > error.
- Bindings: one committed set per ABI node, headers from interval-newest release (~6-8 sets; e.g. hip_7.14 set from 7.14.x). Generator: bindgen + allowlist + syn per-item merge (rocmrc architecture), version list single-sourced in one file. Canonical input: ROCm release tarballs + SHA-256 manifest (cudarc-faithful); local-header override for dev; bootstrap from local 7.14 with manifest retro-filled.
- Committed binding files: each single file < 10 MB (rule amended in AGENTS.md); total repo size may be large.

## Linking / loading
- `fallback-dynamic-loading` default + `dynamic-linking` option; no static-linking (no static HIP runtime exists).
- Per-library SONAME candidate tables as per-library facts (amdhip64 .so.7, hiprtc .so.7, hipblaslt .so.1, rocblas .so.5, ...) — never derived from ROCm major.
- Library path override: env var feeding candidate list + small unsafe explicit-path load API (deliberate cudarc deviation; motivated by /opt/rocm-* multi-version + TheRock layouts).

## Safe core (hip module)
- cudarc-0.19-shaped ownership: device-bound `HipContext` (hipSetDevice before ops; no CUcontext games — HIP contexts are vestigial), Arc'd context held by streams/events/modules/functions/slices; event-tracked slices with simplified always-on flag; views (HipView/HipViewMut) sharing event slots; HostSlice machinery for pinned memory (mirrored).
- Streams: three-way story — default (null), per-thread (hipStreamPerThread), owned (NON_BLOCKING); special-stream Arcs cached (improvement over cudarc's per-call rebuild); AMD null-stream env knobs documented, not fought.
- Code-object loading: BOTH hipModule* and hipLibrary*/hipKernel* families implemented; safe layer cfg-routes — `rocm-07140`+ compiles to hipLibrary*/hipKernel*, otherwise (including `rocm-07020`) hipModule*; one public HipModule/HipFunction API. (Superseded 2026-12-10: `rocm-07020` has no `hipKernelGetFunction`/`hipLibraryGetGlobal`, so it uses the hipModule* route; see [2026-12-10 Review-driven FFI fixes](2026-12-10-review-driven-ffi-fixes.md).)
- `hipDeviceProp_tR0600` bound as-is; future struct revisions become version-gated duplicates.
- Graphs: stream-capture-only safe layer (mirror cudarc; !Send/!Sync); node-level stays sys/result.
- Unified/managed memory: RICHER than cudarc — alloc_unified/attach/prefetch/access checks + result wrappers for hipMemAdvise & friends. AMD managed memory is NUMA-based; semantic caveats documented.
- External memory: cudarc-mirror FD import + result-level hipIpcGetMemHandle/open/close family.
- Errors: `HipError(pub hipError_t)` mirroring `DriverError(pub CUresult)` (Debug via hipGetErrorString); per-lib `XxxError(pub status)` + `.result()`; ALL drop-time errors deferred through error_state — zero Drop panics crate-wide.

## hipRTC
- Auto-arch by default (device gcnArchName → --offload-arch) with explicit override; `GfxArch` newtype(String) + known-arch consts + FromStr (no closed enum).
- `CodeObject` enum (Bytes/Src/File) → hipModuleLoadData. In-memory headers supported (additive cudarc deviation). Log-carrying CompileError + non-panicking Drop (rocmrc-style hardening of cudarc's gap).
- No compile cache; hiprtcLink*/multi-gfx fatbin deferred (enum designed extensible).

## Math / comm libraries
- Tier mirroring (cudarc counterpart → hiprc): hipblas≈cublas (trait Gemm/Gemv/Asum/GroupedGemm), hipblaslt≈cublaslt (matmul + bias/act epilogues, per-handle workspace, no plan cache), hiprand≈curand (fill traits), hipfft≈cufft (plan_1d/2d/3d/many + exec), hipsolver≈cusolver (handle-only + workspace-size helpers), hipsparse result-only, hipsparselt result-only (no cudarc counterpart; safe layer deferred until rstsr sparse need), miopen≈cudnn-legacy (descriptors, find-based algorithm selection, caller-allocated workspace; hipDNN noted in README as future — ships .so but no public headers today), rccl≈nccl (Comm/Id, collectives, group!), roctx≈nvtx (ranges/marks), rocprofiler + hipfile raw/result-only first.
- Backends: hip frontends AND roc natives, feature-gated. Native modules: `rocblas` (rich native GEMM surface beyond the hipblas wrapper) + `rocsolver` (tier follows the hipsolver pattern — handle-level; flagged assumption, revisit when implemented).
- types: optional `f16` feature → `half` crate; sys always exposes raw __half/__hip_bfloat16; fp8 raw-only in sys; fp4/fp6 skipped in v1.

## Testing / CI / meta
- Local GPU testing (2× gfx1201: RX 9070 56 CU + 9950X3D iGPU 32 CU; local 7.14 install ships gfx1201 code objects). CI compile-only, ubuntu: rocm-* features × link modes + clippy(-D warnings)/fmt/publish-dry-run + one no-default-features job. Windows = README note only.
- Edition 2024; MIT OR Apache-2.0; MSRV 1.88 (amended 2026-12-10); docs.rs selects `rocm-10020`; README carries support table (feature ↔ ROCm release ↔ ABI-node content, with "ROCm 10.x = HIP 7.15+" note).
- Release staging: user-controlled; semver assumed. Suggested (not binding): 0.1 = core + BLAS trio, then fft/sparse/solver/roctx, then miopen/rccl, then hipfile/rocprofiler/rocblas/rocsolver, 1.0 when hip module API stabilizes.
- Examples: subset matching implemented modules, as many as map; includes hip-specific auto-arch compile example; grows with each stage. Build-workflow demo deferred.

## Explicitly NOT implemented at first (deferred / later stages)
- Later-stage modules: hipfft, hipsparse, hipsparselt, hipsolver, roctx, miopen, rccl, hipfile, rocprofiler, rocblas, rocsolver (staging is user-controlled).
- hiprtcLink* JIT linking + multi-gfx fatbin compile/load helper.
- Node-level graph construction (sys-only).
- Safe-layer fp8; fp4/fp6 anywhere.
- static-linking mode; no-std support (dropped, revisit on rstsr need).
- Windows CI; trait-level cudarc compatibility (rstsr's job, not hiprc's).
- Compile caches, hipblaslt plan cache.
- cusolverMg/cutensor analogues — none exist, permanently out of scope.
