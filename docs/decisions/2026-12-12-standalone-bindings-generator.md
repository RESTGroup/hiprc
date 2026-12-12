# 2026-12-12 — Exclude `bindings_generator` from `hiprc` workspace

Status: accepted. Supersedes the workspace-member layout note in
[Initial design](2026-10-19-initial-design.md).

## Context

`hiprc/Cargo.toml` originally declared `[workspace] members = [".", "bindings_generator"]`
under the assumption that `cudarc` kept its bindings generator as a workspace
member. In `cudarc`, the root `Cargo.toml` has no `[workspace]` table and
`bindings_generator` is an independent crate in a subdirectory.

Keeping `bindings_generator` inside `hiprc`'s workspace dragged its build-only
dependency graph (`bindgen`, `clang-sys`, `clap`, `syn`, `prettyplease`) into
`hiprc`'s `Cargo.lock`, workspace-wide Cargo commands (`cargo clippy --workspace`,
`cargo test --workspace`, `cargo fmt --all`), and MSRV resolution, and prevented
`hiprc` itself from being included in an outer workspace.

## Decision

- Remove the `[workspace]` section from `Cargo.toml` so `hiprc` is a standalone
  single-package crate, matching `cudarc`.
- Declare an empty `[workspace]` table in `bindings_generator/Cargo.toml` so the
  generator stays independent even if `hiprc` is checked out inside another
  Cargo workspace.
- Invoke, test, lint, and format the generator explicitly via
  `--manifest-path bindings_generator/Cargo.toml` (or from `bindings_generator/`).

## Consequences

- `hiprc`'s dependency resolution and `Cargo.lock` cover only `hiprc` itself
  (`libloading` and optional `half`).
- `cargo check`/`clippy`/`test`/`fmt --all` at the repo root target only
  `hiprc`; CI runs `bindings_generator`'s tests, clippy, and rustfmt via
  `--manifest-path bindings_generator/Cargo.toml`.
- `bindings_generator` still resolves the repository root from
  `CARGO_MANIFEST_DIR`'s parent and reads `../../releases.rs`, so its behavior
  is unchanged whether invoked from the repo root or from `bindings_generator/`.
