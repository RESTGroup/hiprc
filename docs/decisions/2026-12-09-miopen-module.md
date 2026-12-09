# 2026-12-09 — MIOpen module: generated result tier, safe layer deferred

Status: accepted. Implements the `miopen` row of the
[module inventory](2026-12-09-module-inventory.md), amended from the
inventory's "safe tier" plan.

## Context

- MIOpen ships in every supported ROCm release: mainline `miopen-hip-dev`
  (6.4–7.2.4) and Radeon `amdrocm-dnn-dev` (7.14+); no mainline package
  covers 7.14+, so the Radeon channel fills in. ~226 entry points returning
  `miopenStatus_t`: handles, tensor/convolution descriptors, operators
  (convolution, pooling, activation, softmax, batch norm, RNN), and the
  fusion API.
- The inventory planned a safe tier modeled on cudarc's cudnn. MIOpen's API
  diverges from cuDNN enough that a safe layer needs its own design rather
  than a cudnn translation; the generated surface has no such ambiguity.

## Decision

- `miopen = ["hip"]`, opt-in, no ABI-node floor; sys + generated result,
  no safe layer for now.
- The safe layer is recorded as deferred until a consumer needs it — the
  fused-operator and workspace-query idioms differ per primitive, so a
  generic wrapper would hide real knobs.

## Consequences

- GPU test covers handle + version + 4-D tensor descriptor round-trip;
  operator-level tests come with the safe layer.
- MIOpen kernels are gfx-code-object-gated: this install reports version
  3.6.2 (Radeon channel ships its own versioning), so the test only asserts
  a ≥ 3 floor.
