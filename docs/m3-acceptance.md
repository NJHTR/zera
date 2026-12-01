# M3 验收：前置条件、世界模型、重规划

## 完成的行为

| 行为 | 状态 | 证据 |
|---|---|---|
| 从带 before/after 的示范推断前置条件 | ✅ | `traces_infer_a_common_precondition` |
| 可学习的符号世界模型 | ✅ | `SymbolicWorldModel` + 2 tests |
| 3 步计划执行 | ✅ | `three_step_plan_succeeds` |
| 工具失败触发一次重规划 | ✅ | `tool_failure_triggers_one_replan` |
| 重规划次数上限 | ✅ | `replan_limit_is_enforced` |
| episode 记录 replans | ✅ | `EpisodeTrace.replans` |

## 设计审视后改的结构

1. `Planner` 从返回 `Vec<Action>` 改为 `Plan`，并增加 `replan(failure)`；
2. `Skill` 增加 `precondition`，从多次示范的 before 状态推断公共事实；
3. 新增 `SymbolicWorldModel`：按 `(tool,args)` 记录 after 状态，预测最高频结果，`confidence = count/total`，`uncertainty = 1 - confidence`；
4. `Facts` 统一为 `runtime::Facts`，不再两处重复定义；
5. `Verifier` 增加 `verify_state`，去掉初始检查里伪造 `success: true`；
6. `run_episode` 在 `Outcome.success == false` 时触发 `replan`，有上限。

## 测试

```text
cargo test
16 passed
```

## API

`POST /api/teach_skill_traces`：

```json
{
  "name": "place_object",
  "demos": [
    {"before":{"hand":"empty"},
     "actions":[{"tool":"grasp","args":{"object":"cup"}},
                {"tool":"place","args":{"object":"cup","target":"table"}}],
     "after":{"placed":"cup"}},
    {"before":{"hand":"empty"},
     "actions":[{"tool":"grasp","args":{"object":"apple"}},
                {"tool":"place","args":{"object":"apple","target":"desk"}}],
     "after":{"placed":"apple"}}
  ],
  "postcondition": {"placed":"$object"}
}
```

返回的 skill 自动带：

```json
"params": ["object","target"],
"precondition": {"hand":"empty"}
```

## 诚实的边界（M3.5）

- **世界模型已实现，但规划器还没有真正用它来选动作**；
- `Agent` 执行技能前还没有强制检查 precondition；
- 失败只识别 `ToolError`，还没有 `PredictionMismatch` / `Precondition` 诊断；
- 执行器仍是符号 demo，不是真实工具；
- 没有分支/循环计划。

## 下一轮 M3.5

1. `SkillPlanner`：用 `precondition` + `WorldModel.predict` 选技能/排序；
2. `Agent` 执行技能前检查前置条件，失败给明确诊断；
3. 预测与观察不一致时，标记世界模型不确定，触发探索/重规划；
4. 接一个真实沙箱工具（文件/目录），仍用测试验证。
