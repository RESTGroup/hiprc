# 2026-12-10 — ABI-node features use arithmetic version codes

Status: accepted. Extended by
[DTK is a second ABI family](2026-12-10-dtk-abi-family.md): the same arithmetic
code applies to the DTK axis, and the registry is now split into
`ROCM_NODES` / `DTK_NODES`. The tables and rename history below remain the
ROCm record.

The `rocm-*` features name the ROCm release that introduced each ABI node, but
three labels did not decode arithmetically: `rocm-07200` (ROCm 7.2),
`rocm-10100` (10.1), and `rocm-10200` (10.2). They also did not sort in
release order (`rocm-07140` is numerically below `rocm-07200`, although 7.14
is later). cudarc names its CUDA-version features with the arithmetic code
`major * 1000 + minor * 10` (`cuda-12040` for CUDA 12.4, written
`cuda-{major}0{minor}0` in its build script). hiprc is unpublished, so no
compatibility alias is needed.

Each ABI-node feature is `rocm-` followed by the zero-padded five-digit code
`major * 1000 + minor * 10` of the introducing ROCm release:

| ROCm | feature | max HIP node |
| --- | --- | --- |
| 6.4 | `rocm-06040` | `hip_6.4` |
| 7.0 | `rocm-07000` | `hip_6.5` |
| 7.2 | `rocm-07020` | `hip_7.2` |
| 7.14 | `rocm-07140` | `hip_7.14` |
| 10.0 | `rocm-10000` | `hip_7.15` |
| 10.1 | `rocm-10010` | `hip_10.1` |
| 10.2 | `rocm-10020` | `hip_7.18` |

The generator's `abi_node_features_are_arithmetic` unit test iterates
`nodes(family)` for both registry families, checks every entry against that
formula, uses `features_from` for the suffix list, and asserts release order.
The earlier `ABI_NODES` / `FEATURES_FROM` names are obsolete.

Consequences:

- Renamed: `rocm-07200` → `rocm-07020`, `rocm-10100` → `rocm-10010`,
  `rocm-10200` → `rocm-10020`. `rocm-06040`, `rocm-07000`, `rocm-07140`, and
  `rocm-10000` are unchanged.
- The five-digit width keeps the labels in release order: `06040` < `07000` <
  `07020` < `07140` < `10000` < `10010` < `10020`.
- `Cargo.toml`, `build.rs`, `releases.rs`, generated `cfg` gates, docs, and
  the CI matrix use the new names. No alias features are kept.
