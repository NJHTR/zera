# Open Source Policy

Genesis is **fully open source**. This is a commitment, not a marketing label.

## What "fully open" means here

- **License:** MIT. Use, modify, redistribute, and commercialize under the MIT
  terms.
- **No CLA.** Contributions are accepted under the project license.
- **No closed edition.** There is no proprietary "enterprise" build, no private
  feature tier, and no withheld core module.
- **Design is public.** Loop design, ADRs, acceptance criteria, and failed
  experiments live in `docs/`.
- **Roadmap is public.** Priorities and kill criteria are in the repository.
- **Reproducible.** CI runs `cargo test`, `cargo fmt --check`, and the console
  build from a clean checkout.
- **Issues and PRs are public.** Security reports use private advisories, but
  fixes and advisories are published.

## What we publish

- source code (Rust core, daemon, TypeScript console);
- design documents and M1–M3 acceptance records;
- benchmark/test commands;
- known limitations and negative results;
- release notes and changelog.

## What we do not do

- no hidden telemetry;
- no phone-home;
- no proprietary model weights required for the core;
- no "open core" bait-and-switch;
- no license change to a non-open license for future versions.

## Contribution licensing

By submitting a pull request you agree that your contribution is licensed under
the MIT license of this repository. No copyright assignment is required.

## Security

Please follow [SECURITY.md](../SECURITY.md). Do not disclose vulnerabilities in
public issues before a fix is available.

## Sustainability

This is a research project maintained in the open. If it grows, governance will
be documented in `GOVERNANCE.md` with public maintainer elections and a
transparent RFC process. Until then, maintainers make decisions in public issues
and ADRs.
