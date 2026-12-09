# hiprc: Rust language HIP/ROCm FFI binding and wrapper

This project is HIP/ROCm counterpart to cudarc.

## Important notices to AI code agent

- **Local configuration**: This file (`AGENTS.md` / `CLAUDE.md`) is always read first. If `AGENTS.local.md` or `CLAUDE.local.md` exists at the current repository root, read it as well: it supplements this file, and where explicitly stated, overrides it. It is per-developer and gitignored.
- When writing or reviewing rstsr-core (and trait/device crate) internals, read `rules/code-concepts.md` of this repository first.
- **Git commit rule**: Please follow skill `git-commit-coauthor` when git commit or opening PRs, and skill `pr-writeup` for PR titles and bodies. Code agent is not supposed to automatically commit codes, even given enough permissions (unless user explicitly instructs in session).
- **Write in English**: The user may interact in any language (Chinese, English, for example). As AI agent, communicate in the same language as the user. However, code, code comments, documentation, and commit messages should always be in English.
- **Code comments be concise and descriptive, not explanatory**: In many situations, code can explain itself. Some AI models can be too verbose in code comments if no harness restrictions. Make comments concise. Limit non-docstring comments to 1-2 lines, no more than 4 lines; break this rule unless very necessary. Docstring are for API callers; detailed docstring is better, but do not expand explanation on algorithms and techniques in docstring comments.
- **Create new branch for edits**: Except for trivial edits (typo, formatting) or version release commits, create a new branch for any edits. Do not commit to main branch directly.
- **Large files**: If you find large or bulky files in a published repository — especially ones that are or would be handled via `.gitignore` — do not act on your own: ask the user. Whether such files stay ignored, get tracked (possibly via Git LFS), or get deleted is the maintainer's decision. Pre-generated bindings files are acknowledged exceptions: keep each single file under 10 MB; total repo size may be large.
- **Record decisions, not sessions**: durable design decisions go to
  `docs/decisions/` as dated records (see its `README.md`) and are reviewed
  with the code. Session logs are local working notes in `.agents/logs/`
  (gitignored); never commit them.
