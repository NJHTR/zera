# Contributing to Genesis

Thanks for helping build a fully open research project.

## Ground rules

- **No CLA.** Contributions are accepted under the MIT license.
- **No hardcoded intelligence.** Safety, protocol, and storage may be fixed;
  word meaning, intents, skills, and world models must be learned or verified.
- **No feature without a test.** Every behavior change needs a failing test
  first (or a documented reason why it cannot be tested yet).
- **Be honest in docs.** Record failed experiments and known limits.

## Development setup

```bash
cargo test --workspace
cargo fmt --all -- --check

cd apps/console
pnpm install
pnpm build
```

## Branch model

- `main` — stable releases only.
- `dev` — default integration branch.
- `feat/route-*` — required for a **change of design direction**.
- `feat/*`, `fix/*`, `docs/*`, `chore/*` — normal changes.

Route changes use a branch + worktree + ADR, never a direct edit on `dev`:

```bash
git worktree add ../huggingwd-route-x -b feat/route-x
# write docs/architecture/adr-*.md
# PR to dev
```

See [docs/branching.md](docs/branching.md).

## Pull requests

- Keep the scope small; one behavior per PR.
- Include the acceptance test and the command used to verify it.
- Update the relevant acceptance record in `docs/`.
- Do not commit `data/`, `target/`, `node_modules/`, `dist/`, or secrets.

## Commit messages

Use Conventional Commits:

```text
feat(core): infer preconditions from demo traces
fix(daemon): reject empty action phrase
docs(readme): add Russian translation
```

## Reporting security issues

Do not open a public issue for a vulnerability. See [SECURITY.md](SECURITY.md).
