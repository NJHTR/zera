# M1 验收：从示范学动作，去掉动词表

## 改了什么

- 删除 `VERBS` 硬编码常量；
- 新增 `ActionPattern`：`phrase -> tool`，由老师教；
- `Agent::teach_action(phrase, tool, object_arg)`；
- `Agent::command` 用**已学短语**做最长前缀匹配，不再查固定动词表；
- API：`POST /api/teach_action`；
- 控制台：新增“教一个动作”面板；
- `MemoryStatus` 增加 `actions` 计数。

## 测试

```text
cargo test
6 passed
```

关键用例：

- `learned_action_phrase_works_on_a_new_word`
  - 教 `抓 -> grasp`
  - `抓苹果` → `action {tool: "grasp"}`
  - `拿苹果` → `need_clarification`（没教过，不猜）

## E2E

```text
教动作前： 抓苹果 -> need_clarification
教 抓=grasp
教动作后： 抓苹果 -> action {tool: "grasp", object: "苹果"}
未教短语： 拿苹果 -> need_clarification
```

## 还没有的

- 短语仍是字符串前缀匹配，不是真正的语义解析；
- 动作只是意图，不执行真实工具；
- 没有技能归纳/世界模型。

下一轮 M2：一次示范 → 归纳 `place(object, target)` → 换对象复用。
