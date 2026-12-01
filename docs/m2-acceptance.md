# M2 验收：一次示范 → 技能 → 换对象复用

## 行为

老师演示一次“把杯子放到桌上”：

```text
grasp(object=cup)
place(object=cup, target=table)
```

系统归纳出：

```text
skill place_object(object, target):
    grasp(object=$object)
    place(object=$object, target=$target)
    postcondition: placed=$object, at=$target
```

## 验收

- 同一次示范，换 3 个新对象执行：

```text
apple  -> desk
book   -> shelf
bottle -> table
```

- 每个都跑完整 loop：`plan → predict → execute → verify`；
- 目标条件由后置条件实例化；
- 3/3 成功，符合“1 次示范 + 3 个新对象 ≥ 70%”。

## 测试

```text
cargo test
8 passed
```

关键用例：

- `one_demo_becomes_a_parameterised_skill`：参数化步骤与后置条件；
- `one_demo_skill_generalizes_to_a_new_object`：3 个新对象通过 loop 验证。

## API

```bash
curl -s localhost:8787/api/teach_skill \
  -H 'content-type: application/json' \
  -d '{
    "name": "place_object",
    "demo": [
      {"tool":"grasp","args":{"object":"cup"}},
      {"tool":"place","args":{"object":"cup","target":"table"}}
    ],
    "params": {"object":"object","target":"target"},
    "postcondition": {"placed":"$object","at":"$target"}
  }'

curl -s localhost:8787/api/instantiate_skill \
  -H 'content-type: application/json' \
  -d '{"name":"place_object","bindings":{"object":"apple","target":"desk"}}'
```

## 诚实的边界

- 参数槽目前由老师显式指定（`params` 映射），不是全自动发现；
- 前置条件还没有从示范里推断；
- 执行器是符号 demo，不是真实工具；
- 失败重试/世界模型还没有接进技能执行。

下一轮 M2.5/M3：

- 从多次示范自动发现参数（anti-unification）；
- 推断前置条件；
- 把技能接进真实工具/沙箱；
- 世界模型预测 + 失败诊断 + 重规划。
