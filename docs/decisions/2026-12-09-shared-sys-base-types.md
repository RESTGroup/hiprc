# 2026-12-09 — Shared ROCm base types across `sys` modules

Status: accepted. Superseded in part 2026-12-10: `hipblas_common` now binds
`hipblas/hipblas.h` for both families; see
[DTK family follow-ups](2026-12-10-dtk-family-followups.md).

## Context

Each library wrapper includes the HIP base headers: every module includes
`hip/hip_runtime_api.h`, `hipblas` and `hipblaslt` also include
`hipblas-common/hipblas-common.h`, and `hipblas`, `hipblaslt`, and `hipfft`
include `hip/library_types.h` and `hip/hip_complex.h`. Because bindgen runs
per module with `allowlist_recursively`, the same C declarations are emitted
once per module: 15 type names, roughly 600 generated lines, while no function
is duplicated.

The generated copies are not a source-of-truth problem: the headers are
single-sourced and regeneration is deterministic. The cost is nominal type
identity. `hip::sys::hipStream_t` and `hipblas::sys::hipStream_t` are
different opaque pointer types, so the safe layers cast at every boundary
(`hipblas/safe/mod.rs`, `hipfft/safe.rs`); `hipDataType` has three identities;
and the two hipBLAS error conversions map between the same C enum and
`hipError_t`.

The ABI-lookalike 16-bit scalars are a different case: `hipblasBfloat16`,
`hip_bfloat16`, `hipblasLtHalf`/`_hipblasLtHalf`, `__half`/`half`, and
`hipblasHalf` are distinct C declarations reached through different headers,
some of them conditional on `HIPBLAS_USE_HIP_BFLOAT16` or
`HIPBLAS_USE_HIP_HALF`, which the generator does not define. They must not be
merged at the `sys` layer.

## Decision

1. **Owner per header, not a common module.**
   - `hip::sys` owns `hip_runtime_api.h`, `library_types.h`, and
     `hip_complex.h`; the latter two are added to `src/hip/sys/wrapper.h`.
     `hipblas_common.h` is not a HIP-owned header, so it gets its own module.
   - A new `hipblas_common::sys` owns `hipblas-common/hipblas-common.h`. It is
     type-only (the header declares no functions, so no library loader) and is
     compiled when `hipblas` or `hipblaslt` is enabled.
2. **One Rust type per C declaration.** Each library `sys` strips the names it
   reuses and emits gated `pub use crate::<owner>::sys::<name>;`, so
   `hipblas::sys::hipStream_t` and friends keep resolving while every module
   sees the owner's type.
3. **The generator owns the hoist.** `ModuleConfig::reuse` declares
   owner-to-names; the merge strips and re-exports, and generation fails when a
   stripped declaration (gate plus item tokens) differs from the owner's, or
   when a module emits a type that an earlier owner also provides without
   listing it in `reuse`. `src/*/sys/mod.rs` stays generated and must not be
   hand-edited.
4. **Do not hoist ABI-equivalent lookalikes.** The bf16/half family stays
   per-header; the safe layer keeps `half::f16` and `half::bf16` as the
   canonical scalar types.
5. **`hiprtc` now requires `hip`** (`hiprtc = ["hip"]`), because
   `hipJitOption` and `hipJitInputType` are owned by `hip`. This makes an
   existing implicit dependency explicit: `hiprtc::safe` already uses
   `crate::hip`, so the feature alone did not build.
6. **The duplicate `result()` methods become extension traits.** A shared
   `hipblasStatus_t` cannot keep one inherent `result()` per library, so each
   library gains a crate-private `StatusExt` trait with the same body. The
   `HipblasError` / `HipblasLtError` newtypes keep their public `result()`.

## Consequences

- Stream handles move between `hip` and the math modules without casts;
  `hipDataType` is one enum for hipblas, hipblaslt, and hipfft; the hipBLAS
  error conversions operate on one status type.
- Module paths such as `hipblas::sys::hipStream_t` remain valid as
  re-exports; their rustdoc canonical path moves to the owner module.
- `sys::hipblasStatus_t::result()` is no longer public. Existing call sites
  keep working through the crate-private traits; external callers use
  `HipblasError(status).result()` or `HipblasLtError(status).result()`.
- Adding a module that includes a shared header now requires extending the
  owner's `reuse` entry; the generator rejects a duplicated type that is left
  unlisted instead of silently reintroducing a split identity.

## Alternatives considered

- **One `common::sys` module for every shared header.** Simpler strip rule,
  but it splits `hip_runtime_api.h` between `hip` and `common` and invites a
  grab bag. Rejected in favor of header ownership.
- **Leave the duplication per module.** Keeps each `sys` a verbatim mirror of
  its header, but keeps the nominal identity split. Rejected because the
  planned modules (hipsparse, hipsolver, miopen, hiptensor) all include the
  shared headers, so the cast and enum-conversion cost grows with each one.
- **Extract a `hiprc-sys` crate.** Orthogonal to the type-identity problem and
  a larger change; the single-crate layout already keeps a later split
  possible.
