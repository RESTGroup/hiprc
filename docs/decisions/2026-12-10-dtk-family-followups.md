# 2026-12-10 — DTK family follow-ups: feature closure and hipBLAS base types

Status: accepted. Supersedes the feature-closure parts of
[Review-driven FFI fixes](2026-12-10-review-driven-ffi-fixes.md) and
[hipSPARSELt module](2026-12-09-hipsparselt-module.md), and the
`hipblas_common` ownership decision in
[Shared ROCm base types](2026-12-09-shared-sys-base-types.md).

## Context

The DTK integration added a second ABI family, but two earlier decisions were
left unchanged in the accepted records:

- The sparse type owner is `hipsparse`, so a module that reuses those types
  must enable `hipsparse`. The earlier records said the reverse.
- DTK does not ship `hipblas-common/hipblas-common.h`. Binding that header as
  the sole source would leave the DTK family without the shared hipBLAS
  types.

## Decision

1. Feature closure follows type ownership. `hipsparse` owns the shared sparse
   operand enums; `hipsparselt = ["hip", "hipsparse"]` and
   `hipsparse = ["hip"]`. `hipsolver` enables `hip`, `hipblas`, `hipblaslt`,
   and `hipsparse`; `rocprofiler` enables `hip`, `hipfile`, `rccl`, and
   `roctx`.
2. `hipblas_common::sys` binds `hipblas/hipblas.h` for both families. The
   module remains the shared owner for the base types re-exported by
   `hipblas` and `hipblaslt`, and it is compiled when either feature is
   enabled. `hipblas-common.h` is no longer the module's binding input.
3. The ABI-node arithmetic test iterates `nodes(family)` and uses
   `features_from`; the earlier `ABI_NODES` / `FEATURES_FROM` names are
   obsolete. This is a test-description correction, not a new decision.

## Consequences

- Enabling `hipsparselt` builds `hipsparse`; enabling `hipsparse` does not
  build `hipsparselt`.
- Both toolkit families generate the same shared hipBLAS base-type module.
- The accepted rationale in the older records remains historical; this record
  is authoritative for the closure and header-source questions above.
