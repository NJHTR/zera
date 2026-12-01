# M3 设计审视：哪里不合理，怎么改

> 原则：先修 loop 的结构性问题，再加功能。

## 发现的问题

### 1. `Planner` 返回扁平 `Vec<Action>`，无法重规划

现状：

```rust
trait Planner {
    fn plan(&self, state, goal, world) -> Vec<Action>;
}
```

问题：

- 一次给完整动作序列，执行失败后没有接口改计划；
- 世界模型只在计划前用一次，执行中不更新计划；
- 多步任务里，第 2 步失败，第 3 步还会照旧执行。

改：

```rust
struct Plan { actions: Vec<Action> }

trait Planner {
    fn plan(...) -> Plan;
    fn replan(..., failure: &Failure) -> Plan { self.plan(...) } // 默认回退
}
```

`run_episode` 在执行失败时调用 `replan`，并记录 `replans`。

### 2. `Skill` 只有后置条件，没有前置条件

问题：

- 技能可能在手不空/目标不可达时被调用；
- 失败无法区分"前置条件不满足"和"执行错"。

改：

```rust
struct Skill {
    ...
    #[serde(default)]
    precondition: Facts,
}
```

从多次示范的 `before` 状态推断公共前置条件；老师也可以覆盖。

### 3. `WorldModel` 只有 trait，没有可学习实现

问题：

- 规划器拿不到"动作后果"；
- 无法度量预测误差/不确定性；
- 失败诊断没有依据。

改：加 `SymbolicWorldModel`：

- 以 `(tool, args)` 为键，记录观察到的 after 状态；
- `predict` 返回最高频结果，`confidence = count / total`；
- `uncertainty = 1 - confidence`；
- `update` 累积计数。

### 4. `Facts` 在 runtime/skill 里重复定义

问题：类型别名重复，容易漂移。

改：`skill` 复用 `runtime::Facts`，只保留一个定义。

### 5. `run_episode` 的初始检查伪造了 `success: true`

问题：为了检查初始状态，构造了一个假 Outcome，语义脏。

改：`Verifier` 增加 `verify_state(goal, state)`，默认用 Outcome 检查；初始检查走它。

### 6. 失败没有记录/诊断

问题：

- 失败后只继续下一步；
- 无法知道是预测错、工具错、还是前置条件错。

改：

```rust
enum FailureKind { ToolError, PredictionMismatch, Precondition, GoalUnreachable }
struct Failure { action, expected, observed, kind }
```

M3 先实现 `ToolError`（`Outcome.success == false`）触发 replan；其余类型在 M3.5。

## M3 验收（调整后）

```text
1. 两次示范 + before/after → 归纳 precondition；
2. SymbolicWorldModel 能预测 after 状态，重复观察后 confidence 上升；
3. 一个多步任务：第 2 步工具失败 → replan → 成功；
4. 没有无限重试：max_replans 限制；
5. 所有路径有 episode 记录。
```

## 不在 M3 范围

- 连续/视觉世界模型；
- 真实工具执行（仍是符号 demo）；
- 自动发现前置条件的参数化（先做精确公共事实）。
