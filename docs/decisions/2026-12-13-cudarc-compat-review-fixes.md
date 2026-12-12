# 2026-12-13 — cudarc compat layer: review fixes

Status: accepted. Supersedes in part
[cudarc-compatible names behind `import-as-cuda`](2026-12-12-cudarc-compat-layer.md):
the constant-mapping bullet, the first-customer adapter list, rule 4 of the
translation table, the tests list, and the line counts of its consequences.

## Context

A review of the first implementation of `import_as_cuda` against its record
found five groups of defects.

- **Native gaps papered over by adapters.** `CUresult::result` and
  `nvrtcResult::result` existed because `hipError_t` and `hiprtcResult` had
  no inherent `.result()`; `Debug` for `HipsolverHandle` and the `Ptx`
  constructors existed only in the compat module. Separately,
  `hiprtc::result::Program::log` read past its buffer when hipRTC returned a
  log without a trailing NUL byte (confirmed against the installed
  `libhiprtc.so`).
- **Names cudarc does not have, and names with another meaning.** The
  generator emitted 1,553 module-level enum constants and module-root
  `culib` / `is_culib_present` helpers that are not cudarc items, and a
  test asserted one of them. It also aliased names whose nearest HIP name
  carries a different value or meaning: device attributes HIP collapses onto
  one axis, `cudaDevAttrGpuOverlap`, and `CUSOLVER_STATUS_IRS_*`, which
  HIPIFY maps onto generic `HIPSOLVER_STATUS_*` values.
- **ABI-node handling.** Narrowed cross-module `pub use` gates dropped nodes
  (`cudaLaunchAttributeID` was missing on every DTK node). Only one cfg arm of
  a rebuilt bitfield type was gated. Per-node variant spellings were collapsed
  into one name, and on DTK, where hiprc renames
  `hipLaunchAttributeID_enum as hipLaunchAttributeID`, the same associated
  constant was emitted twice and the crate did not compile.
- **`CUdeviceptr` translation.** A function taking `*mut CUdeviceptr` against
  hiprc's `*mut c_void` was reported instead of wrapped; structs whose device
  pointer sits in a nested anonymous union were aliased without a note;
  wrappers turned integers into pointers with `as`, which is undefined under
  strict provenance.
- **Unchecked hand-written code and CI gaps.** Hand-written compat files were
  not checked against the adapter registry, a rustfmt parse error did not
  fail the run, the compat feature was checked on 4 of 10 ABI nodes, the
  quality gates ran only with the feature, the drift job ignored untracked
  files, and docs.rs never received `--cfg docsrs`, so no feature badge
  rendered.

## Decision

**Native hiprc first.** A compat adapter may not stand in for something
hiprc can offer without the feature. Added to native hiprc, unconditional:

- inherent `.result()` on `hipError_t` and `hiprtcResult`; the traits
  `HipErrorCheck` and `HipRtcErrorCheck` stay and are deprecated;
- `Debug` for `HipsolverHandle`;
- `CodeObject::{from_src, from_binary, from_file, as_bytes}`, the names
  cudarc uses on `Ptx`;
- a bounded read in `Program::log`.

The compat module keeps only `Ptx::to_src`, which needs the cudarc name.

**Strict mirror.** The module exports cudarc's public items, nothing more:
no module-level constant and no module helper that cudarc does not have.
cudarc's `culib` and `is_culib_present` are generated aliases of hiprc's
`sys::lib` and `sys::is_lib_present`. Every `pub` item of a hand-written
compat file must be registered in the generator's adapter registry; a run
that finds another one fails.

**Lossy names are withheld.** Admission stays by name, and values are still
never corrected. A name is not provided, and the report lists it as
`missing` with the reason, when:

1. cudarc gives it another value than a sibling name mapped onto the same
   HIP variant. cudarc's own aliases are exempt
   (`CUBLAS_GEMM_DFALT`, `CUBLAS_OP_HERMITAN`, `CUSPARSE_CSR2CSC_ALG1`,
   `CUDA_R_8F_UE4M3`).
2. its CUDA value changed across the `cuda-*` features of the pin
   (`CU_DEVICE_ATTRIBUTE_CAN_USE_STREAM_WAIT_VALUE_NOR*`).
3. HIPIFY has no exact spelling and the fallback has another meaning
   (`CUSOLVER_STATUS_IRS_*`).

Functions stay unprovided where HIP has no counterpart with the same
meaning: CUDA contexts (`cuCtx*`, `cuDevicePrimaryCtx*`), profiler start and
stop (HIP's are deprecated stubs), and `nvrtcGetCUBIN{,Size}` (hipRTC returns
unlinked LLVM IR).

**ABI nodes.**

- Availability is computed after following re-exports, so a narrowed
  cross-module `pub use` cannot drop a node.
- Each hiprc definition is matched in its own spelling and gated to its own
  nodes. An associated constant is emitted once per ABI node and defining
  hiprc type.
- Every cfg arm of a rebuilt flag type is gated: the struct, its constants,
  and its operator impls.

**Translation table, rule 4 extended.** "All or none" also covers:

- a `*mut CUdeviceptr` parameter against hiprc's `*mut c_void` (a device
  pointer the function writes): wrapped with a cast;
- integer and pointer conversion through `core::ptr::with_exposed_provenance`
  and `expose_provenance`, never `as`.

Structs are still never translated. The check now descends into nested
anonymous unions and structs, so `CUDA_RESOURCE_DESC` and
`CUmemcpy3DOperand` are reported as `shape-differs` instead of being aliased
without a note. The limits of the re-shaped traits are documented on them:
they are blanket impls over the hiprc traits, so code generic over the hiprc
traits, and types with their own hiprc impl, do not meet them.

**`nvrtc::safe` options.** Options HIPRTC cannot express (`prec_sqrt`,
`prec_div`, `maxrregcount`) fail the compile with `HIPRTC_ERROR_INVALID_OPTION`
instead of being dropped. `ftz`, `fmad`, and `use_fast_math` map onto the
matching Clang flags, the default language is `-std=c++17`, and the
architecture comes from the current device unless the options name one.

**`cutensorGetCudartVersion`** stays the one adapter in a `sys` tier:
`hiptensorGetHiprtVersion()` returns `c_int`, cudarc returns `usize`, and the
adapter converts with a checked `try_from`.

**Provenance and tooling.**

- The generator holds the pin (`CUDARC_PIN`) and refuses a source directory
  without a `SOURCE` file that names the same version and tarball sha256.
- `scripts/fetch-cudarc-source.sh` verifies the tarball on every run, cache
  hits included, and writes `SOURCE` only after a successful extraction. Its
  cache directory variable is `HIPRC_CUDARC_CACHE_DIR`.
- `data/hipify_map.tsv` keeps the domains the pass reads (5,084 rows) and the
  AMD HIPIFY MIT notice.
- Generator CLI flags win over environment variables, an empty variable is
  an error, a rustfmt parse error fails the run, and stale `_gen.rs` files
  are removed.
- `libloading` stays at 0.9.

**Tests, CI, packaging.**

- `import-as-cuda` is checked on all 10 ABI nodes, on each linking mode, and
  cross-checked for `aarch64-unknown-linux-gnu`. clippy, docs, CPU-facing
  tests, doctests, and MSRV run natively and with the feature.
- Each job builds natively and then again with the feature, and the small
  one-off checks share one job. The workflow has 31 jobs, against 39 before,
  and covers more configurations.
- The drift job caches the tarball, which the script re-hashes, and fails on
  a diff and on untracked files under the generated paths.
- `[package.metadata.docs.rs]` passes `--cfg docsrs`, and the compat impls
  carry `doc(cfg(feature = "import-as-cuda"))`.
- The crate package excludes `.agents`, `.github`, `AGENTS.md`,
  `bindings_generator`, and `scripts`.
- Tests assert cudarc's items only: the wrapper shape of the
  `*mut CUdeviceptr` function, the associated constants, the `sys`-level
  `is_culib_present`, and the rejection of unsupported nvrtc options.

## Consequences

- `src/import_as_cuda` is 10,400 lines: 9,600 generated, about 600
  hand-written adapters.
- The report has 4,169 rows: 2,776 `aliased`, 235 `renamed-variant`, 13
  `rebuilt-flag-type`, 62 `translated`, 29 `adapted`, 179 `signature-differs`,
  80 `shape-differs`, 795 `missing`.
- A consumer that used one of the withheld or dropped names gets a compile
  error at that name, instead of a value that silently differs from CUDA's.
- Native users of `HipErrorCheck` and `HipRtcErrorCheck` see a deprecation
  warning and can switch to the inherent method with no other change.
- Non-goals are unchanged, with one precision: aarch64 is cross-checked for
  compilation only; no aarch64 GPU is tested.
