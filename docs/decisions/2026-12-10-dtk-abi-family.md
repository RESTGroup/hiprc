# 2026-12-10 — DTK is a second ABI family

Status: accepted.

Superseded in part by [2026-12-23 cross-family FFI canonicalization](2026-12-23-cross-family-ffi-canonicalization.md):
additional ABI-equivalent spellings are canonicalized, and the remaining
gated differences are recorded there.

DTK (Hygon DCU Toolkit) is a ROCm-derived toolkit for Hygon DCUs. It packages
HIP and the math libraries but releases on its own version axis; its patch
releases also change the packaged HIP version:

| DTK | packaged HIP | HIP ELF node |
| --- | --- | --- |
| 25.04.4 | 6.3.25521 | `hip_6.3` |
| 26.04.1 | 6.3.26255 | `hip_6.3` |
| 26.10 | 7.2.26365 | `hip_7.2` |

The DTK release number is not a ROCm release number, so the existing `rocm-*`
axis cannot represent it. The version registry in `releases.rs` is split into
two families:

- `AbiFamily::{Rocm, Dtk}`; `ROCM_NODES` and `DTK_NODES`, oldest first.
- `nodes(family)`, `node_for(family, major, minor)`,
  `feature_for(family, major, minor)`, and
  `features_from(family, feature)`.
- A feature belongs to exactly one family. Enabling more than one ABI feature
  in total, including one from each family, is a build error in `build.rs`.

DTK features use `dtk-` followed by the zero-padded arithmetic code
`major * 1000 + minor * 10 + patch`, with the patch slot normalized to 0 for
the committed nodes: `dtk-25040`, `dtk-26040`, `dtk-26100`. DTK 25.04.4 and
26.04.1 therefore map to their minor's feature; a patch release reuses that
node until a new ABI needs a separate feature.

## Snapshot and module policy

The manifest uses `dtk-<version>` labels. `snapshots.rs` parses the family from
the label and reads the packaged HIP version from `hip/hip_version.h`; the
generator's pre-7.0 normalizations are keyed on that HIP version, not on the
toolkit version. A DTK 26.10 snapshot therefore gets HIP 7.x shapes even though
its packaged HIP 7.2 is older than ROCm 7.14's HIP.

The bound module surface follows the headers that actually ship. All three
DTK snapshots carry the same set: `hip`, `hiprtc`, `hipblas`, `hipblaslt`,
`hipfft`, `hiprand`, `hipsolver`, `hipsparse`, `rocblas`, `rocsolver`,
`miopen`, `rccl`, and `roctx`.

- DTK ships no hipTensor, hipFile, hipSPARSELt, or rocprofiler-sdk headers.
  Those features fail at build time for every DTK node. On ROCm, hipTensor,
  hipFile, and rocprofiler-sdk have ABI-node floors; hipSPARSELt has none.
  DTK does carry the older `rocprofiler/v2` headers, but the `rocprofiler`
  feature binds rocprofiler-sdk.
- `build.rs` additionally checks `BINDINGS_DTK_VERSIONS` in the selected
  module's generated `sys`; a module without DTK coverage fails with a clear
  "no DTK header snapshot" error instead of producing an empty or half-gated
  API.

The fetch script downloads the full DTK tarball and extracts a curated set of
public component include trees plus the archive's top-level include. The
top-level include carries the real public headers while some component trees
carry only deprecated wrappers; the script copies components first, then the
top-level include, then hip last so hip wins. Components hiprc does not bind
(such as hipcub, hipdnn, rocprim, rocthrust, rocalution, and opencl) and
compiler/CUDA/internal trees are skipped; the latter carry conflicting copies
of `hsa/` and standard headers. The script also normalizes the pre-26.10
`roctx.h` layout to `roctracer/roctx.h`. The snapshot's `SOURCE` file records
the merged component trees. A component absent from `SOURCE` does not mean the
header is absent: the top-level include may still provide it. The full tarball
is cached under `sources/dtk-<version>.tar.gz` for reruns.

## Detection

An explicit `dtk-*` feature is authoritative. Otherwise, in order:

1. `HIPRC_DTK_VERSION` (with `HIPRC_DTK_ROOT` when set; an automatically
   detected root is used only when its release matches);
2. `HIPRC_DTK_ROOT`, reading the version from the path or DTK's
   `.dtk_version` / `.info/rocm_version`;
3. a `HIP_PATH` / `HIPRC_ROCM_ROOT` / `ROCM_PATH` / `hipconfig --path` under a
   `dtk-<version>` directory;
4. the existing ROCm environment and `hipconfig` detection;
5. an installed `/opt/dtk-*` (newest), only when no ROCm installation was
   found.

`hipconfig --version` must not be used for DTK: it reports the packaged HIP
version (6.3 or 7.2), not the toolkit release. The build reads the DTK version
from the path or the explicit variable, and emits `hiprc_family="dtk"` plus
`HIPRC_ABI_FAMILY=dtk`.

## FFI policy

DTK and ROCm headers agree on most declarations. The merge keeps one emitted
item when the token streams are identical and gates it by the union of the
features from both families. Differences are handled in this order:

1. **ABI-equivalent type or spelling difference** — normalize in the
   generator so one FFI covers both. Examples: `hipCtxGetApiVersion`'s
   `int*` versus `unsigned int*`, `hipMemcpy3DPeer`/`Async` constness,
   `hipGraphBatchMemOpNodeSetParams` constness, and the hipBLASLt FP8 field
   named `data` instead of `__x`.
2. **Same name, real layout difference** — emit one gated entry per family.
   Examples: `hipDeviceProp_t_v2` (DTK's 1480-byte struct versus ROCm's
   1472-byte `hipDeviceProp_tR0600`), `hipXtDesc_t`, `HIP_MEMSET_NODE_PARAMS`,
   and `hipKernelNodeAttrValue`.
3. **Different argument count** — separate FFI entries. Example:
   `hipDeviceGetTexture1DLinearMaxWidth` (DTK takes an extra argument).
4. **Different exported symbol** — separate FFI entries and keep the symbol
   spelling. All three supported DTK releases export `hipCreateSurfaceObject`,
   `hipDestroySurfaceObject`, and the `hipSurfObject*` family with C++ mangled
   names, while ROCm exports the unmangled names. The generator honors
   bindgen's `#[link_name]` for DTK declarations, drops bindgen's leading
   U+0001 marker, and ignores `#[link_name]` for ROCm-only declarations
   because the ROCm libraries export the unmangled spelling.

Reuse entries are resolved against the owner's gates: a module only re-exports
a type from its owner when the owner exposes it under every feature the reuser
supports. DTK-only hip GL types and ROCm-only rocprofiler GL types therefore
stay separate instead of producing a broken cross-module `pub use`.

## Device properties

DTK has a 792-byte legacy `hipDeviceProp_t` and the 1480-byte
`hipDeviceProp_t_v2`; HIP 7.2's `hipDeviceProp_tR0600` is 1472 bytes.
`_v2` carries the legacy fields plus `gcnArch`, but its layout is not
compatible with either ROCm struct. `hip::result::DeviceProperties` aliases
`hipDeviceProp_t_v2` under `hiprc_family="dtk"` and `hipDeviceProp_tR0600`
under ROCm; device queries call the matching `hipGetDeviceProperties_v2` /
`hipGetDevicePropertiesR0600`.

## Linking and runtime lookup

DTK installs under `/opt/dtk-<version>` (or `/opt/dtk`), with
`libgalaxyhip.so` and a `libamdhip64.so` symlink. The sonames are shared with
ROCm, so a DTK build must never put `/opt/rocm` in its link search path; the
build searches only DTK roots. Runtime lookup uses `HIPRC_DTK_LIB_PATH` for
DTK builds and `HIPRC_ROCM_LIB_PATH` for ROCm builds, without crossing
families. DTK builds try the
unversioned soname first (`libamdhip64.so`, `libhiprtc.so`, ...), because DTK
installs those symlinks and a versioned ROCm soname such as
`libamdhip64.so.7` can otherwise resolve to a ROCm installation in the default
loader path.
