# 2026-12-09 — Pre-7.0 hipBLAS complex types

Status: accepted.

## Context

hipBLAS changed its complex scalar types in ROCm 7.0. Pre-7.0 headers default
to the `hipblasComplex` and `hipblasDoubleComplex` structs, while 7.0+ uses
`hipComplex` (= `hipFloatComplex` = `float2`) and `hipDoubleComplex`
(= `double2`). The sizes and field order are unchanged, but the alignments
differ: the pre-7.0 structs align to 4 and 8 bytes, while the 7.0+ types align
to 8 and 16 bytes.

A port of a cuBLAS-shaped consumer should not need version-specific complex
type names. Pre-7.0 headers also expose `_v2` entry points with the 7.0+
types, but the unsuffixed entry points are the stable API surface and are the
ones the port uses.

## Decision

Bind pre-7.0 hipBLAS with `ROCM_MATHLIBS_API_USE_HIP_COMPLEX=1`. This selects
the header's alias branch, making `hipblasComplex` an alias of
`hipFloatComplex` and `hipblasDoubleComplex` an alias of `hipDoubleComplex`,
without changing the exported entry-point names. Do not switch the bindings
to the `_v2` symbols.

7.0+ bindings need no special handling because those headers already use the
HIP complex types.

The handling lives in `bindings_generator`; `src/hipblas/sys/mod.rs` is
regenerated from the header snapshots, never hand-edited. The generator
removes the generated legacy typedefs and rewrites their uses to
`hipComplex` / `hipDoubleComplex` before merging, so identical pre-7.0 and
7.0+ declarations merge into one ungated item.

## Consequences

- The unsuffixed `hipblasCgemm`, `hipblasZgemm`, and related entry points accept
  `*const hipComplex` / `*const hipDoubleComplex` on every supported ROCm
  release, with no version-specific complex type in the Rust signature.
- Many complex-function declarations lose their `rocm-06040` versus
  `rocm-07000+` gates because both sides now merge to the same item. Functions
  whose signatures still differ, and the pre-7.0-only `_v2` entry points,
  remain gated.
- Rust code must use the 7.0+ alignment for host complex scalars: 8 bytes for
  `hipComplex` and 16 bytes for `hipDoubleComplex`. `num::Complex<f32>` and
  `num::Complex<f64>` alone are underaligned for these arguments. The
  pre-7.0 library's classic symbols read the old struct layout, so passing a
  more-aligned pointer is ABI-compatible; passing an underaligned pointer is
  not.
- Pre-7.0 code can no longer construct `hipblasComplex { x, y }` or
  `hipblasDoubleComplex { x, y }` and access fields; it must use `hipComplex`
  / `hipDoubleComplex` storage or aligned scalar storage.
- The `_v2` bindings remain available in the generated pre-7.0 `sys` module,
  but the supported path is the unsuffixed API.
