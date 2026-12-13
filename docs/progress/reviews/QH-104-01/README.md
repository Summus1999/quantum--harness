# QH-104 · 首次独立自验

**通过 3/3。** Codex 另行克隆被测提交 `fa641620a70fadaf8b49e353604c6e01aca09ef6`，从空目录离线构建。[提验记录](../../evidence/QH-104-01/record.json) · [逐路证据](../../evidence/QH-104-01/verification.txt) · [复核输出](checks.txt)

常规 Rust 67/67、管理 6/6，格式、严格 Clippy、文档和历史流水检查通过。与提验记录对照，输入清单、六路候选、区间和质量输出一致。优化构建另外复跑 19 项提取测试，未重复计入总数。

## 独立检查

[测试程序](probe.rs)只调用公开的清单和提取接口。它用测试环境标签导出结果，不拿额外向量的清单摘要冒充提验环境。对照侧用 [Python Fraction](verify.py) 从整数、十进制原文和二进制浮点位型求精确有理数。逐点判断是否有其他点可以严格排除当前候选，独立排序检查最小和次小值，并验证 Rust 的区间包含精确值。测试数据和对照程序均不参与引擎运行。

| 验收条件 | 独立实测 |
| --- | --- |
| 整数与极值 | 512 组 int16 码值各跑等比和非等比两次，每组含双分量 −32768。原例两批的三路分别选 4、2，平方和 5。整数路径比较原码值，物理量按比例平方另算。 |
| 数学并列 | 将 (1,7)、(5,5) 放入七点中所有 21 种双位置组合。每次都保留两候选，均无唯一谷底。包含并列点落在边缘的情形。 |
| 区间与质量 | 729 组三点竞争组合覆盖符号、跨零、端点接触和相交。1,024 组宽指数输入覆盖极小乘积及非退化界。另对无答案的 966 个仿真点检查最小值及次小值区间，六路原始索引为 80、80、80、40、47、40。 |

2,798 个七点窗口加六条 161 点曲线，共 2,804 次独立判定，其中 890 个唯一内点、566 个并列、338 个边缘最小、1,010 个精度不足。结果全部一致。缺界、非有限值、掩码和形状错误另由主测试覆盖。

QH-101 的逐点对照、QH-102 的混合样例 v2 清单重建和 QH-103 的时间及坐标检查也通过。只在临时副本迁移历史测试的字段访问和枚举匹配。原有两类样本编码不变，新带界类型有独立类型标签。QH-104 提验绑定当前数值实现，与 QH-102 仅绑定登记模块的测试环境不同。

## 复跑附加检查

在仓库根目录按 README 配置项目工具链，使用已有锁定依赖和启用断言的 Python 3。命令仅向临时目录写入数据。

```sh
set -eu
export CARGO_NET_OFFLINE=true
d="$PWD/docs/progress/reviews/QH-104-01"
rev=fa641620a70fadaf8b49e353604c6e01aca09ef6
work=$(mktemp -d)
git clone --quiet --local --no-hardlinks --no-checkout . "$work/checkout"
git -C "$work/checkout" checkout --quiet --detach "$rev"
(cd "$work/checkout" && cargo test --locked && cargo test --locked --test grid_min -- --show-output --test-threads=1)
mkdir "$work/probe"
git archive "$rev" | tar -xf - -C "$work/probe"
cp "$d/probe.rs" "$work/probe/tests/"
(cd "$work/probe"
 python3 "$d/verify.py"
 cargo test --release --locked --test grid_min -- --test-threads=1
 cargo test --locked --test analysis_spec -- --show-output --test-threads=1 > "$work/legacy102.txt"
 python3 docs/progress/reviews/QH-102-02/verify.py "$work/legacy102.txt"
 sed -e 's/\.requested_quantities/.spec.requested_quantities/g' -e 's/\.index_window/.spec.window.range/g' -e 's/row\.if_hz/row.axis.raw_hz()/g' -e '/Samples::Complex64(p) => json!(p),/a\
                Samples::BoundedComplex64(_) => panic!("unexpected bounded sample in historical fixture"),
' docs/progress/reviews/QH-101-01/self_review.rs > tests/self_review.rs
 cargo test --locked --test self_review
 cp docs/progress/reviews/QH-103-01/probe.rs tests/references_review.rs
 sed 's/"--test", "probe"/"--test", "references_review"/' docs/progress/reviews/QH-103-01/verify.py > verify_references.py
 python3 verify_references.py)
(cd "$work" && python3 probe/docs/progress/reviews/QH-101-01/verify_samples.py)
```
