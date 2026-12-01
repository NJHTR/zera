# Changelog

All notable changes to Zera are documented here.

## [Unreleased]

### Added

- M3.5: `SkillPlanner` binds a learned skill's postcondition parameters to the
  goal, checks preconditions, and scores candidates with world-model confidence.
- M3.5: `Agent::prepare_skill` enforces preconditions before execution and
  reports missing facts.
- M3.5: prediction/observation mismatch triggers replanning.
- M3.5: `FileSandbox` file-only actuator (`write_file`, `read_file`,
  `make_dir`) with path-traversal rejection.
- API: `POST /api/plan_skill`, `POST /api/prepare_skill`.

## [0.1.0] — 2026-12-01

### Added

- Rust core (`zera-core`): persistent memory, word grounding, action
  patterns, skill library, symbolic world model, runtime loop.
- M1: action phrases learned from a teacher; hardcoded verb table removed.
- M2: one demonstration becomes a parameterised skill; new objects reuse it.
- M2.5: two demonstrations discover parameters automatically.
- M3: precondition inference from traces; symbolic world model with confidence;
  multi-step plan; tool-failure replanning with a bounded retry count.
- HTTP daemon (`zera-daemon`) on `127.0.0.1:8787`.
- TypeScript teaching console (Vite + React).
- Design docs, acceptance records, branch/worktree policy, open-source policy.
- CI workflow for Rust tests/format and console build.
- README translations: English, Simplified Chinese, Japanese, German, French,
  Russian.

### Known limitations

- The planner selects one skill at a time and does not compose skills yet
  (M3.6).
- The daemon's plan endpoint uses an empty world model; confidence is 0 there.
- The file sandbox is not yet wired into the agent/daemon.
