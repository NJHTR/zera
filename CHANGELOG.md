# Changelog

All notable changes to Genesis are documented here.

## [0.1.0] — 2026-12-01

### Added

- Rust core (`genesis-core`): persistent memory, word grounding, action
  patterns, skill library, symbolic world model, runtime loop.
- M1: action phrases learned from a teacher; hardcoded verb table removed.
- M2: one demonstration becomes a parameterised skill; new objects reuse it.
- M2.5: two demonstrations discover parameters automatically.
- M3: precondition inference from traces; symbolic world model with confidence;
  multi-step plan; tool-failure replanning with a bounded retry count.
- HTTP daemon (`genesis-daemon`) on `127.0.0.1:8787`.
- TypeScript teaching console (Vite + React).
- Design docs, acceptance records, branch/worktree policy, open-source policy.
- CI workflow for Rust tests/format and console build.
- README translations: English, Simplified Chinese, Japanese, German, French,
  Russian.

### Known limitations

- The planner does not yet use the world model to choose actions (M3.5).
- Skill preconditions are not enforced by the agent before execution.
- The executor is a symbolic demo, not a real sandbox.
- No continuous/visual world model, autonomy, or culture yet.
