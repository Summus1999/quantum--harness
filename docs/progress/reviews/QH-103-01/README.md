# QH-103 · 独立自验

**通过 3/3。** Codex 对被测提交 `cc0c167320f303045ca0ee961c34ebbe8556a98a` 重新独立克隆，从空构建目录离线复跑。[提验记录](../../evidence/QH-103-01/record.json) · [绑定与路径实测](../../evidence/QH-103-01/verification.txt) · [复核输出](checks.txt)

Rust 48/48，进度测试 6/6，格式、严格 Clippy、文档和历史流水校验通过。两次干净检出的输入摘要、逐项参照及换算输出相同。

| 验收条件 | 独立验证 |
| --- | --- |
| 采集与通道 | 逆序导入并反排授权，B/R3 保留 d3、d4 和 p3，42 个通道刻度仍可换算，依赖 R3 的两项不能比较器件。按 +08:00 与 UTC 逐秒对照采集区间内外共 62 个读回时刻，并检查 59 对相邻、59 对重叠的绑定。 |
| 精确换算 | 用 Python Decimal 产生 2,056 个输入与预期，覆盖 Hz、kHz、MHz、GHz、i64 两端、上下溢和亚 Hz。Rust 结果逐项一致。两组扫频的 B/R2 均从 48,350,000 Hz 换算至 6,500,350,000 Hz，独立 RF 输入不再叠加本振。 |
| 参照范围 | 删除样例预期，改用 [20,000,000, 80,000,000) Hz 的 IF 窗，逐点核对 42 + 3 × 966 个刻度及各自 RF 可用性。见下表。 |

| 966 点输入 | 可还原 RF 坐标数 | 单路比较依据 | 有序频差比较依据 |
| --- | ---: | --- | --- |
| 完整 | 966 | 三路 | 两对 |
| B 无 LO 数值 | 483 | 无 | 两对，B 以共用固定本振抵消 |
| 再缺共用关系和边带 | 0 | 无 | 无，仍保留两批 IF |

这里只验证计算前的参照及身份。仿真按专题 00 的整批模型解释，实测型记录要求提供真实时标。没有按像素选点、提取谷底、输出数值结论或访问设备。

QH-101 复核去掉答案后 210 对整数 I/Q、2,898 个合成复数样本一致。仅在临时目录调整历史取数代码的字段路径。QH-102 的独立编码脚本同样通过，原有 471 字节规格与 2,088 字节混合样例清单保持一致。

## 复跑

在仓库根目录按 README 配置 Rust 工具链，准备已缓存的锁定依赖及开启断言的 Python 3。[附加测试](probe.rs)只复制到临时副本，[对照脚本](verify.py)只在该副本生成输入和输出。

```sh
set -eu
export CARGO_NET_OFFLINE=true
d="$PWD/docs/progress/reviews/QH-103-01"
rev=cc0c167320f303045ca0ee961c34ebbe8556a98a
work=$(mktemp -d)
git clone --quiet --local --no-hardlinks --no-checkout . "$work/checkout"
git -C "$work/checkout" checkout --quiet --detach "$rev"
(cd "$work/checkout" && cargo test --locked && cargo test --locked --test capture_references -- --show-output --test-threads=1)
mkdir "$work/probe"
git archive "$rev" | tar -xf - -C "$work/probe"
cp "$d/probe.rs" "$work/probe/tests/"
(cd "$work/probe"
 python3 "$d/verify.py"
 cargo test --locked --test analysis_spec -- --show-output --test-threads=1 > "$work/legacy102.txt"
 python3 docs/progress/reviews/QH-102-02/verify.py "$work/legacy102.txt"
 sed -e 's/\.requested_quantities/.spec.requested_quantities/g' -e 's/\.index_window/.spec.window.range/g' -e 's/row\.if_hz/row.axis.raw_hz()/g' docs/progress/reviews/QH-101-01/self_review.rs > tests/self_review.rs
 cargo test --locked --test self_review)
(cd "$work" && python3 probe/docs/progress/reviews/QH-101-01/verify_samples.py)
```
