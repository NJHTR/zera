# Architecture Decision Records

Every **change of design direction** must have an ADR here before the code lands
on `dev`.

## Index

| ADR | Title | Status |
|---|---|---|
| [000](adr-000-template.md) | Template | — |

## When an ADR is required

- the runtime loop changes shape;
- a hardcoded boundary moves;
- a new evaluation metric replaces an existing one;
- an acceptance record is invalidated;
- a new dependency becomes part of the core.

Normal feature work does not need an ADR, but it does need an acceptance record
in `docs/`.

## Workflow

1. create a route branch + worktree (`docs/branching.md`);
2. copy `adr-000-template.md` to `adr-<n>-<topic>.md`;
3. fill context, decision, alternatives, risks, migration;
4. link the ADR in the PR to `dev`;
5. update the index above.
