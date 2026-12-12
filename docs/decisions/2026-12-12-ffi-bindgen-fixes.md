# 2026-12-12 — FFI bindgen fixes: portable `double2` ABI, bitfield enums, `ncclConfig_t` ownership, and `aarch64` portability

Status: accepted. Supersedes item 2 (`double2` layout and x86_64 assumption) of
[2026-12-10 Review-driven FFI fixes](2026-12-10-review-driven-ffi-fixes.md).

## Context

A full FFI/ABI audit across all 18 `sys` modules and all 10 ROCm/DTK header
snapshots found one calling-convention defect and several bindgen/portability
issues:

1. **`double2` by-value ABI mismatch.**
   [2026-12-10 Review-driven FFI fixes](2026-12-10-review-driven-ffi-fixes.md)
   wrapped `double2` in `#[repr(transparent)] pub struct double2(core::arch::x86_64::__m128d)`
   under the premise that HIP defines `double2` as a bare
   `double __attribute__((ext_vector_type(2)))` (passed packed in `%xmm0`).
   In the actual C++ HIP headers, `double2` is `HIP_vector_type<double, 2>`,
   a `struct` whose base `HIP_vector_base<double, 2>` is `alignas(16) { double x, y; }`
   in ROCm 7.0+ and `union { ext_vector_type(2) data; struct { double x, y; }; }`
   in ROCm 6.4 and DTK. Under the x86_64 SysV ABI, both shapes classify as
   `(SSE, SSE)` and travel in **two** registers (`%xmm0` and `%xmm1`), confirmed
   by `clang++`, `g++`, and disassembly of `librocsparse.so`
   (`rocsparse_z{nnz,csr2csr}_compress`). The `__m128d` wrapper corrupted the
   second lane (`y`) on both arguments and return values for
   `hipsparseZ{nnz,csr2csr}_compress`, the four DTK `hipsolverSp*` by-value
   entry points, and the four `hipfftCallback{Load,Store}Z` /
   `hipfftJITCallback{Load,Store}Z` callback typedefs, and also forced
   `#![allow(improper_ctypes)]` across every `sys` module and broke non-x86_64
   compilation.
2. **Bitmask C enums emitted as closed Rust `enum`s.**
   `hipMemAllocationHandleType` (stored in `hipMemAllocationProp.requestedHandleTypes`
   and `hipMemPoolProps.handleTypes`) and `hipblasGemmFlags_t` (passed directly
   to `hipblasGemmEx*`) are bitwise-OR flags in C; combining or receiving
   combined flags in a closed `#[repr(u32)] pub enum` is UB in Rust.
3. **`rocprofiler` vs `rccl` `ncclConfig_t` layout drift.**
   `rocprofiler-sdk` (ROCm 7.14+) vendors `ncclConfig_v22800` (88 bytes), while
   `rccl` binds `ncclConfig_v22700` (72 bytes) from the 7.2.4 header snapshot.
   `reuse_body_skip` previously bypassed body validation so `rocprofiler`
   re-exported the shorter 72-byte `rccl` type.
4. **Non-x86_64 (`aarch64`) build blockers.**
   `src/hip/result.rs` and `src/hiprtc/result.rs` hardcoded `i8` buffers and
   `*const i8` pointers where `aarch64-unknown-linux-gnu` has `c_char = u8`,
   and `build.rs` checked only `"lib/x86_64-linux-gnu"`.
5. **Minor bindgen leftovers.**
   `hiprand::sys::__half` lacked `Copy`/`Clone` despite being a trivial 2-byte
   `c_ushort` struct; `rocprofiler::sys::uint3` remained an opaque
   `__BindgenOpaqueArray<[u32; 3usize]>`; dead `__BindgenOpaqueArray{8,16}`
   helpers remained after `float2`/`double2` normalization; and 43 unused
   `__hip_internal_*` C++ STL polyfill types leaked into `hip::sys`.

## Decision

1. **Portable `double2` and `uint3` structs; drop `#![allow(improper_ctypes)]`.**
   `normalize_vector_types()` emits `#[repr(C, align(16))] pub struct double2 { pub x: f64, pub y: f64 }`
   (matching the x86_64 SysV `(SSE, SSE)` calling convention, `cudarc`, and
   `crate::types::Complex64`) while retaining `const fn new`/`x()`/`y()` for
   0.1.x method compatibility, and emits `#[repr(C)] pub struct uint3 { pub x, y, z: c_uint }`.
   `strip_unused_opaque_arrays()` removes `__BindgenOpaqueArray{,8,16}` helpers
   once no references remain, and `merge.rs` no longer emits
   `#![allow(improper_ctypes)]`.
2. **Emit C bitmask enums via `bindgen::Builder::bitfield_enum`.**
   `ModuleConfig::bitfield_enums` configures `hipMemAllocationHandleType`
   (`hip`) and `hipblasGemmFlags_t` (`hipblas`) as `#[repr(transparent)]`
   newtypes with bitwise operators and associated constants. Reusers
   automatically inherit their reuse owners' `bitfield_enums` so cross-module
   reuse checks stay exact.
3. **Replace `reuse_body_skip` with `local_types`.**
   Every reused type now undergoes strict body equality checking against its
   owner. `rocprofiler` keeps `ncclConfig_t = ncclConfig_v22800` locally via
   `local_types: &["ncclConfig_t"]` instead of silently aliasing `rccl`'s
   72-byte `ncclConfig_v22700`.
4. **Fix `aarch64` portability and remaining bindgen leftovers.**
   Use `std::ffi::c_char` in `hip/result.rs` and `hiprtc/result.rs`; select the
   multiarch library search subdir (`lib/x86_64-linux-gnu` vs
   `lib/aarch64-linux-gnu`) from `CARGO_CFG_TARGET_ARCH` in `build.rs`; derive
   `Copy, Clone` on `hiprand::sys::__half` after verifying its single `c_ushort`
   field; and block `"^__hip_internal.*"` in `hip`.

## Consequences

- All 25 by-value struct/union types across the 18 `sys` modules (including
  `double2` arguments and return values) now match C++ on x86_64 byte-for-byte
  with `#![allow(improper_ctypes)]` removed.
- `hiprc` compiles cleanly for `aarch64-unknown-linux-gnu` across all module
  features. (Pre-7.0 `rocm-06040` and DTK snapshots still carry a union in
  `HIP_vector_base`, which is non-HFA on AAPCS64; ROCm 7.0+ matches AAPCS64.)
- `hipMemAllocationHandleType` and `hipblasGemmFlags_t` change from closed
  enums to `#[repr(transparent)]` bitfield structs; existing `Type::VARIANT`
  constant paths stay valid while `|`/`&` flag combinations are now sound.
- `rocprofiler::sys::ncclConfig_t` is distinct from `rccl::sys::ncclConfig_t`
  and matches `rocprofiler-sdk`'s 88-byte `ncclConfig_v22800` layout.
- Verification: `bindings_generator` unit tests, `tests/ffi_types.rs`,
  `tests/hipsparse_gpu.rs` (`hipsparseZ{nnz,csr2csr}_compress` on GPU), live
  linked C++/Rust ABI round-trip checks, `aarch64-unknown-linux-gnu` cross-check,
  and the CI feature matrix.
