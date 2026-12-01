<div align="center">

<img src="assets/zera-icon.png" width="96" alt="Zera" />

# Zera

**教えられ、成長し続けるデジタルな幼体。**

Rust コア · TypeScript 教学コンソール · **実行時に LLM を使わない**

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

Zera は**チャットボットではなく**、**LLM のラッパーでもありません**。

記憶が空の状態で生まれ、養育者から言葉・動作・スキルを学ぶ小さな発達型
エージェントです。学んだことを検証し、永続的なスキルライブラリを保ち、
凍結したモデルではなく閉ループで成長します。

> 長期的な問い：**知能は、事前学習済み言語モデルに考えさせることなく、
> 経験から育てられるのか？**

これは作業中のプロトタイプであり、答えではありません。

## 名前

**Zera（זֶרַע）** はヘブライ語で「種／子孫」を意味します（創世記 1:11、3:15、12:7）。
小さく生まれ、教えられて育ち、受け継がれるシステムの名前です。霊魂や意識を
主張するものではありません。リポジトリは `huggingwd` から `zera` に改名されました。旧リンクは自動転送されます。

## なぜ作るのか

- **学習そのものが成果物**：記憶・スキル・世界モデルが使用とともに増える；
- **言語はインターフェース**：コアと daemon は実行時に言語モデルを必要としない；
- **検証が唯一の真実**：テストを通ったスキルだけがライブラリに入る；
- **ハードコードの境界**：安全・プロトコル・保存は固定可。語義・意図・スキル・
  世界モデルは学習対象。

## 現在できること

| 能力 | 状態 |
|---|---|
| 空の記憶で生まれる（`state.json` + `events.jsonl`） | ✅ |
| 言葉＋特徴を教える／問い合わせ／訂正 | ✅ |
| 動作フレーズを教える（`"grab" -> grasp`、動詞表なし） | ✅ |
| 1 回の実演 → パラメータ付きスキル | ✅ |
| 2 回の実演 → パラメータを自動発見 | ✅ |
| 実演トレースから前提条件を推定 | ✅ |
| 学習可能な記号世界モデル（信頼度・不確実性） | ✅ |
| 多段計画、道具失敗 → 再計画、再試行上限 | ✅ |
| 計画器が世界モデルを実際に使う | ✅ M3.5 |
| 実サンドボックス道具の実行 | ✅ M3.5 |
| 連続/視覚世界モデル、自律性、文化 | 🔭 ロードマップ |

**M3 コアと M3.5 の基礎は完了・テスト済み。次はスキル合成とサンドボックスの agent/daemon 統合。**  
正直な境界は [docs/m3-acceptance.md](docs/m3-acceptance.md)。

## アーキテクチャ

```text
TypeScript 教学コンソール（Vite + React）
        │ HTTP / JSON (127.0.0.1:8787)
Rust daemon（axum）
        │
zera-core（Rust、LLM なし）
  Memory · SkillLibrary · WorldModel · Runtime loop · Verifier
        │
data/state.json · data/events.jsonl
```

設計文書：

- [Loop 設計](docs/loop-v1.md)
- [開発ループ](docs/dev-loop.md)
- [M3 設計レビュー](docs/m3-design-review.md)

## クイックスタート

Rust 1.80+、Node.js 20+、pnpm 11 が必要です。

```bash
git clone https://github.com/NJHTR/zera.git
cd zera
cargo run -p zera-daemon -- data

# 別ターミナル
cd apps/console
pnpm install
pnpm dev
# http://127.0.0.1:5173
```

## 教える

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

2 回の実演からパラメータを自動発見：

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

## ループ

```text
観察 → 状態 → 目標 → 計画 → 予測 → 行動 → 検証 → 記録
  ↑                                              │
  └──── 学習 /  Consolidation / カリキュラム ←───┘
```

1. **Fast loop**：1 タスクを実行。失敗は診断し、不明なら質問する。
2. **Learning loop**：エピソード後にスキル帰納・世界モデル更新・語義更新。
3. **Consolidation loop**：再生・抽象化・剪定・校正。
4. **Meta loop**：held-out タスクで評価し、機能追加ではなく課程を変える。

5 つのストア：`EpisodicLog` / `SemanticGraph` / `WorldModel` /
`SkillLibrary` / `SelfModel`。

## リポジトリ構成

```text
crates/
  zera-core/     記憶・スキル・実行ループ・世界モデル
  zera-daemon/   HTTP daemon（axum）
apps/
  console/          TypeScript + React + Vite 教学コンソール
docs/               設計・受け入れ記録・ブランチ・オープンソース
assets/             ロゴ
```

## テスト

```bash
cargo test --workspace
cargo fmt --all -- --check
cd apps/console && pnpm build
```

## ロードマップ

- [x] M1 — 動作フレーズ学習、動詞表削除
- [x] M2 — 1 回の実演 → パラメータ化スキル
- [x] M2.5 — 2 回の実演 → パラメータ自動発見
- [x] M3 — 前提条件、記号世界モデル、再計画
- [x] M3.5 — 計画器が世界モデルを使用、実サンドボックス
- [ ] M4 — 継続学習・転移・保持
- [ ] M5 — 自律目標・オープンな課程
- [ ] M6 — 社会的学習 / 累積文化

## ブランチとワークツリー

- `main` — 安定リリースのみ；
- `dev` — 既定の統合ブランチ；
- `feat/route-*` — **設計方向の変更**に必須；
- `feat/*` / `fix/*` / `docs/*` — 通常変更。

方向変更はブランチ＋worktree＋ADR で：

```bash
git worktree add ../zera-route-x -b feat/route-x
# docs/architecture/adr-*.md を書き、dev へ PR
```

詳細：[docs/branching.md](docs/branching.md)。

## 完全オープンソース

- MIT、CLA なし；
- 設計文書と失敗実験も公開；
- ロードマップと受け入れ記録を公開；
- 閉源の「企業版」なし；
- CI で再現可能なビルド/テスト。

[docs/open-source.md](docs/open-source.md) と [CONTRIBUTING.md](CONTRIBUTING.md)。

## セキュリティと限界

初期研究用プロトタイプです。本番システム、認証情報、信頼できないコードに
接続しないでください。実行器は記号デモで、実サンドボックスではありません。
[SECURITY.md](SECURITY.md)。

**AGI でも JARVIS でもなく**、意識も主張しません。発達型知能の条件を
検証可能にすることが目的です。

## ⭐ Star history

<a href="https://star-history.com/#NJHTR/zera&Date">
  <img src="https://api.star-history.com/svg?repos=NJHTR/zera&type=Date" alt="Star History Chart" />
</a>

## コントリビューター

<a href="https://github.com/NJHTR/zera/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=NJHTR/zera" alt="Contributors" />
</a>

Be the first contributor. Bring a failed experiment.

## ライセンス

MIT © 2026 NJHTR and Zera contributors. [LICENSE](LICENSE)。
