<div align="center">

<img src="assets/zera-icon.png" width="96" alt="Zera" />

# Zera

**Обучаемый и постоянно развивающийся цифровой детёныш.**

Ядро на Rust · Консоль обучения на TypeScript · **без LLM во время работы**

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

Zera — **не чат-бот** и **не обёртка над LLM**.

Это небольшой развивающийся агент, который рождается с пустой памятью.
Воспитатель учит его словам, действиям и навыкам. Он проверяет то, что
усвоил, ведёт постоянную библиотеку навыков и растёт в замкнутом цикле, а не
в замороженной модели.

> Долгосрочный вопрос: **может ли интеллект вырасти из опыта, если
> предобученная языковая модель не думает за него?**

Это рабочий прототип, а не ответ.

## Название

**Zera** (иврит **זֶרַע**) означает «семя» или «потомство» — Бытие 1:11, 3:15,
12:7. Это имя системы, которая начинается с малого, растёт через обучение и
может передаваться дальше, не претендуя на душу или сознание. Репозиторий переименован из `huggingwd` в `zera`; старые ссылки перенаправляются автоматически.

## Зачем

- **Обучение — это и есть продукт**: память, навыки и модель мира растут.
- **Язык — интерфейс, а не субстрат**: ядру и демону не нужна языковая модель.
- **Проверка — источник истины**: в библиотеку попадает только проверенный навык.
- **У жёсткого кода есть границы**: безопасность, протокол и хранение могут быть
  фиксированными; значения слов, намерения, навыки и модель мира должны
  учиться.

## Что уже работает

| Возможность | Статус |
|---|---|
| Рождение с пустой памятью (`state.json` + `events.jsonl`) | ✅ |
| Учить слова + признаки, спрашивать, исправлять | ✅ |
| Учить фразы действий (`"grab" -> grasp`) без таблицы глаголов | ✅ |
| Одна демонстрация → параметризованный навык | ✅ |
| Две демонстрации → автоматическое обнаружение параметров | ✅ |
| Вывод предусловия из траекторий | ✅ |
| Обучаемая символьная модель мира с уверенностью | ✅ |
| Многошаговый план, сбой инструмента → перепланирование | ✅ |
| Планировщик реально использует модель мира | ✅ M3.5 |
| Реальное выполнение в песочнице | ✅ M3.5 |
| Непрерывная/визуальная модель мира, автономность, культура | 🔭 план |

**Ядро M3 и основы M3.5 завершены и протестированы. Далее: композиция навыков и интеграция песочницы в agent/daemon.**  
Честные границы: [docs/m3-acceptance.md](docs/m3-acceptance.md).

## Архитектура

```text
Консоль обучения TypeScript (Vite + React)
        │ HTTP / JSON (127.0.0.1:8787)
Демон Rust (axum)
        │
zera-core (Rust, без LLM)
  Memory · SkillLibrary · WorldModel · Runtime loop · Verifier
        │
data/state.json · data/events.jsonl
```

Документы:

- [Дизайн цикла](docs/loop-v1.md)
- [Цикл разработки](docs/dev-loop.md)
- [Ревью M3](docs/m3-design-review.md)

## Быстрый старт

Нужны Rust 1.80+, Node.js 20+, pnpm 11.

```bash
git clone https://github.com/NJHTR/zera.git
cd zera
cargo run -p zera-daemon -- data

# другой терминал
cd apps/console
pnpm install
pnpm dev
# http://127.0.0.1:5173
```

## Обучение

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

Параметры из двух демонстраций:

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

## Цикл

```text
наблюдать → состояние → цель → план → предсказать → действовать → проверить → записать
  ↑                                                                              │
  └──────── обучение / консолидация / curriculum ←──────────────────────────────┘
```

1. **Fast loop** — одна задача; диагностика ошибок; вопрос при неопределённости.
2. **Learning loop** — индукция навыков, обновление модели мира и значений слов.
3. **Consolidation loop** — повтор, абстракция, pruning, калибровка.
4. **Meta loop** — оценка на held-out задачах; менять curriculum, а не только функции.

Пять хранилищ: `EpisodicLog`, `SemanticGraph`, `WorldModel`, `SkillLibrary`,
`SelfModel`.

## Структура

```text
crates/
  zera-core/     память, навыки, цикл, модель мира
  zera-daemon/   HTTP-демон (axum)
apps/
  console/          консоль TypeScript + React + Vite
docs/               дизайн, приёмка, ветки, open source
assets/             логотип
```

## Тесты

```bash
cargo test --workspace
cargo fmt --all -- --check
cd apps/console && pnpm build
```

## План

- [x] M1 — фразы действий, таблица глаголов удалена
- [x] M2 — одна демонстрация → параметризованный навык
- [x] M2.5 — две демонстрации → параметры автоматически
- [x] M3 — предусловие, символьная модель мира, перепланирование
- [x] M3.5 — планировщик использует модель мира; реальная песочница
- [ ] M4 — непрерывное обучение, перенос, сохранение
- [ ] M5 — собственные цели, открытый curriculum
- [ ] M6 — социальное обучение / накопительная культура

## Ветки и worktree

- `main` — только стабильные релизы;
- `dev` — основная ветка интеграции;
- `feat/route-*` — обязательна при **смене направления**;
- `feat/*`, `fix/*`, `docs/*` — обычные изменения.

Смена направления — через ветку + worktree + ADR:

```bash
git worktree add ../zera-route-x -b feat/route-x
# написать docs/architecture/adr-*.md, затем PR в dev
```

См. [docs/branching.md](docs/branching.md).

## Полностью открытый исходный код

- MIT, без CLA;
- проектные документы и неудачные эксперименты публичны;
- план и протоколы приёмки в репозитории;
- нет закрытой «enterprise-версии»;
- воспроизводимые сборки/тесты в CI.

См. [docs/open-source.md](docs/open-source.md) и [CONTRIBUTING.md](CONTRIBUTING.md).

## Безопасность и границы

Ранний исследовательский прототип. Не подключайте к production-системам,
учётным данным или недоверенному коду. Исполнитель — символьная демонстрация,
а не реальная песочница. См. [SECURITY.md](SECURITY.md).

**Не AGI, не JARVIS**, без претензий на сознание. Цель — сделать условия
развивающегося интеллекта проверяемыми.

## ⭐ Star history

<a href="https://star-history.com/#NJHTR/zera&Date">
  <img src="https://api.star-history.com/svg?repos=NJHTR/zera&type=Date" alt="Star History Chart" />
</a>

## Участники

<a href="https://github.com/NJHTR/zera/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=NJHTR/zera" alt="Contributors" />
</a>

Be the first contributor. Bring a failed experiment.

## Лицензия

MIT © 2026 NJHTR и участники Zera. [LICENSE](LICENSE).
