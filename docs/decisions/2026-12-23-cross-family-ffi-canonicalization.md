# 2026-12-23 — Cross-family FFI canonicalization

Status: accepted.

## Context

The DTK integration made the generator merge two ABI families. The pre-7.0
normalization record covered only a few pre-7.0 shape differences, and the DTK
record handled DTK-vs-ROCm differences case by case. An audit of the selected
ROCm 6.4.4–10.2.0 and DTK 25.04.4/26.04.1/26.10 snapshots found many
function-level and type-level differences that are spelling- or
constness-only and therefore ABI-equivalent:

- hipSOLVER functions use `hipblasFillMode_t`, `hipblasOperation_t`, and
  `hipblasSideMode_t` in one family and the `hipsolver*` aliases in the other;
  `hipsolverDn*` functions use `hipsolverHandle_t` or
  `hipsolverDnHandle_t`.
- A few hipSOLVER `X*` routines and their buffer-size variants differ only in
  pointer constness. The direction is not uniform: DTK's `Xlarft` is `*const`
  while ROCm's is `*mut`.
- rocSOLVER `sytrs` uses `*const rocblas_int` for `ipiv` in DTK and `*mut` in
  ROCm.
- hipSPARSE's constrained GEMM and const sliced-ELL functions use non-const
  descriptor types in older headers and the existing `Const*Descr_t` aliases
  in newer headers.
- hip's opaque device-resource and execution-context handles lack the `_t`
  suffix in DTK and carry it in ROCm.
- `hipGreenCtxCreate` uses `int` for the device id in ROCm and `hipDevice_t` in
  DTK.
- Some type-level aliases are missing from DTK even though the underlying type
  is present. bindgen also emits trailing commas in some DTK function
  signatures and generic argument lists but not in ROCm.

The maintainer's direction is that the newest ROCm spelling is canonical and
DTK follows ROCm, never the reverse. For a function that exists only in DTK,
the newest DTK spelling is canonical. Source compatibility may break; the
target release is 0.3.0, and publication is a separate decision after DTK
validation.

## Decision

Add a `canonical` pass to `bindings_generator` (after the existing pre-7.0,
FP8, and DTK normalizers, before dropping unused opaque-array helpers) that
rewrites ABI-equivalent cross-snapshot spellings.

Canonical spellings:

- In hipSOLVER function signatures, use the module-owned aliases:
  `hipblasFillMode_t` → `hipsolverFillMode_t`, `hipblasOperation_t` →
  `hipsolverOperation_t`, `hipblasSideMode_t` → `hipsolverSideMode_t`,
  `hipblasDiagType_t` → `hipsolverDiagType_t`, `hipblasDirectMode_t` →
  `hipsolverDirectMode_t`, and `hipblasStorevMode_t` →
  `hipsolverStorevMode_t` when the target alias exists. For `hipsolverDn*`
  functions, use `hipsolverDnHandle_t` for the handle.
- In hipSOLVER, normalize the audited pointer constness differences:
  `hipsolverDnXgetrs` `A`/`devIpiv` to `*const`, `hipsolverDnXlarft`
  `V`/`tau` to `*mut`, `hipsolverDnXsyevd_bufferSize` `A`/`D` to `*const`,
  and `hipsolverDnXsytrs`/`_bufferSize` `A` to `*const`.
- In rocSOLVER, normalize `rocsolver_{s,d,c,z}sytrs`'s `ipiv` to
  `*mut rocblas_int`.
- In hipSPARSE, use `hipsparseConstDnMatDescr_t` for
  `hipsparseConstrainedGeMM`/`_bufferSize` and
  `hipsparseConstSpMatDescr_t` for `hipsparseCreateConstSlicedEll`.
- In hip, add `pub type hipDevResourceDesc_t = hipDevResourceDesc;` and
  `pub type hipExecutionCtx_t = hipGreenCtx;` for DTK, rewrite those types in
  signatures, and normalize `hipGreenCtxCreate`'s device-id parameter to
  `c_int`.
- Add `hipsolverDiagType_t` as a local alias of `hipblasDiagType_t` in DTK
  where the target exists and the alias is missing, matching ROCm 10.2.0.

The pass checks expected parameter counts and current types and fails on an
unexpected shape, so a future header change cannot silently be mis-normalized.
It is idempotent.

Separately, `merge.rs` removes trailing commas from function parameter lists,
bare function-pointer parameter lists, and angle-bracketed generic argument
lists before grouping declarations. This is ABI-neutral and keeps bindgen
formatting differences from splitting otherwise identical cross-family items.

Everything else stays gated by ABI family or ABI node:

- hipBLAS enum-value differences (`hipDataType` versus `hipblasDatatype_t` and
  `hipblasComputeType_t`), including the two functions with additional
  constness or pointer-depth differences;
- hipRTC JIT enum variant-set differences;
- rocBLAS `rocblas_initialize`'s return type;
- hipSOLVER `hipsolverSpCcsrlsvqr`/`hipsolverSpScsrlsvqr` tolerance types;
- hip layout, symbol, and parameter differences (`HIP_MEMSET_NODE_PARAMS`
  versus `hipMemsetParams`, `hipKernelNodeAttrValue` versus
  `hipLaunchAttributeValue`, `hipDeviceGetTexture1DLinearMaxWidth`, and DTK's
  mangled surface-object symbols);
- `HIPlibraryOption` versus `hipLibraryOption`, whose variant sets differ;
- the `new_bitfield_1` bindgen helper.

Audit result (unique function names are unchanged):

| Module | Before | After |
| --- | --- | --- |
| hipSOLVER | 1027 declarations, 152 duplicated names | 852 declarations, 2 duplicated names (`hipsolverSpCcsrlsvqr`, `hipsolverSpScsrlsvqr`) |
| hipSPARSE | 575 declarations, 3 duplicated names | 572 declarations, 0 duplicated names |
| rocSOLVER | 1069 declarations, 4 duplicated names | 1065 declarations, 0 duplicated names |
| hip | 726 declarations, 11 duplicated names | 724 declarations, 9 duplicated names (the layout, symbol, and parameter differences above) |

The two new duplicated type names in hip (`hipDevResourceDesc_t`,
`hipExecutionCtx_t`) are deliberate DTK-only aliases; their function signatures
merge.

## Consequences

- The cross-family aliases and constness differences above produce one FFI
  declaration instead of one per ABI family. Ordinary mutable pointers still
  coerce to `*const`; callers that relied on the old DTK spelling of the
  hipSOLVER aliases or hip opaque handles may need to update.
- DTK exposes `hipsolverDiagType_t`, `hipDevResourceDesc_t`, and
  `hipExecutionCtx_t` under the same names as newer ROCm.
- The generated `import-as-cuda` layer changes too. The `CUdevResourceDesc`,
  `CUgreenCtx`, `cudaDevResourceDesc_t`, and `cudaExecutionContext_t` aliases,
  plus `cuGreenCtxCreate`, `cuDevResourceGenerateDesc`,
  `cudaGreenCtxCreate`, `cudaDevResourceGenerateDesc`, and
  `cusparseCreateConstSlicedEll`, gain DTK coverage. Conversely,
  `cusparseConstrainedGeMM` and `cusparseConstrainedGeMM_bufferSize` are no
  longer emitted for DTK because cudarc spells their descriptors non-const
  while the canonical hipSPARSE aliases are const; the compat comparison does
  not resolve that alias-level constness.
- Real enum-value, layout, symbol, and parameter-list differences remain
  visible and gated; the result wrappers continue to map legacy enum values.
- The canonicalization rules and their negative cases are covered by generator
  unit tests. No durable audit script is added; the audit remains a one-off
  analysis.
- ROCm rstsr device tests are the current baseline; remote DTK device
  validation waits for the maintainer. Target release 0.3.0; publish
  separately after DTK validation.

See [Pre-7.0 FFI shape normalization](2026-12-09-pre-v7-ffi-shape-normalization.md)
and [DTK is a second ABI family](2026-12-10-dtk-abi-family.md).
