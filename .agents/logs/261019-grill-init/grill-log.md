# Grilling log — hiprc design session 2026-10-19

Status: **completed** (3 rounds, frontier empty, shared understanding reached)

Method: /grill-me with mattpocock-skills:grilling — design-tree grilling; each round asked the full frontier (questions whose prerequisites were settled) with recommended answers; user's answers reshaped the tree. Facts gathered by subagents (never asked of the user); decisions were the user's.

## Subagent comprehension work

Five parallel comprehension/survey agents converged before Round 1 (cudarc v0.19.10 @ ~/Git-Others/cudarc, ROCm 7.14 @ /opt/rocm/core-7.14):
- cudarc architecture (features/build.rs/bindings_generator/CI/no-std)
- cudarc driver module (sys/result/safe layering, ownership model)
- cudarc runtime + nvrtc (unsafe-only runtime; compile→load→launch pipeline)
- cudarc library wrappers (per-lib anatomy, coverage tiers)
- ROCm 7.14 local survey (lib/header inventory, ABI, Rust-crate landscape)

Two more for Round 2: ROCm release history with dates (web), rocmrc + cubecl source survey (~/Git-Others). One follow-up verification pass on the ROCm history (6.5 / ABI-node questions). All notes live in a git-ignored local scratch area; survey files were moved out of .agents/logs after the session per user instruction.

## Rounds

### Round 1 — frontier: positioning through cudarc-shape compatibility (15 questions, Q1-Q15)
Settled: general-purpose public crate from day one (rstsr motivates but doesn't gate); fresh crate, rocmrc/cubecl reference only; full counterpart module set in scope; unified `hip` module (no driver/runtime split); `rocm-MMmm0` scheme refined later (Q5 open tails → R2); cudarc-style offline bindings generator with committed output; dynamic-loading default + dynamic-linking, no static; library-path env override + unsafe explicit-path API (cudarc deviation); device-bound HipContext + event-tracked slices; auto-arch hipRTC (CodeObject enum, hipModuleLoadData); HipError(pub hipError_t) taxonomy; no-std dropped; local GPU testing only (2× gfx1201); hiprc/MIT-Apache/edition-2024; naming kinship, no trait layer.

### Round 2 — frontier: versioning, crate layout, library backends (Q16-Q24c3)
New facts: ROCm 8/9 skipped, 10.x ships HIP 7.15+; 7.3-7.13 never shipped (TheRock previews); ABI nodes sparse/non-contiguous; TheRock install layout at 7.14; rocmrc's 7.2.4 cliff + single-sourcing failure; cubecl-hip-sys HIP-patch axis; per-library soname majors.
Settled: floor ROCm 6.4; ABI-node features named by introducing release (rocm-06040/07000/07200/07140/10000); detection env>hipconfig>.info; one bindings set per ABI node from interval-newest headers; single crate (rebutted user's FFI/wrapper two-crate idea); hipModule*+hipLibrary* both (user chose both-new-default over my old-only rec); per-lib tiers mirror cudarc; hip AND roc backends (user chose both over my hip-only rec); in-memory hipRTC headers; rocmrc-style log hardening; GfxArch newtype; feature defaults mirror cudarc; README support table; bindings committed plain, <10 MB/file (AGENTS.md rule amended); rocmrc-architecture generator with single-sourced version list; tarball+checksum canonical input, local 7.14 bootstrap.

### Round 3 — frontier: module depth, staging, CI (Q25-Q39)
User deviations from recs: rocSOLVER added alongside rocBLAS (Q25); unified memory richer than cudarc (Q31); release staging user-controlled with semver assumed (Q36); examples match whatever is implemented (Q34).
Settled: hipModule/hipLibrary cfg-routed dual path (rocm-07200+ → new family); types.rs half-crate f16 feature, fp8 raw-only, fp4/fp6 skipped; error_state deferred Drop errors crate-wide (zero Drop panics); hiprtcLink/fatbin deferred; graphs capture-only; unified memory + hipMemAdvise & friends; external memory + hipIpc result wrappers; HostSlice mirrored; ubuntu-only compile CI + no-default-features job; stream three-way story with cached special-stream Arcs; hipsparselt result-only; MIOpen cudnn-legacy-tier in later stage.

## Outcome
- Consolidated decisions: `.agents/logs/261019-grill-init/hiprc-design-decisions.md` (includes explicitly-not-implemented-first list).
- Grounding material + all Q&A: local scratch records, not git-tracked.
- Repo state at session end: AGENTS.md amended (large-files bindings exception), CLAUDE.local.md records local resources + GPUs. No hiprc code written — grilling rules; scaffolding v0.1 is the next step when user directs.

## Notable traps documented (from comprehension work, to avoid in implementation)
- Never derive HIP version from ROCm version ≥ 10; read hip_version.h / rocm_version.h independently.
- rocm-06500-style per-minor features would encode phantom versions (6.5 never shipped; hip_6.5 introduced by ROCm 7.0.0).
- Per-library soname majors are facts (rocblas .so.5, hipblaslt .so.1), not ROCm-major-derived.
- Bindgen output from newer headers than the runtime breaks dlopen (hip_7.16 not found) — ABI-node gating is correctness, not luxury.
- rocmrc's failure modes: unversioned HIP snapshot, 4-place version-list duplication, Drop unwraps, closed arch enum, soname derivation bug.
- cudarc's own gaps not to inherit: nvrtc numHeaders=0 (no in-memory headers), never-constructed GetLogError/DestroyError variants, no compile/module cache, use_fast_math flag bug.
