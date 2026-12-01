<div align="center">

<img src="assets/zera-icon.png" width="96" alt="Zera" />

# Zera

**一个可以被教、会持续成长的数字婴儿。**

Rust 核心 · TypeScript 教学控制台 · **运行时不用 LLM**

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

Zera **不是聊天机器人**，也**不是 LLM 套壳**。

它是一个很小的发育式智能体：出生时记忆为空，由照护者教它词、动作和技能；
它会验证自己学到的东西，维护持久的技能库，并通过闭环持续变强，而不是
依赖一个冻结的模型。

> 长期问题：**智能能不能从经验里长出来，而不是靠一个预训练语言模型替它思考？**

这个仓库是工作原型，不是答案。

## 名字

**Zera（זֶרַע）** 是希伯来语"种子/后裔"，出自《创世记》1:11、3:15、12:7。  
它描述一个从很小开始、通过被教而生长、并且可以传承的系统；不宣称灵魂或意识。  
仓库已从 `huggingwd` 改名为 `zera`，旧链接会自动重定向。

## 为什么点 star（诚实版）

- 你想要一个**记得你教过什么**的 agent；
- 你认为"运行时不用 LLM"是一个值得研究的问题；
- 你更喜欢**记录失败**，而不是又一个 10x AGI 宣传；
- 你想看一粒种子长大，而不是给别人的套壳写 prompt；
- 你想教机器你的词，而不是租别人的模型。

如果你想要的是"47 层 prompt 链叫认知"，这里不是。

## 为什么做这个

大多数 agent 项目是"冻结模型 + 提示词"。Zera 走反方向：

- **学习本身就是产品**：记忆、技能、世界模型随使用增长；
- **语言只是接口，不是底座**：核心和 daemon 运行时都不需要语言模型；
- **验证是唯一真值**：技能必须通过测试才能入库，不接受"它说自己成功了"；
- **硬编码有边界**：安全、协议、存储可以固定；词义、意图、技能、世界模型必须学。

## 现在能做什么

| 能力 | 状态 |
|---|---|
| 空记忆出生（`state.json` + `events.jsonl`） | ✅ |
| 教词 + 特征；提问；纠正 | ✅ |
| 教动作短语（`"抓" -> grasp`），没有硬编码动词表 | ✅ |
| 一次示范 → 参数化技能 | ✅ |
| 两次示范 → 自动发现参数 | ✅ |
| 从示范轨迹推断前置条件 | ✅ |
| 可学习的符号世界模型（带置信度/不确定性） | ✅ |
| 多步计划、工具失败 → 重规划、重试上限 | ✅ |
| 规划器真正使用世界模型 | ✅ M3.5 |
| 真实沙箱工具执行 | ✅ 文件沙箱 |
| 连续/视觉世界模型、自主性、文化 | 🔭 路线图 |

**M3 核心与 M3.5 基础能力已完成并测试。下一步：组合技能，把文件沙箱接进
agent/daemon。**  
诚实边界见 [docs/m3-acceptance.md](docs/m3-acceptance.md)。

## 架构

```text
┌──────────────────────────────────────────────┐
│  TypeScript 教学控制台（Vite + React）        │
│  教词 · 教动作 · 教技能 · 下指令              │
└───────────────────────┬──────────────────────┘
                        │ HTTP / JSON (127.0.0.1:8787)
┌───────────────────────▼──────────────────────┐
│  Rust daemon（axum）                         │
│  /api/teach  /api/teach_action               │
│  /api/teach_skill  /api/teach_skill_demos    │
│  /api/teach_skill_traces  /api/command       │
│  /api/plan_skill  /api/prepare_skill         │
└───────────────────────┬──────────────────────┘
                        │
┌───────────────────────▼──────────────────────┐
│  zera-core（Rust，无 LLM）                │
│                                              │
│  Memory        概念 · 词表 · 经历             │
│  SkillLibrary  程序 · 参数 · 前后条件         │
│  WorldModel    符号转移 + 置信度              │
│  Runtime loop  plan → predict → act → verify │
│  Verifier      只认执行结果                   │
└───────────────────────┬──────────────────────┘
                        │
              data/state.json · data/events.jsonl
```

设计文档：

- [Loop 设计](docs/loop-v1.md)
- [开发循环](docs/dev-loop.md)
- [M3 设计审视](docs/m3-design-review.md)
- [M3.5 验收](docs/m3.5-acceptance.md)

## 快速开始

需要 Rust 1.80+、Node.js 20+、pnpm 11。

```bash
git clone https://github.com/NJHTR/zera.git
cd zera

# 1) 启动核心（第一次会出生，创建 data/）
cargo run -p zera-daemon -- data

# 2) 另开终端，启动教学控制台
cd apps/console
pnpm install
pnpm dev
# 打开 http://127.0.0.1:5173
```

## 教它

```bash
# 教一个词
curl -s localhost:8787/api/teach \
  -H 'content-type: application/json' \
  -d '{"word":"杯子","features":{"形状":"圆柱","颜色":"红","用途":"喝水"}}'

# 教一个动作短语：说法 "抓" -> 工具 grasp
curl -s localhost:8787/api/teach_action \
  -H 'content-type: application/json' \
  -d '{"phrase":"抓","tool":"grasp"}'

# 问它
curl -s localhost:8787/api/ask \
  -H 'content-type: application/json' \
  -d '{"word":"杯子"}'

# 下指令
curl -s localhost:8787/api/command \
  -H 'content-type: application/json' \
  -d '{"text":"抓杯子"}'
```

两次示范自动发现参数：

```bash
curl -s localhost:8787/api/teach_skill_demos \
  -H 'content-type: application/json' \
  -d '{
    "name":"place_object",
    "demos":[
      [{"tool":"grasp","args":{"object":"杯子"}},
       {"tool":"place","args":{"object":"杯子","target":"桌子"}}],
      [{"tool":"grasp","args":{"object":"苹果"}},
       {"tool":"place","args":{"object":"苹果","target":"书桌"}}]
    ],
    "postcondition":{"placed":"$object","at":"$target"}
  }'
```

## Loop

```text
观察 → 状态 → 目标 → 计划 → 预测 → 行动 → 验证 → 记录
  ↑                                                  │
  └──────── 学习 / 巩固 / 课程 ←─────────────────────┘
```

四个嵌套循环：

1. **Fast loop**：做一次任务；失败先诊断；不确定就问。
2. **Learning loop**：episode 结束后归纳技能、更新世界模型、更新词义。
3. **Consolidation loop**：重放、抽象、剪枝、校准。
4. **Meta loop**：在 held-out 任务上评估，改课程而不是堆功能。

五个存储：

| 存储 | 作用 |
|---|---|
| `EpisodicLog` | 只追加、可重放的历史 |
| `SemanticGraph` | 概念、关系、词义 |
| `WorldModel` | 预测后果 + 不确定性 |
| `SkillLibrary` | 带参数/契约的已验证程序 |
| `SelfModel` | 会什么、哪里会失败、何时该问 |

## 仓库结构

```text
crates/
  zera-core/     记忆、技能、运行时 loop、世界模型
  zera-daemon/   HTTP daemon（axum），127.0.0.1:8787
apps/
  console/          TypeScript + React + Vite 教学控制台
docs/               设计、验收记录、分支规范、开源说明
assets/             Logo
```

## 测试

```bash
cargo test --workspace
cargo fmt --all -- --check
cd apps/console && pnpm build
```

当前测试覆盖：词、动作、一次示范技能、多次示范参数发现、前置条件推断、
符号世界模型置信度、三步计划、工具失败重规划、重规划上限。

## 路线图

- [x] M1 — 动作短语由教学习得，删除硬编码动词表
- [x] M2 — 一次示范 → 参数化技能 → 换对象
- [x] M2.5 — 两次示范 → 自动发现参数
- [x] M3 — 前置条件、符号世界模型、重规划
- [x] M3.5 — 规划器使用世界模型/前置条件；文件沙箱
- [ ] M3.6 — 组合技能；把沙箱接进 agent/daemon
- [ ] M4 — 持续学习、迁移、保持
- [ ] M5 — 自主目标、开放课程
- [ ] M6 — 社会学习 / 累积文化

## 分支与工作树

- `main` — 只放稳定发布；
- `dev` — 默认集成分支，所有工作先落这里；
- `feat/route-*` — **路线/设计方向变更**必须用的分支；
- `feat/*`、`fix/*`、`docs/*` — 普通变更。

路线变更必须走分支 + worktree + ADR，不能直接在 `dev` 上改：

```bash
git worktree add ../zera-route-x -b feat/route-x
# 写 docs/architecture/adr-*.md，然后向 dev 提 PR
```

详见 [docs/branching.md](docs/branching.md)。

## 完全开源

Zera 是**完全开放**的：

- MIT 许可证，无 CLA；
- 设计文档和失败实验都公开；
- 路线图、验收记录都在仓库里；
- 没有闭源"企业版"；
- CI 提供可复现的构建/测试命令。

见 [docs/open-source.md](docs/open-source.md) 和 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 安全与边界

这是早期研究原型。不要把它接到生产系统、凭据或不可信代码上。当前执行器
是符号 demo，不是真实沙箱。见 [SECURITY.md](SECURITY.md)。

它**不是 AGI**，不是贾维斯，也不声称有意识。目标是让"发育式智能的条件"
变得可测试。

## 反炒作保证

- 不喊"下周 AGI"；
- 没有隐藏的闭源企业版；
- 没有不可复现的 benchmark 截图；
- 运行时不会偷偷调用 LLM；
- 失败会留在 `docs/` 里。

## ⭐ Star history

<a href="https://star-history.com/#NJHTR/zera&Date">
  <img src="https://api.star-history.com/svg?repos=NJHTR/zera&type=Date" alt="Star History Chart" />
</a>

## 贡献者

<a href="https://github.com/NJHTR/zera/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=NJHTR/zera" alt="Contributors" />
</a>

来做第一个贡献者，带一个失败的实验来。

## License

MIT © 2026 NJHTR 与 Zera 贡献者。见 [LICENSE](LICENSE)。
