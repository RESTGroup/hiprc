# 2026-12-09 — Pre-7.0 FFI shape normalization

Status: accepted.

Superseded in part by [2026-12-23 cross-family FFI canonicalization](2026-12-23-cross-family-ffi-canonicalization.md):
ABI-equivalent spellings are now canonicalized across ROCm and DTK snapshots
to the newest ROCm form.

## Context

The complex-type fix for pre-7.0 hipBLAS showed a broader pattern: some ROCm
releases expose the same C ABI with different Rust-facing type spellings. An
audit of the selected 6.4 through 10.2 snapshots found four ABI-equivalent
groups outside the complex typedefs:

- `hipMemcpyHtoD` / `hipMemcpyHtoDAsync`: 6.4 uses `*mut c_void` for the
  source; 7.0+ uses `*const c_void`.
- `hiprtcCompileProgram` / `hiprtcCreateProgram`: 6.4 uses `*mut *const
  c_char` for the option/header arrays; 7.0+ uses `*const *const c_char`.
- `hipCtxGetApiVersion`: 6.4 writes through `*mut c_int`; 7.0+ writes through
  `*mut c_uint`.
- hipBLASLt FP8 scalars: the single scalar field is `data` in 6.4 and `__x`
  in 7.0+.

These differences change the generated Rust signatures or type shapes, so the
merge keeps separate gated items, even though the library ABI is unchanged.
They are not value or layout changes.

## Decision

Normalize ABI-equivalent pre-7.0 bindings to the 7.0+ FFI shape:

- source pointers in `hipMemcpyHtoD` and `hipMemcpyHtoDAsync` become `*const
  c_void`;
- option/header array pointers in `hiprtcCompileProgram` and
  `hiprtcCreateProgram` become `*const *const c_char`;
- the API-version output pointer in `hipCtxGetApiVersion` becomes `*mut
  c_uint`;
- the hipBLASLt FP8 scalar field becomes `__x`.

The rewrites live in `bindings_generator` and run only for pre-7.0 snapshots.
`src/*/sys/mod.rs` remains generated output and is never hand-edited.

Apply the same review when adding future modules (for example hipsolver,
hipfft, or a tensor library): compare the pre-7.0 raw bindings with the 7.0+
raw bindings, and normalize only differences that are ABI-equivalent. Do not
fold in changes that alter enum values, struct layout, parameter count, or
pointer depth. Those remain version-gated.

Known remaining differences that must stay gated include:

- `hipblasDatatype_t` versus `hipDataType`: same width, but different enum
  values; the result wrappers map legacy values explicitly.
- `HIP_MEMSET_NODE_PARAMS` versus `hipMemsetParams`: different field order.
- `hipDeviceGetTexture1DLinearMaxWidth`: different parameter list.
- Enum additions such as `hipError_t`, `hipDataType`, and the hipBLASLt
  enums: real API extensions.

This is a separate decision from the pre-7.0 hipBLAS complex-type record; it
does not amend that record.

## Consequences

- The five affected function pairs and four hipBLASLt structs merge into one
  ungated item each. Rust code can use the 7.0+ signatures on every supported
  ROCm release.
- Pre-7.0 raw callers must pass read-only pointers where the old header was
  merely non-const; ordinary mutable pointers coerce to `*const`.
- `hipCtxGetApiVersion` callers on 6.4 must use `u32` storage instead of
  `i32`. API versions are non-negative, so the bits are unchanged.
- The hipBLASLt FP8 field is always `__x`; pre-7.0 code that used `.data`
  must use the 7.0+ field name.
- Future modules have a recorded audit rule instead of rediscovering these
  differences module by module.
