# Branching & Worktrees

Genesis uses a small, explicit branch model so that **design direction changes**
do not silently contaminate the integration branch.

## Branches

| Branch | Purpose | Rules |
|---|---|---|
| `main` | stable releases | only merged from `dev` after acceptance |
| `dev` | default integration | all normal work lands here first |
| `feat/route-*` | design direction change | required, with ADR + worktree |
| `feat/*` | feature | branch from `dev`, PR to `dev` |
| `fix/*` | bug fix | branch from `dev`, PR to `dev` |
| `docs/*` | documentation | branch from `dev` |
| `chore/*` | build/tooling | branch from `dev` |

> Until the first public release, only `dev` exists. `main` is created from
> `dev` at `v0.1.0`, then becomes release-only.

## When the route changes

A route change means at least one of:

- the loop structure changes (e.g. model-based planning replaces fixed plans);
- a hardcoded boundary moves (e.g. language becomes learned);
- a new research assumption invalidates an existing acceptance record;
- the primary evaluation metric changes.

Do **not** edit `dev` directly. Use a worktree:

```bash
# from the main checkout
git fetch origin
git worktree add ../huggingwd-route-x -b feat/route-x origin/dev
cd ../huggingwd-route-x
```

Then:

1. write `docs/architecture/adr-<n>-<topic>.md` with context, decision,
   alternatives, risks, and migration plan;
2. update the roadmap and acceptance criteria;
3. implement behind tests;
4. open a PR to `dev` with the ADR linked;
5. after review, squash/merge into `dev`;
6. remove the worktree:

```bash
git worktree remove ../huggingwd-route-x
```

## Worktrees for parallel work

```bash
# a feature
git worktree add ../huggingwd-feat-planner -b feat/skill-planner origin/dev

# a docs branch
git worktree add ../huggingwd-docs -b docs/m3-notes origin/dev
```

Worktrees share the object database but have independent working directories.
Do not run two worktrees against the same `data/` directory.

## Commit convention

Conventional Commits:

```text
feat(core): infer preconditions from demo traces
fix(daemon): reject empty action phrase
docs(readme): add Russian translation
chore(ci): cache pnpm store
```

## Release flow

1. `dev` passes CI and acceptance records.
2. Open `dev` → `main` PR.
3. Tag `v0.x.y` on `main`.
4. Update `CHANGELOG.md`.

## Review checklist

- [ ] Tests added/updated and passing.
- [ ] No new hardcoded "intelligence" branch.
- [ ] Acceptance record updated in `docs/`.
- [ ] README/translations updated if user-facing behavior changed.
- [ ] No `data/`, secrets, or build artifacts committed.
