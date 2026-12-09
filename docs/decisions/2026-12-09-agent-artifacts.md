# 2026-12-09 — Agent artifacts: decisions vs session logs

Status: accepted.

## Context

Session logs were tracked in `.agents/logs/`, mixed with the initial design
record, and therefore entered the published crate tarball. Unreviewed session
text also became permanent; the log from the 2026-12-09 housekeeping session
contained an incorrect diagnosis that was later corrected.

## Decision

- Durable decisions are dated records in `docs/decisions/`, reviewed with the
  code. A changed decision gets a new dated record that supersedes the old
  one; the old record stays for its rationale.
- Session logs are local working notes in `.agents/logs/` (gitignored) and
  are never committed.
- `AGENTS.md` states the rule; this directory's `README.md` is the index.
