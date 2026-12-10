# 2026-12-09 — RCCL module: NCCL 2.x surface, init_all rendezvous

Status: accepted. Implements the `rccl` row of the
[module inventory](2026-12-09-module-inventory.md).

## Context

- RCCL keeps the NCCL 2.x ABI. Header packages: mainline `rccl-dev` ships
  `include/rccl/rccl.h` for 6.4.4, 7.0.2, and 7.2.4; the Radeon channels ship
  no rccl headers at all (`amdrocm-ccl-dev` is hipCCL/thrust, and
  `rocprofiler-sdk/rccl` is interception-only). TheRock installations carry
  newer headers, but they are not in the pinned package snapshots.
- `ncclCommInitRank` is collective: every rank's call blocks until all ranks
  join. Creating several local ranks sequentially on one thread deadlocks;
  cudarc solves this with `ncclCommInitAll`, which initializes one
  communicator per device in a single call.
- cudarc's `nccl` safe surface: `Id`, `Comm` (rank, world size, stream),
  collective methods over `DevicePtr` buffers, and a `Group` batcher.

## Decision

- Bindings come from the 7.2-era union of mainline snapshots, with version
  gates where an entry point is not available throughout: the
  bound NCCL 2.x surface applies to every supported ROCm release. RCCL API
  added after 7.2 stays unbound until a snapshot with those headers is added
  (`--from-install` on a TheRock tree works today). The `pnccl*` forwarding
  wrappers are blocklisted; `rccl/rccl.h` includes HIP headers, so `rccl =
  ["hip"]` and stream handles are reused from `hip::sys`.
- Safe layer follows cudarc: `Id::new`/`from_raw`/`internal`, `Comm` with
  `from_rank` (single rank) and `from_devices` (all local ranks through
  `ncclCommInitAll`, avoiding the sequential-init deadlock), the collective
  set (`broadcast`, `reduce`, `reduce_scatter`, `all_gather`, `all_reduce`,
  `send`, `recv`), `NcclType` scalar mapping, and `Group` for peer-matched
  calls. `Comm` is `Send + Sync`; drop errors defer to the context.
- RCCL-specific extensions bound in `sys` (`ncclCommSplit`, `ncclCommShrink`,
  `ncclCommWindowRegister`, `ncclMemAlloc`, ...) have no safe wrappers yet;
  add them with safe layers when a consumer needs them.

## Consequences

- Tests run on the local two-device box: single-rank collectives in
  `single_rank_all_reduce`, and both devices through `from_devices` plus a
  `Group` batch in `two_rank_all_reduce`. RCCL falls back to host transports
  when P2P is unavailable, so no P2P topology is required.
- The module documents that post-7.2 RCCL header additions are unbound.
