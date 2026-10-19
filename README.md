# hiprc

Rust HIP/ROCm FFI bindings and safe wrappers — the AMD counterpart to
[cudarc](https://github.com/chelsea0x3b/cudarc).

```rust
use hiprc::hip::{HipContext, LaunchConfig, PushKernelArg};

let ctx = HipContext::new(0)?;
let stream = ctx.default_stream();
let a = stream.clone_htod(&[1.0f32, 2.0, 3.0])?;
let host = stream.clone_dtoh(&a)?;
```

## Status

Early `0.1`. The API follows cudarc's shape closely so code can be ported by
rename; it is not a compatibility layer.

| module | tier | status |
| --- | --- | --- |
| `hip` | context, streams, events, slices/views, modules, graphs, unified memory | implemented |
| `hiprtc` | compile to code object, auto device architecture | implemented |
| `hipblas` | handle + gemm/gemv/asum/grouped-gemm traits | implemented |
| `hipblaslt` | matmul descriptors, epilogues, heuristics | implemented |
| `hiprand` | generator + fill traits | implemented |
| `hipfft`, `hipsparse`, `hipsparselt`, `hipsolver`, `miopen`, `rccl`, `roctx`, `rocprofiler`, `hipfile`, `rocblas`, `rocsolver` | later stages | planned |

## Supported ROCm versions

The version axis follows the HIP ELF ABI nodes exported by `libamdhip64`,
named after the ROCm release that introduced them. ROCm 8 and 9 were never
released; ROCm 10.x ships HIP 7.15 and newer.

| feature | ROCm release | newest HIP ABI node |
| --- | --- | --- |
| `rocm-06040` | 6.4 | `hip_6.4` |
| `rocm-07000` | 7.0 | `hip_6.5` |
| `rocm-07200` | 7.2 | `hip_7.2` |
| `rocm-07140` | 7.14 | `hip_7.14` |
| `rocm-10000` | 10.0 | `hip_7.15` |

With no `rocm-*` feature, the version is detected at build time from
`HIPRC_ROCM_VERSION`, then `hipconfig --version`, then `.info/version` files
under the usual installation roots.

## Linking

Dynamic loading is the default: no ROCm libraries are needed at build time,
and symbols resolve on first use. Enable `dynamic-linking` to link directly
against the libraries. There is no static-linking mode (no static HIP runtime
exists).

Runtime library lookup honors `HIPRC_ROCM_LIB_PATH` (colon-separated
directories), `HIPRC_LIB_<NAME>` (an explicit library file), `LD_LIBRARY_PATH`,
and the build-time installation path.

## Installation

```toml
[dependencies]
hiprc = { version = "0.1", features = ["rocm-07140"] }
```

Prerequisites:

- Rust 1.85+ (edition 2024).
- A ROCm installation when building with `dynamic-linking`; none for the
  default dynamic-loading mode.
- For regenerating bindings: `bindgen` and `rustfmt`.

## Examples

```text
cargo run --example alloc
cargo run --example saxpy --features hiprtc
cargo run --example streams
```

GPU tests are ignored by default:

```text
cargo test --features hiprtc -- --ignored
```

## Platform notes

Linux is the supported platform. The dynamic-loading path is portable in
principle, but the library names and detection logic target ROCm's Linux
install layouts; Windows HIP SDK is untested.

ROCm 10 and newer no longer share HIP's major version. Always read
`hip_version.h`/`rocm_version.h` independently rather than deriving one from
the other.

## Bindings

`bindings_generator` regenerates the committed `sys` bindings from a local
ROCm installation:

```text
cargo run -p bindings_generator -- --rocm-root /opt/rocm/core-7.14
```

To gate functions of libraries that do not version their symbols, fetch the
historical header sets once and pass the manifest directory:

```text
scripts/fetch-rocm-headers.sh
cargo run -p bindings_generator -- \
    --rocm-root /opt/rocm/core-7.14 \
    --history-dir ~/rocm/downloads/hiprc-rocm-headers
```

HIP symbols are gated by their ELF ABI node, so calling an API newer than the
selected `rocm-*` feature is a compile error rather than a runtime `dlopen`
failure. Libraries that do not version their symbols (hipBLAS, hipBLASLt,
hipRAND, hipRTC) are gated the same way from the historical header sets: a
function is enabled from the first ROCm release whose headers declare it.
Without `--history-dir` those modules are generated ungated.

## License

MIT OR Apache-2.0.
