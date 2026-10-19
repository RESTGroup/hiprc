# bindings_generator

Regenerates the committed `sys` bindings in `src/*/sys/mod.rs` from a local
ROCm installation.

```text
cargo run -p bindings_generator -- --rocm-root /opt/rocm/core-7.14
cargo run -p bindings_generator -- --rocm-root /opt/rocm/core-7.14 --only hip
```

Historical header sets (used to gate non-versioned libraries) are produced by
`../scripts/fetch-rocm-headers.sh`, which writes a `manifest.tsv` of
`<version>\t<include dir>` lines (paths are relative to the manifest). Pass
the directory with `--history-dir`.

The generator runs bindgen over each module's `wrapper.h`, then:

- gates `hip` functions by their ELF symbol-version node in `libamdhip64`;
- gates other modules by the first historical header set that declares the
  function (when `--history-dir` is given);
- emits dynamic-loading adapters (one `OnceLock` per symbol) plus an
  `extern "C"` path for `dynamic-linking`;
- writes a single `mod.rs` per module.

`--rocm-root` must contain `include/hip/hip_runtime_api.h` and `lib/`.
