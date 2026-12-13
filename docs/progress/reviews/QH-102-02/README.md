# QH-102 · 第二轮独立自验

**通过 2/2。** 被测提交 `4c9b3b09cc8cdb92109908b96d3eff180bc867ef`。[第二轮提验](../../evidence/QH-102-02/record.json) · [复跑和附加实测](checks.txt) · [首轮退回](../QH-102-01/README.md)

从独立干净克隆按提验步骤复跑，Rust 31/31、管理 6/6，格式、Clippy、文档和流水校验通过。比对清单字节、正反向摘要和缺失与零值输出，均与[提验日志](../../evidence/QH-102-02/verification.txt)一致。为避免重复，复跑日志省略相同的清单十六进制行。

| 条件 | 附加检查与结论 |
| --- | --- |
| 有序量、窗口与版本 | [独立编码](verify.py)只取原例 input，重建 471 字节规格及 2,088 字节清单，六路数据的轴、掩码、整数码值及来源均吻合。手动反转第四项后两个摘要均与实测一致。五项的全部 120 种排列逐一保持，产生 120 个不同规格摘要和 120 个不同清单摘要。 |
| 拒绝错误并保留缺项 | [附加测试](probe.rs)单独撤掉六个授权点，全部拒绝并指明批次和通道。用两项覆盖替代超长默认窗时通过，撤去 B 覆盖后准确报 B 越界。[首轮三条反例](../QH-102-01/partial.rs)原样复跑 3/3，功率、参考平面和本振稳定性可以分别缺失，偏置与五项顺序仍在。 |

[版本实验](rules.py)只在临时源码副本内分别换掉单个规则的登记和请求，固定测试环境及所有观测。原版本加四个变体得到五对不同摘要。未登记的请求仍由原构建拒绝。临时探针用固定测试标识控制变量，清单摘要与绑定登记源码的提验环境分开比较。外部脚本均为离线验收工具，不进入引擎。

QH-101 另跑去答案与逐点比对，只在临时副本更新历史探针的两个字段访问路径。整数 210/210，合成复数 2,898/2,898，最大绝对误差 1.24127 × 10⁻¹⁶。首轮的独立探针只调用部分测试助手，单独编译时有未使用提示。被测工程的严格 Clippy 无警告。

## 复跑附加验证

在仓库根目录按 README 设置 Rust 环境，使用已缓存的锁定依赖、启用断言的 Python 3 和 POSIX shell。

```sh
set -eu
d="$PWD/docs/progress/reviews/QH-102-02"
old="$d/../QH-101-01"
proof="$PWD/docs/progress/evidence/QH-102-02/verification.txt"
rev=4c9b3b09cc8cdb92109908b96d3eff180bc867ef
work=$(mktemp -d)
git clone --quiet --local --no-hardlinks --no-checkout . "$work/checkout"
git -C "$work/checkout" checkout --quiet --detach "$rev"
(cd "$work/checkout" && cargo test --locked --offline)
mkdir "$work/probe"
git archive "$rev" | tar -xf - -C "$work/probe"
cp "$d/../QH-102-01/partial.rs" "$d/probe.rs" "$work/probe/tests/"
(cd "$work/probe" && python3 "$d/verify.py" "$proof" &&
  cargo test --locked --offline --test partial --test probe -- --show-output --test-threads=1 &&
  python3 "$d/rules.py")
sed -e 's/\.requested_quantities/.spec.requested_quantities/g' -e 's/\.index_window/.spec.window.range/g' "$old/self_review.rs" > "$work/probe/tests/self_review.rs"
(cd "$work/probe" && cargo test --locked --offline --test self_review)
(cd "$work" && python3 "$old/verify_samples.py")
```

只验证科学受理和冻结。没有实现器件匹配、频率换算、谷底提取、缓存或报告。
