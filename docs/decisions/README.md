# hiprc decision records

Dated snapshots of hiprc's design and workflow decisions. A decision is not
edited in place: when it changes, add `YYYY-MM-DD-<slug>.md`, link it from the
record it supersedes, and add it here. Where records disagree, the newest one
wins; older records stay for their rationale. Newest first.

| Date | Record | Status |
| --- | --- | --- |
| 2026-12-23 | [Cross-family FFI canonicalization](2026-12-23-cross-family-ffi-canonicalization.md) | accepted; canonicalizes ABI-equivalent aliases and constness to the newest ROCm form, adds DTK aliases, and normalizes merge-only trailing commas; supersedes in part the pre-7.0 and DTK FFI policy records |
| 2026-12-13 | [cudarc compat layer: review fixes](2026-12-13-cudarc-compat-review-fixes.md) | accepted; supersedes in part the cudarc-compatible names record: lossy names are withheld, the module mirrors cudarc's surface strictly, native hiprc grows where an adapter stood in, tests and CI |
| 2026-12-12 | [cudarc-compatible names behind `import-as-cuda`](2026-12-12-cudarc-compat-layer.md) | accepted; supersedes the trait-level compatibility deferral in the initial design record, narrows the raw-accessor rule of the safe-wrapper parity record; amended 2026-12-13 |
| 2026-12-12 | [Exclude `bindings_generator` from `hiprc` workspace](2026-12-12-standalone-bindings-generator.md) | accepted; supersedes the workspace-member layout note in the initial design record |
| 2026-12-12 | [FFI bindgen fixes: portable `double2` ABI, bitfield enums, `ncclConfig_t` ownership, and `aarch64` portability](2026-12-12-ffi-bindgen-fixes.md) | accepted; supersedes item 2 of the review-driven FFI fixes record |
| 2026-12-10 | [DTK family follow-ups: feature closure and hipBLAS base types](2026-12-10-dtk-family-followups.md) | accepted; supersedes parts of the hipSPARSELt, review-driven FFI, and shared-base-type records |
| 2026-12-10 | [DTK is a second ABI family](2026-12-10-dtk-abi-family.md) | accepted; FFI policy expanded by the cross-family canonicalization record |
| 2026-12-10 | [ABI-node features use arithmetic version codes](2026-12-10-abi-node-feature-names.md) | accepted; extended by the DTK record |
| 2026-12-10 | [Review-driven FFI fixes: variadic declarations, vector types, feature closure, detection, and rocm-07020 routing](2026-12-10-review-driven-ffi-fixes.md) | accepted |
| 2026-12-09 | [rocprofiler-sdk module: generated result tier, tool-mode limits](2026-12-09-rocprofiler-module.md) | accepted |
| 2026-12-09 | [MIOpen module: generated result tier, safe layer deferred](2026-12-09-miopen-module.md) | accepted |
| 2026-12-09 | [rocBLAS and rocSOLVER modules: native backends, generated result](2026-12-09-rocblas-rocsolver-modules.md) | accepted |
| 2026-12-09 | [hipSPARSE module: generated result tier, no safe layer](2026-12-09-hipsparse-module.md) | accepted |
| 2026-12-09 | [hipSOLVER module: generated result tier, thin handle](2026-12-09-hipsolver-module.md) | accepted |
| 2026-12-09 | [Generated result tier for large libraries](2026-12-09-generated-result-tier.md) | accepted |
| 2026-12-09 | [hipSPARSELt module: result level, no cudarc counterpart](2026-12-09-hipsparselt-module.md) | accepted |
| 2026-12-09 | [hipFile module: result level, ROCm 7.14 floor](2026-12-09-hipfile-module.md) | accepted |
| 2026-12-09 | [RCCL module: NCCL 2.x surface, init_all rendezvous](2026-12-09-rccl-module.md) | accepted |
| 2026-12-09 | [ROCTX module: legacy surface, standalone feature](2026-12-09-roctx-module.md) | accepted |
| 2026-12-09 | [hipTensor module: result level, ROCm 7.2 floor](2026-12-09-hiptensor-module.md) | accepted |
| 2026-12-09 | [Shared ROCm base types across sys modules](2026-12-09-shared-sys-base-types.md) | accepted |
| 2026-12-09 | [hipFFT module: classic safe layer, result-level Xt](2026-12-09-hipfft-module.md) | accepted |
| 2026-12-09 | [Module inventory amendment: hipTensor](2026-12-09-module-inventory.md) | accepted |
| 2026-12-09 | [Pre-7.0 FFI shape normalization](2026-12-09-pre-v7-ffi-shape-normalization.md) | accepted; superseded in part by the cross-family canonicalization record for ABI-equivalent spellings |
| 2026-12-09 | [Pre-7.0 hipBLAS complex types](2026-12-09-pre-v7-hipblas-complex-types.md) | accepted |
| 2026-12-09 | [hip::safe parity with cudarc](2026-12-09-safe-wrapper-parity.md) | accepted |
| 2026-12-09 | [Agent artifacts: decisions vs session logs](2026-12-09-agent-artifacts.md) | accepted |
| 2026-10-19 | [Initial design](2026-10-19-initial-design.md) | accepted |
