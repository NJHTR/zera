<div align="center">

<img src="assets/zera-icon.png" width="96" alt="Zera" />

# Zera

**A teachable, persistent digital infant.**

Rust core · TypeScript teaching console · **no LLM in the runtime**

[English](README.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md)

![status](https://img.shields.io/badge/status-early%20research-orange)
![rust](https://img.shields.io/badge/rust-1.80%2B-000?logo=rust)
![node](https://img.shields.io/badge/node-20%2B-339933?logo=node.js&logoColor=white)
![license](https://img.shields.io/badge/license-MIT-blue)
![no LLM](https://img.shields.io/badge/runtime-no%20LLM-3fb950)
![stars](https://img.shields.io/github/stars/NJHTR/zera?style=flat-square&logo=github)
![forks](https://img.shields.io/github/forks/NJHTR/zera?style=flat-square&logo=github)
![issues](https://img.shields.io/github/issues/NJHTR/zera?style=flat-square)
![last commit](https://img.shields.io/github/last-commit/NJHTR/zera?style=flat-square)
![PRs welcome](https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square)

</div>

---

Zera is **not a chatbot** and **not an LLM wrapper**.

It is a small developmental agent that starts with empty memory. A caregiver
teaches it words, actions, and skills. It verifies what it learns, keeps a
persistent skill library, and improves through a closed loop instead of a
frozen model.

> The long-term question: **can intelligence be grown from experience,
> without a pretrained language model doing the thinking?**

This repository is the working prototype, not the answer.

## The name

**Zera** (Hebrew **זֶרַע**) means "seed" or "offspring" — Genesis 1:11, 3:15,
12:7. It names a system that starts small and grows through teaching, without
claiming a soul or consciousness. The repository was renamed from `huggingwd`
to `zera`; old links redirect automatically.

## Why this exists

Most agent projects are a prompt around a frozen model. Zera explores the
opposite direction:

- **Learning is the product.** Memory, skills, and world models grow with use.
- **Language is an interface, not the substrate.** Neither the daemon nor the
  core needs a language model to run.
- **Verification is the source of truth.** A skill enters the library only
  after a test passes; self-reported success is not accepted.
- **Hardcoding has a boundary.** Safety, protocols, and storage may be fixed.
  Intelligence — word meaning, intents, skills, world model — must be learned.

## Why star it? (honest answers)

- You want an agent that remembers what **you** taught it.
- You believe “no LLM in the runtime” is a valid research question.
- You prefer documented failures over another 10x AGI claim.
- You want to watch a seed grow, not prompt someone else's wrapper.
- You want to teach a machine your words, not rent someone else's.

If you came for a 47-layer prompt chain called “cognition”, this is not it.

## What works today

| Capability | Status |
|---|---|
| Birth with empty memory (`state.json` + `events.jsonl`) | ✅ |
| Teach words + features; ask; correct | ✅ |
| Teach action phrases (`"grab" -> grasp`) without a hardcoded verb table | ✅ |
| Induce a parameterised skill from one demo | ✅ |
| Discover parameters automatically from two demos | ✅ |
| Infer a precondition from demo traces | ✅ |
| Learn a symbolic world model with confidence/uncertainty | ✅ |
| Multi-step plan, tool failure → replan, bounded retries | ✅ |
| Skill planner that *uses* the world model | ✅ M3.5 |
| Real sandbox tool execution | ✅ file sandbox |
| Continuous/visual world model, autonomy, culture | 🔭 roadmap |

**M3 core and the M3.5 primitives are complete and tested. Next: compose
skills and wire the file sandbox into the agent/daemon.**
See [docs/m3-acceptance.md](docs/m3-acceptance.md) for the honest boundary.

## Architecture

```text
┌──────────────────────────────────────────────┐
│  TypeScript teaching console (Vite + React)  │
│  teach words · actions · skills · commands   │
└───────────────────────┬──────────────────────┘
                        │ HTTP / JSON (127.0.0.1:8787)
┌───────────────────────▼──────────────────────┐
│  Rust daemon (axum)                          │
│  /api/teach  /api/teach_action               │
│  /api/teach_skill  /api/teach_skill_demos    │
│  /api/teach_skill_traces  /api/command       │
│  /api/plan_skill  /api/prepare_skill         │
└───────────────────────┬──────────────────────┘
                        │
┌───────────────────────▼──────────────────────┐
│  zera-core (Rust, no LLM)                 │
│                                              │
│  Memory        concepts · lexicon · episodes │
│  SkillLibrary  programs · params · contracts │
│  WorldModel    symbolic transitions + conf.  │
│  Runtime loop  plan → predict → act → verify │
│  Verifier      execution outcomes only       │
└───────────────────────┬──────────────────────┘
                        │
              data/state.json · data/events.jsonl
```

Design details:

- [Loop design](docs/loop-v1.md)
- [Development loop](docs/dev-loop.md)
- [M3 design review](docs/m3-design-review.md)
- [M3.5 acceptance](docs/m3.5-acceptance.md)

## Quickstart

Requirements: Rust 1.80+, Node.js 20+, pnpm 11.

```bash
git clone https://github.com/NJHTR/zera.git
cd zera

# 1) Start the core (first run creates data/)
cargo run -p zera-daemon -- data

# 2) In another terminal, start the teaching console
cd apps/console
pnpm install
pnpm dev
# open http://127.0.0.1:5173
```

## Teach it

```bash
# Teach a word with grounded features
curl -s localhost:8787/api/teach \
  -H 'content-type: application/json' \
  -d '{"word":"cup","features":{"shape":"cylinder","color":"red","use":"drink"}}'

# Teach an action phrase: speak "grab" -> tool "grasp"
curl -s localhost:8787/api/teach_action \
  -H 'content-type: application/json' \
  -d '{"phrase":"grab","tool":"grasp"}'

# Ask what it remembers
curl -s localhost:8787/api/ask \
  -H 'content-type: application/json' \
  -d '{"word":"cup"}'

# Give a command
curl -s localhost:8787/api/command \
  -H 'content-type: application/json' \
  -d '{"text":"grab cup"}'
```

Teach a skill from two demonstrations (parameters discovered automatically):

```bash
curl -s localhost:8787/api/teach_skill_demos \
  -H 'content-type: application/json' \
  -d '{
    "name":"place_object",
    "demos":[
      [{"tool":"grasp","args":{"object":"cup"}},
       {"tool":"place","args":{"object":"cup","target":"table"}}],
      [{"tool":"grasp","args":{"object":"apple"}},
       {"tool":"place","args":{"object":"apple","target":"desk"}}]
    ],
    "postcondition":{"placed":"$object","at":"$target"}
  }'
```

## The loop

```text
observe → state → goal → plan → predict → act → verify → record
  ↑                                                        │
  └──────── learning / consolidation / curriculum ←────────┘
```

Four nested loops:

1. **Fast loop** — do one task; diagnose failures; ask when uncertain.
2. **Learning loop** — after an episode, induce skills, update the world
   model, update word grounding.
3. **Consolidation loop** — replay, abstract, prune, calibrate.
4. **Meta loop** — evaluate held-out tasks, change the curriculum, not just
   add features.

Five stores:

| Store | Purpose |
|---|---|
| `EpisodicLog` | append-only, replayable history |
| `SemanticGraph` | concepts, relations, word grounding |
| `WorldModel` | predicted consequences + uncertainty |
| `SkillLibrary` | verified programs with parameters/contracts |
| `SelfModel` | what it can do, where it fails, when to ask |

## Repository layout

```text
crates/
  zera-core/     memory, skills, runtime loop, world model
  zera-daemon/   HTTP daemon (axum), 127.0.0.1:8787
apps/
  console/          TypeScript + React + Vite teaching console
docs/               design, acceptance records, branching, open source
assets/             logo
```

## Testing

```bash
cargo test --workspace
cargo fmt --all -- --check
cd apps/console && pnpm build
```

Current test suite covers words, actions, one-shot skills, multi-demo
parameter discovery, precondition inference, symbolic world model confidence,
three-step plans, tool-failure replanning, and replan limits.

## Roadmap

- [x] M1 — action phrases learned, hardcoded verb table removed
- [x] M2 — one demo → parameterised skill → new object
- [x] M2.5 — two demos → parameters discovered automatically
- [x] M3 — precondition inference, symbolic world model, replanning
- [x] M3.5 — planner uses world model + preconditions; file sandbox
- [ ] M3.6 — compose skills; wire the sandbox into agent/daemon
- [ ] M4 — continual learning, transfer, retention
- [ ] M5 — self-generated goals, open-ended curriculum
- [ ] M6 — social learning / cumulative culture

## Branching & worktrees

- `main` — stable releases only.
- `dev` — default integration branch; all work lands here first.
- `feat/route-*` — required when the **design direction changes**.
- `feat/*`, `fix/*`, `docs/*` — normal changes.

Route changes must go through a branch + worktree + ADR, not a direct edit on
`dev`:

```bash
git worktree add ../zera-route-x -b feat/route-x
# write docs/architecture/adr-*.md, then PR to dev
```

See [docs/branching.md](docs/branching.md).

## Open source

Zera is **fully open source**:

- MIT license, no CLA;
- design docs and failed experiments are public;
- roadmap and acceptance records are in this repository;
- no closed-source “enterprise edition”;
- reproducible build/test commands in CI.

See [docs/open-source.md](docs/open-source.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

## Security & limitations

This is an early research prototype. Do not run it against production systems,
credentials, or untrusted code. The current executor is a symbolic demo, not a
real sandbox. See [SECURITY.md](SECURITY.md).

It is **not AGI**, not a JARVIS, and does not claim consciousness. The goal is
to make the *conditions* for developmental intelligence testable.

## Anti-hype guarantee

- No “AGI next week”.
- No hidden enterprise edition.
- No benchmark screenshot without a reproducible command.
- No silent LLM call in the runtime.
- If it fails, the failure stays in `docs/`.

## ⭐ Star history

<a href="https://star-history.com/#NJHTR/zera&Date">
  <img src="https://api.star-history.com/svg?repos=NJHTR/zera&type=Date" alt="Star History Chart" />
</a>

## Contributors

<a href="https://github.com/NJHTR/zera/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=NJHTR/zera" alt="Contributors" />
</a>

Be the first contributor. Bring a failed experiment.

## License

MIT © 2026 NJHTR and Zera contributors. See [LICENSE](LICENSE).
