# Genesis Loop v1

> 目标：把"智能"实现为一个**持续把经验变成可验证技能与预测模型**的闭环，而不是一个静态模型或一堆硬编码规则。

## 1. 一句话

```
观察 → 状态 → 目标 → 计划 → 行动 → 验证 → 记录
  ↑                                      │
  └──── 学习/巩固/课程 ←─────────────────┘
```

四个嵌套循环：

1. **Fast loop**（毫秒–秒）：做一次任务。
2. **Learning loop**（一个 episode）：从这次经验里归纳技能/修正世界模型。
3. **Consolidation loop**（空闲/睡眠）：重放、抽象、剪枝、校准、出练习题。
4. **Meta loop**（天/周）：评估瓶颈，改课程/表征/学习规则。

**智能不在权重里，在这个闭环 + 五个存储里。**

## 2. 五个存储

| 存储 | 内容 | 关键约束 |
|---|---|---|
| `EpisodicLog` | 每次交互的完整轨迹（状态/目标/计划/动作/预测/结果/验证/老师反馈） | append-only，可重放 |
| `SemanticGraph` | 概念、关系、事实、词义，带置信度 | 每条事实有来源与置信度 |
| `WorldModel` | `predict(state, action) -> distribution`；`uncertainty` | 预测必须可被结果修正 |
| `SkillLibrary` | 程序 + 前置/后置条件 + 参数 + 成功率 + 版本 | **没有测试的技能不准入库** |
| `SelfModel` | 我会什么、在什么上下文会失败、何时该求助 | 必须校准，不能自吹 |

## 3. Fast loop（一次任务）

```text
loop {
  observation = sensors.observe()
  state       = encode(observation, semantic_graph)
  goal        = select_goal(teacher_goal, intrinsic_goals, self_model)
  plan        = planner.plan(state, goal, world_model, skill_library)
  action      = plan.next()
  predicted   = world_model.predict(state, action)
  outcome     = actuator.execute(action)
  ok          = verifier.verify(goal, outcome)
  episodic_log.record(state, goal, action, predicted, outcome, ok)
  world_model.update(state, action, outcome)
  if ok { break }
  diagnosis = diagnose(predicted, outcome, plan, skill)
  plan      = repair(diagnosis, plan)
}
```

关键点：

- **不确定就问**：当 `world_model.uncertainty` 或 `self_model.calibration` 低于阈值，不猜，向老师提问/请求示范；
- **失败不是重试同一步**：先诊断是前置条件不满足、世界模型错、还是技能实现错；
- **验证是唯一真值**：测试/日志/老师确认，不接受"它说自己成功了"。

## 4. Learning loop（episode 结束）

```text
episode = episodic_log.last()
if episode.verified:
    candidate = induce_skill(episode)          // 从轨迹归纳程序
    if generalize_and_test(candidate):
        skill_library.commit(candidate)
    update_lexicon(episode.naming_events)
else:
    update_world_model_from_error(episode)
    record_failure_case(episode)
```

### 4.1 技能归纳（去掉"手写技能"）

1. 把轨迹切成状态-动作序列；
2. 对多次成功轨迹做 **anti-unification**，找出常量/变量（哪些是参数，哪些是固定步骤）；
3. 从状态差推断 **precondition / postcondition**；
4. 在重放/held-out 状态上测试；
5. 通过才入库；失败则记录反例，不污染技能库。

技能结构：

```rust
struct Skill {
    id: SkillId,
    name: String,
    params: Vec<Param>,
    precondition: Predicate,
    program: Vec<Step>,      // ToolCall / SubSkill / Branch
    postcondition: Predicate,
    stats: Stats,            // attempts, success, contexts
    version: u32,
}
```

### 4.2 词义学习（去掉"手填特征"）

- 每次老师命名/指认，记录 `(word, attended_entity, context)`；
- 用 cross-situational 共现统计，把词对齐到概念；
- 置信度低时主动问："你说的是这个吗？"；
- 特征不是永久手写：来自感知/动作后果，老师纠正只是更新分布。

### 4.3 世界模型（去掉"没有后果预测"）

- 先做**符号状态 + 学习到的动作 schema**，再做连续/视觉；
- 每次动作后比较 `predicted` 与 `observed`；
- 预测误差高的状态标记为"未知"，驱动探索/提问；
- 规划器只在模型置信度足够的地方展开；不确定就试/问。

## 5. Consolidation loop（睡眠）

```text
replay recent + old episodes
find repeated subsequences -> abstract macros
merge duplicate skills / prune failing ones
calibrate self_model on replayed outcomes
generate practice goals where uncertainty is high
```

这是"睡眠重放"的工程版：不是再训练一个大模型，而是**整理技能、压缩经验、校准自信**。

## 6. Meta loop（课程）

```text
evaluate on held-out tasks
find the bottleneck: perception? world model? skill? language? planning?
adjust curriculum / representation / learning rate / ask policy
update self_model and teacher report
```

课程不是人写死的任务表，而是由失败模式和不确定性生成。

## 7. 硬编码边界

**允许硬编码（基础设施）**：

- 安全/权限/审计/停机；
- 工具 API、存储 schema、时钟；
- 最小语法骨架（作为脚手架，不是智能）。

**必须被学习/验证替换（智能）**：

- 词义；
- 动词/意图；
- 指令解析；
- 技能；
- 世界模型；
- 回应策略；
- 目标选择（逐步）。

**规则：如果某个"智能行为"在代码里是 `if` 写死的，它就不算学会。**

## 8. Rust 接口（实现约束）

```rust
trait Sensor { fn observe(&mut self) -> Observation; }
trait Actuator { fn execute(&mut self, action: &Action) -> Result<Outcome>; }
trait WorldModel {
    fn predict(&self, state: &State, action: &Action) -> Prediction;
    fn update(&mut self, transition: &Transition);
    fn uncertainty(&self, state: &State, action: &Action) -> f32;
}
trait Planner { fn plan(&self, state: &State, goal: &Goal, wm: &dyn WorldModel, skills: &SkillLibrary) -> Plan; }
trait Verifier { fn verify(&self, goal: &Goal, outcome: &Outcome) -> bool; }
trait SkillInducer { fn induce(&self, episode: &Episode) -> Option<Skill>; }
```

`AgentLoop` 只依赖这些 trait；换实现不改主循环。

## 9. 里程碑（每个都可验收）

### M1：去掉动词表
- 老师演示 `"拿杯子" -> grasp(cup)`；
- 从多次演示学 `utterance -> action schema`；
- 新说法（没见过的动词）能对齐到已知动作；
- 验收：held-out 说法 ≥ 80% 正确，且没有 `VERBS` 常量。

### M2：技能归纳
- 老师示范一次"把杯子放到桌上"；
- 归纳出 `place(x, table)` 程序与前后条件；
- 换 `x=苹果` 仍可执行；
- 验收：1 次示范、3 个新对象，成功率 ≥ 70%。

### M3：世界模型 + 规划
- 预测动作后果；多步任务；失败重试；
- 验收：3 步任务成功率 ≥ 60%，且预测误差随经验下降。

### M4：持续学习
- 学新技能后旧技能保留；
- 验收：遗忘率 < 20%，新任务样本效率提升。

### M5：自主目标
- 无外部任务时，自己提出可完成的小目标；
- 验收：目标非退化、可完成、能带来技能增长。

## 10. 评估（不是"看起来像"）

- 新词 1–3 次示范的学会率；
- 未见组合的指令成功率；
- 一次示范后的技能迁移率；
- 多步任务成功率；
- 学新忘旧的程度；
- 不确定时提问的校准（该问时问，不该问时别问）；
- 人工接管率。

## 11. 失败模式（要提前防）

- **技能库污染**：没测试的技能入库 → 必须验证；
- **世界模型自嗨**：预测错还继续规划 → 必须用结果修正；
- **奖励黑客**：只优化验证器 → 多验证器/老师抽检；
- **灾难性遗忘**：新技能覆盖旧技能 → 版本化 + 重放；
- **硬编码回潮**：为了快速演示加 `if` → 代码审查红线；
- **假装理解**：低置信度还猜 → 必须问。

## 12. 现在这版玩具怎么接上

当前 `genesis-core` 已有：

- `Memory`（概念/词/经历）；
- `Agent`（教词/纠正/指令）；
- `Store`（state.json + events.jsonl）；
- HTTP + TS 控制台。

当前进度：

- **M1 完成**：动词表删除，动作短语由老师教；
- **M2 完成**：一次示范 → 参数化技能 → 换对象复用；
- **M2.5 完成**：两次示范自动发现参数，不需要手填 `params`；
- 运行时 loop 已用 mock 传感器/执行器验证（成功/失败路径）。

下一轮 M3：

1. 从示范前后状态推断 **precondition**；
2. 实现可学习的 `WorldModel`（预测动作后果 + 不确定性）；
3. 规划器把技能串成多步任务；
4. 预测失败 → 诊断 → 重规划，而不是盲目重试；
5. 用 held-out 多步任务验收。

**验收通过，它就不再是玩具；验收不过，就继续改 loop，而不是加功能。**
