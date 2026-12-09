# 2026-12-09 — hipTensor module: result level, ROCm 7.2 floor

Status: accepted. Implements the `hiptensor` row of the
[module inventory](2026-12-09-module-inventory.md).

## Context

- hipTensor's C API (`hiptensor.h`, hipTensor 2.2.0) appears in ROCm 7.2; the
  1.x line and 2.0.0 are C++-only. The API mirrors cuTENSOR 2.x: handle,
  tensor and operation descriptors, plan preference, plan, workspace
  estimate, and execute entry points for contraction, trinary contraction
  (ROCm 7.14 / hipTensor 2.3.0), reduction, permutation, and elementwise
  binary/trinary operations. Compute types are plain enums, unlike cuTENSOR's
  opaque descriptors.
- cudarc's `cutensor` module is `sys` + `result` with no safe layer, and
  rstsr-cuda's `cutensor_wrap` builds on `cudarc::cutensor::sys`.
- Header packages: `hiptensor-dev<release>` on mainline repositories (7.2
  onward), `amdrocm-hiptensor-dev<minor>` on Radeon channels. Dev debs are
  headers only (~13 KB).
- The header uses `int32_t` without including `<stdint.h>`/`<cstdint>`, so the
  bindgen wrapper includes `<cstdint>` first.
- `hiptensorLoggerSetFile(FILE*)` would drag the glibc `FILE` struct into the
  generated bindings and fight the shared-`sys` reuse machinery; the sibling
  `hiptensorLoggerOpenFile` covers file logging.

## Decision

1. **Tier and scope.** `sys` + `result`, matching cudarc. No `safe` layer:
   descriptor, plan, and callback lifetimes stay with the caller. The
   result layer wraps every tensor-semantics function with `&[i32]` mode
   slices and `MaybeUninit` out-params; `hiptensorLogger*` stays `sys`-only
   (no tensor semantics, mirroring rstsr's cutensor wrapper policy).
2. **Feature floor.** `hiptensor = ["hip"]` is opt-in. `build.rs` rejects the
   feature with `rocm-06040` or `rocm-07000` — pairing with an older ABI node
   must fail at build time, not at `dlopen`. The generator emits no
   `hiptensor` items for pre-7.2 snapshots (the header is absent), and the
   trinary-contraction pair gates to `rocm-07140` and newer.
3. **Logger deviation.** `hiptensorLoggerSetFile` is blocklisted in the
   generator because the glibc `FILE` struct is not portable to mirror; the
   remaining logger entry points stay in `sys`.
4. **Device support honesty.** hipTensor documents CDNA support only
   (gfx908/90a/942/950). On unsupported GPUs the library returns
   `ARCH_MISMATCH` for f32/f64 contraction, or — as probed on the local
   gfx1201 — accepts f16 contraction and permutation while silently writing
   no data or ignoring the mode mapping. GPU tests therefore verify numerics
   and skip with a message when the device cannot serve the operation
   instead of asserting on library bugs.

## Consequences

- rstsr-style einsum ports can translate against `hiptensor::sys` and
  `hiptensor::result` by renaming from `cutensor_wrap`.
- The generator gained a `block_types` config: type names blocked outright,
  used here for the `_IO_FILE`/`FILE` family.
- The reuse check now compares declaration bodies only; a reusing module's
  re-export keeps its own snapshot gate, which is narrower than the owner's
  for a module that starts at ROCm 7.2.
- Numeric coverage of contraction/reduction waits for CDNA hardware; the
  committed GPU tests cover the version/cache surface everywhere and the
  full pipeline only where the library supports it.
