# bindings_generator

Regenerates the committed `sys` bindings in `src/*/sys/mod.rs` from a local
ROCm installation.

```text
cargo run -p bindings_generator -- --rocm-root /opt/rocm/core-7.14
cargo run -p bindings_generator -- --rocm-root /opt/rocm/core-7.14 --only hip
```

The generator runs bindgen over each module's `wrapper.h`, then:

- gates `hip` functions by their ELF symbol-version node in `libamdhip64`;
- emits dynamic-loading adapters (one `OnceLock` per symbol) plus an
  `extern "C"` path for `dynamic-linking`;
- writes a single `mod.rs` per module.

`--rocm-root` must contain `include/hip/hip_runtime_api.h` and `lib/`.
