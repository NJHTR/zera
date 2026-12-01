<div align="center">

<img src="assets/zera-icon.png" width="96" alt="Zera" />

# Zera

**Ein lehrbares, beständiges digitales Kind.**

Rust-Kern · TypeScript-Lehrkonsole · **kein LLM zur Laufzeit**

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

Zera ist **kein Chatbot** und **kein LLM-Wrapper**.

Es ist ein kleiner entwicklungsfähiger Agent, der mit leerem Gedächtnis geboren
wird. Ein Betreuer lehrt ihn Wörter, Handlungen und Fähigkeiten. Er prüft, was
er lernt, führt eine dauerhafte Fähigkeitsbibliothek und wächst in einer
geschlossenen Schleife statt in einem eingefrorenen Modell.

> Die langfristige Frage: **Kann Intelligenz aus Erfahrung wachsen, ohne dass
> ein vortrainiertes Sprachmodell das Denken übernimmt?**

Dieses Repository ist ein Arbeitsprototyp, nicht die Antwort.

## Der Name

**Zera** (hebräisch **זֶרַע**) bedeutet „Samen“ oder „Nachkomme“ — Genesis 1,11;
3,15; 12,7. Der Name steht für ein System, das klein beginnt, durch Lehre
wächst und weitergegeben werden kann, ohne Seele oder Bewusstsein zu
beanspruchen. Das Repository wurde von `huggingwd` in `zera` umbenannt; alte Links werden automatisch weitergeleitet.

## Warum

- **Lernen ist das Produkt**: Gedächtnis, Fähigkeiten und Weltmodell wachsen.
- **Sprache ist Schnittstelle, nicht Substrat**: Kern und Daemon brauchen zur
  Laufzeit kein Sprachmodell.
- **Verifikation ist die Wahrheit**: Nur getestete Fähigkeiten kommen in die
  Bibliothek.
- **Hartcodierung hat Grenzen**: Sicherheit, Protokoll und Speicher dürfen
  fest sein; Bedeutung, Absichten, Fähigkeiten und Weltmodell müssen gelernt
  werden.

## Was heute funktioniert

| Fähigkeit | Status |
|---|---|
| Geburt mit leerem Gedächtnis (`state.json` + `events.jsonl`) | ✅ |
| Wörter + Merkmale lehren, fragen, korrigieren | ✅ |
| Handlungsphrasen lehren (`"grab" -> grasp`) ohne Verb-Tabelle | ✅ |
| Eine Demonstration → parametrisierte Fähigkeit | ✅ |
| Zwei Demonstrationen → Parameter automatisch erkennen | ✅ |
| Vorbedingung aus Demonstrationen ableiten | ✅ |
| Lernbares symbolisches Weltmodell mit Konfidenz | ✅ |
| Mehrschrittplan, Werkzeugfehler → Neuplanung, begrenzte Retries | ✅ |
| Planer nutzt das Weltmodell wirklich | ✅ M3.5 |
| Echte Sandbox-Ausführung | ✅ M3.5 |
| Kontinuierliches/visuelles Weltmodell, Autonomie, Kultur | 🔭 Roadmap |

**M3-Kern und M3.5-Grundlagen sind fertig und getestet. Nächstes: Skills kombinieren und Sandbox in Agent/Daemon integrieren.**
Grenzen: [docs/m3-acceptance.md](docs/m3-acceptance.md).

## Architektur

```text
TypeScript-Lehrkonsole (Vite + React)
        │ HTTP / JSON (127.0.0.1:8787)
Rust-Daemon (axum)
        │
zera-core (Rust, kein LLM)
  Memory · SkillLibrary · WorldModel · Runtime loop · Verifier
        │
data/state.json · data/events.jsonl
```

Entwurf:

- [Loop-Design](docs/loop-v1.md)
- [Entwicklungs-Loop](docs/dev-loop.md)
- [M3-Designreview](docs/m3-design-review.md)

## Schnellstart

Rust 1.80+, Node.js 20+, pnpm 11.

```bash
git clone https://github.com/NJHTR/zera.git
cd zera
cargo run -p zera-daemon -- data

# anderes Terminal
cd apps/console
pnpm install
pnpm dev
# http://127.0.0.1:5173
```

## Lehren

```bash
curl -s localhost:8787/api/teach \
  -H 'content-type: application/json' \
  -d '{"word":"cup","features":{"shape":"cylinder","color":"red"}}'

curl -s localhost:8787/api/teach_action \
  -H 'content-type: application/json' \
  -d '{"phrase":"grab","tool":"grasp"}'

curl -s localhost:8787/api/command \
  -H 'content-type: application/json' \
  -d '{"text":"grab cup"}'
```

Parameter aus zwei Demonstrationen:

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

## Der Loop

```text
beobachten → Zustand → Ziel → Plan → vorhersagen → handeln → prüfen → aufzeichnen
  ↑                                                                        │
  └──────── Lernen / Konsolidierung / Curriculum ←─────────────────────────┘
```

1. **Fast loop** — eine Aufgabe; Fehler diagnostizieren; bei Unsicherheit fragen.
2. **Learning loop** — Fähigkeiten induzieren, Weltmodell und Wortbedeutung aktualisieren.
3. **Consolidation loop** — Replay, Abstraktion, Pruning, Kalibrierung.
4. **Meta loop** — held-out Aufgaben bewerten; Curriculum ändern, nicht nur Features.

Fünf Speicher: `EpisodicLog`, `SemanticGraph`, `WorldModel`, `SkillLibrary`,
`SelfModel`.

## Repository

```text
crates/
  zera-core/     Gedächtnis, Fähigkeiten, Loop, Weltmodell
  zera-daemon/   HTTP-Daemon (axum)
apps/
  console/          TypeScript + React + Vite Lehrkonsole
docs/               Design, Abnahme, Branches, Open Source
assets/             Logo
```

## Tests

```bash
cargo test --workspace
cargo fmt --all -- --check
cd apps/console && pnpm build
```

## Roadmap

- [x] M1 — Handlungsphrasen gelernt, Verb-Tabelle entfernt
- [x] M2 — eine Demo → parametrisierte Fähigkeit
- [x] M2.5 — zwei Demos → Parameter automatisch
- [x] M3 — Vorbedingung, symbolisches Weltmodell, Neuplanung
- [x] M3.5 — Planer nutzt Weltmodell, echte Sandbox
- [ ] M4 — kontinuierliches Lernen, Transfer, Behalten
- [ ] M5 — eigene Ziele, offenes Curriculum
- [ ] M6 — soziales Lernen / kumulative Kultur

## Branches und Worktrees

- `main` — nur stabile Releases;
- `dev` — Standard-Integrationsbranch;
- `feat/route-*` — Pflicht bei **Richtungsänderungen**;
- `feat/*`, `fix/*`, `docs/*` — normale Änderungen.

Richtungswechsel über Branch + Worktree + ADR:

```bash
git worktree add ../zera-route-x -b feat/route-x
# docs/architecture/adr-*.md schreiben, PR nach dev
```

Siehe [docs/branching.md](docs/branching.md).

## Vollständig Open Source

- MIT, keine CLA;
- Design-Dokumente und gescheiterte Experimente öffentlich;
- Roadmap und Abnahmeprotokolle im Repository;
- keine Closed-Source-„Enterprise-Edition“;
- reproduzierbare Builds/Tests in CI.

Siehe [docs/open-source.md](docs/open-source.md) und [CONTRIBUTING.md](CONTRIBUTING.md).

## Sicherheit und Grenzen

Früher Forschungsprototyp. Nicht an Produktionssysteme, Zugangsdaten oder
untrusted Code anschließen. Der Executor ist eine symbolische Demo, keine echte
Sandbox. Siehe [SECURITY.md](SECURITY.md).

**Kein AGI, kein JARVIS**, kein Anspruch auf Bewusstsein. Ziel ist, die
Bedingungen entwicklungsfähiger Intelligenz testbar zu machen.

## ⭐ Star history

<a href="https://star-history.com/#NJHTR/zera&Date">
  <img src="https://api.star-history.com/svg?repos=NJHTR/zera&type=Date" alt="Star History Chart" />
</a>

## Mitwirkende

<a href="https://github.com/NJHTR/zera/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=NJHTR/zera" alt="Contributors" />
</a>

Be the first contributor. Bring a failed experiment.

## Lizenz

MIT © 2026 NJHTR and Zera contributors. [LICENSE](LICENSE).
