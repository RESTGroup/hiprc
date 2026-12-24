# bindings_generator

Regenerates the committed `sys` bindings in `src/*/sys/mod.rs` from ROCm
header snapshots. Do not edit those files by hand; change the generator and
rerun it. No ROCm installation is required.

```text
cargo run --manifest-path bindings_generator/Cargo.toml -- \
    --headers-dir ~/rocm/downloads/hiprc-rocm-headers
cargo run --manifest-path bindings_generator/Cargo.toml -- \
    --headers-dir ~/rocm/downloads/hiprc-rocm-headers --only hip
```

`bindings_generator` is a standalone crate outside `hiprc`'s workspace; the
commands above run from the repository root, or run `cargo run -- ...` from
this directory.

Snapshots are produced by `../scripts/fetch-rocm-headers.sh`. By default it
downloads the official `-dev` component packages from the ROCm/Radeon
repositories and extracts their include trees; `--source git` sparse-clones
upstream release tags, and `--from-install` copies an installed tree. It
writes a `manifest.tsv` of `<version>\t<include dir>` lines, relative to the
manifest. The directory can also be set with `HIPRC_HEADERS_DIR`.

The generator runs bindgen over each module's `wrapper.h` once per snapshot,
then:

- uses one snapshot per ABI node, preferring the newest release in the node's
  interval and skipping releases that do not ship a module's header;
- for pre-7.0 hipBLAS, defines `ROCM_MATHLIBS_API_USE_HIP_COMPLEX=1`, drops
  the resulting legacy complex typedefs, and rewrites their uses to
  `hipComplex`/`hipDoubleComplex` so declarations merge with 7.0+;
- normalizes ABI-equivalent pre-7.0 shapes to their 7.0+ form: `const` source
  and option pointers in hip/hipRTC, `c_uint` for `hipCtxGetApiVersion`, and
  the `__x` field in the hipBLASLt FP8 scalar structs;
- canonicalizes ABI-equivalent cross-snapshot spellings to the newest ROCm
  form: module-owned hipSOLVER aliases and handles, pointer constness,
  hipSPARSE const descriptors, and hip opaque handles; adds missing
  `hipsolverDiagType_t` and hip opaque-handle aliases where the underlying
  type exists; enum-value and layout changes stay family-gated (see
  [the decision record](../docs/decisions/2026-12-23-cross-family-ffi-canonicalization.md));
- drops trailing commas from function, bare-function-pointer, and
  angle-bracketed generic argument lists so bindgen formatting differences
  do not split identical declarations;
- merges declarations across those snapshots into a union; version labels are
  ROCm releases, not HIP versions, because the two diverge at ROCm 10;
- gates each item by the `rocm-*` features that expose it: a run of releases
  reaching the newest snapshot is enabled from its first release onward, while
  a replaced or removed declaration is limited to its own releases;
- emits dynamic-loading adapters (one `OnceLock` per symbol) plus an
  `extern "C"` path for `dynamic-linking`;
- writes a single `mod.rs` per module.

`--print-env` lists the resolved snapshots and exits.

## Compat layer (`import-as-cuda`)

```text
cudarc_dir="$(scripts/fetch-cudarc-source.sh)"
cargo run --manifest-path bindings_generator/Cargo.toml -- --compat-cudarc "$cudarc_dir"
cargo fmt --all
```

`../scripts/fetch-cudarc-source.sh` downloads the pinned cudarc crate tarball
into `HIPRC_CUDARC_CACHE_DIR` (default `~/rocm/downloads/hiprc-cudarc`),
checks it against the pinned sha256, extracts it, writes a `SOURCE`
provenance file, and prints the directory. The generator refuses a directory
whose `SOURCE` disagrees with the pin (`CUDARC_PIN` in `src/compat/mod.rs`).

In `--compat-cudarc <dir>` (or `HIPRC_CUDARC_DIR`) mode the generator runs only
the compatibility pass: it reads the committed `src/*/sys`, `result`, and
`safe` modules together with the pinned cudarc source and
`data/hipify_map.tsv`, requires no header snapshots and runs no bindgen, and
writes `src/import_as_cuda/mod.rs`, `src/import_as_cuda/variant_consts.rs`,
`src/import_as_cuda/**/*_gen.rs`, and `docs/compat/cudarc-<version>.md`.
`--only <module>` narrows emission to one compat module (skipping the full
crate report). The pass fails, rather than emitting a lossy layer, when

- two cudarc names with different values would share one HIP variant (unless
  allowlisted as cudarc's own aliases);
- a hand-written compat file exports an item missing from the adapter registry
  in `src/compat/mod.rs`.

Names HIPIFY maps onto a HIP variant with a different meaning are withheld
(`DENYLISTED_VARIANTS` and `denylisted_ffi_reason` in `src/compat/names.rs`)
and reported as `missing` with the reason.
