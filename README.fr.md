<div align="center">

<img src="assets/zera-icon.png" width="96" alt="Zera" />

# Zera

**Un enfant numérique enseignable et persistant.**

Cœur Rust · Console d'enseignement TypeScript · **aucun LLM à l'exécution**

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

Zera n'est **pas un chatbot** et **pas un wrapper de LLM**.

C'est un petit agent développemental qui naît avec une mémoire vide. Un soignant
lui enseigne des mots, des actions et des compétences. Il vérifie ce qu'il
apprend, conserve une bibliothèque de compétences persistante et progresse dans
une boucle fermée plutôt que dans un modèle figé.

> La question de fond : **l'intelligence peut-elle grandir par l'expérience,
> sans qu'un modèle de langage pré-entraîné pense à sa place ?**

Ce dépôt est un prototype de travail, pas la réponse.

## Le nom

**Zera** (hébreu **זֶרַע**) signifie « semence » ou « descendance » — Genèse
1.11, 3.15, 12.7. Le nom décrit un système qui commence petit, grandit par
l'enseignement et peut être transmis, sans revendiquer une âme ou une conscience.
Le dépôt a été renommé de `huggingwd` en `zera` ; les anciens liens redirigent automatiquement.

## Pourquoi

- **L'apprentissage est le produit** : mémoire, compétences et modèle du monde
  grandissent avec l'usage.
- **Le langage est une interface, pas le substrat** : ni le cœur ni le démon
  n'ont besoin d'un modèle de langage à l'exécution.
- **La vérification est la vérité** : seule une compétence testée entre dans la
  bibliothèque.
- **Le codage en dur a des limites** : sécurité, protocole et stockage peuvent
  être fixes ; sens des mots, intentions, compétences et modèle du monde doivent
  être appris.

## État actuel

| Capacité | Statut |
|---|---|
| Naissance avec mémoire vide (`state.json` + `events.jsonl`) | ✅ |
| Enseigner des mots + traits, interroger, corriger | ✅ |
| Enseigner des phrases d'action (`"grab" -> grasp`) sans table de verbes | ✅ |
| Une démonstration → compétence paramétrée | ✅ |
| Deux démonstrations → paramètres découverts automatiquement | ✅ |
| Inférer une précondition depuis les traces | ✅ |
| Modèle du monde symbolique avec confiance/incertitude | ✅ |
| Plan multi-étapes, échec d'outil → replanification, limites | ✅ |
| Planificateur utilisant réellement le modèle du monde | ✅ M3.5 |
| Exécution réelle en sandbox | ✅ M3.5 |
| Modèle continu/visuel, autonomie, culture | 🔭 feuille de route |

**Le cœur M3 et les bases M3.5 sont terminés et testés. Ensuite : composer les compétences et intégrer la sandbox à l'agent/daemon.**  
Limites honnêtes : [docs/m3-acceptance.md](docs/m3-acceptance.md).

## Architecture

```text
Console d'enseignement TypeScript (Vite + React)
        │ HTTP / JSON (127.0.0.1:8787)
Démon Rust (axum)
        │
zera-core (Rust, sans LLM)
  Memory · SkillLibrary · WorldModel · Runtime loop · Verifier
        │
data/state.json · data/events.jsonl
```

Conception :

- [Boucle](docs/loop-v1.md)
- [Boucle de développement](docs/dev-loop.md)
- [Revue M3](docs/m3-design-review.md)

## Démarrage rapide

Rust 1.80+, Node.js 20+, pnpm 11.

```bash
git clone https://github.com/NJHTR/zera.git
cd zera
cargo run -p zera-daemon -- data

# autre terminal
cd apps/console
pnpm install
pnpm dev
# http://127.0.0.1:5173
```

## Lui enseigner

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

Paramètres découverts depuis deux démonstrations :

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

## La boucle

```text
observer → état → but → plan → prédire → agir → vérifier → enregistrer
  ↑                                                                  │
  └──────── apprentissage / consolidation / curriculum ←─────────────┘
```

1. **Fast loop** — une tâche ; diagnostiquer l'échec ; demander si incertain.
2. **Learning loop** — induire des compétences, mettre à jour modèle du monde et sens des mots.
3. **Consolidation loop** — rejouer, abstraire, élaguer, calibrer.
4. **Meta loop** — évaluer sur des tâches held-out ; changer le curriculum, pas
   seulement ajouter des fonctions.

Cinq mémoires : `EpisodicLog`, `SemanticGraph`, `WorldModel`, `SkillLibrary`,
`SelfModel`.

## Dépôt

```text
crates/
  zera-core/     mémoire, compétences, boucle, modèle du monde
  zera-daemon/   démon HTTP (axum)
apps/
  console/          console TypeScript + React + Vite
docs/               conception, acceptation, branches, open source
assets/             logo
```

## Tests

```bash
cargo test --workspace
cargo fmt --all -- --check
cd apps/console && pnpm build
```

## Feuille de route

- [x] M1 — phrases d'action apprises, table de verbes supprimée
- [x] M2 — une démo → compétence paramétrée
- [x] M2.5 — deux démos → paramètres automatiques
- [x] M3 — précondition, modèle symbolique, replanification
- [x] M3.5 — planificateur utilisant le modèle, vraie sandbox
- [ ] M4 — apprentissage continu, transfert, rétention
- [ ] M5 — buts autonomes, curriculum ouvert
- [ ] M6 — apprentissage social / culture cumulative

## Branches et worktrees

- `main` — versions stables uniquement ;
- `dev` — branche d'intégration par défaut ;
- `feat/route-*` — obligatoire pour un **changement de direction** ;
- `feat/*`, `fix/*`, `docs/*` — changements normaux.

Un changement de direction passe par branche + worktree + ADR :

```bash
git worktree add ../zera-route-x -b feat/route-x
# écrire docs/architecture/adr-*.md, puis PR vers dev
```

Voir [docs/branching.md](docs/branching.md).

## Open source complet

- Licence MIT, sans CLA ;
- documents de conception et expériences échouées publics ;
- feuille de route et procès-verbaux d'acceptation dans le dépôt ;
- pas d'« édition entreprise » propriétaire ;
- builds/tests reproductibles en CI.

Voir [docs/open-source.md](docs/open-source.md) et [CONTRIBUTING.md](CONTRIBUTING.md).

## Sécurité et limites

Prototype de recherche. Ne pas l'exécuter contre des systèmes de production, des
identifiants ou du code non fiable. L'exécuteur est une démo symbolique, pas une
vraie sandbox. Voir [SECURITY.md](SECURITY.md).

**Pas d'AGI, pas de JARVIS**, aucune prétention à la conscience. Le but est de
rendre testables les conditions d'une intelligence développementale.

## ⭐ Star history

<a href="https://star-history.com/#NJHTR/zera&Date">
  <img src="https://api.star-history.com/svg?repos=NJHTR/zera&type=Date" alt="Star History Chart" />
</a>

## Contributeurs

<a href="https://github.com/NJHTR/zera/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=NJHTR/zera" alt="Contributors" />
</a>

Be the first contributor. Bring a failed experiment.

## Licence

MIT © 2026 NJHTR et contributeurs Zera. [LICENSE](LICENSE).
