# QH-101 · 第一次自验

2026-12-13 · Codex · [任务卡](../../P0.1.md#qh-101) · [提验记录](../../evidence/QH-101-01/record.json) · [自验输出](checks.txt)

**通过 3/3。** 被测提交 `cfbaf085b79f493cd5e0a07abc2d6476901e0fda`。复核了提验时的锁文件和两份样例摘要，在独立检出中从空构建目录重跑。复核工具只用于这次验收，没有改变被测代码或原始记录。

| 条件 | 复核结果 |
| --- | --- |
| 构建与边界 | Rust 1.100.1，macOS arm64。10 项集成测试全部通过，格式和 Clippy 通过。常规依赖树仅含本包，只保留 Cargo 清单、锁文件及 src 也能编译核心库。 |
| 42 点原例与四个独立变体 | 逐点比对 5 × 42 对整数 I/Q，频轴、缩放、掩码、偏置和请求顺序与各自输入一致。 |
| 966 点生成及隔离 | 删除两套样例的答案后，8 个场景的完整分析输入保持相同。用复数除法独立核对 3 × 966 个样本，最大复数绝对误差 1.24127 × 10⁻¹⁶，小于本次对照阈值 10⁻¹⁴。修改 B/R2 中心只影响该路采样，零深度时不改变分析输入。 |

该阈值只用于核对合成公式。规格冻结、器件匹配、谷底判定、缓存和科学结论由 QH-102 至 QH-106 分别验收。

## 复跑附加检查

在仓库根目录按[项目说明](../../../../README.md)配置 Rust，准备已缓存的锁定依赖和 Python 3。以下命令在临时目录使用[测试适配器](self_review.rs)输出观测，由[独立核对脚本](verify_samples.py)按设计公式比较。Python 不参与引擎运行。

```sh
set -eu
review="$PWD/docs/progress/reviews/QH-101-01"
rev=cfbaf085b79f493cd5e0a07abc2d6476901e0fda
work=$(mktemp -d)
git clone --quiet --local --no-hardlinks --no-checkout . "$work/checkout"
git -C "$work/checkout" checkout --quiet --detach "$rev"
(cd "$work/checkout" && cargo test --locked --offline -- --test-threads=1)
mkdir "$work/probe" "$work/lib-only"
git archive "$rev" | tar -xf - -C "$work/probe"
git archive "$rev" Cargo.toml Cargo.lock src | tar -xf - -C "$work/lib-only"
(cd "$work/lib-only" && cargo build --lib --locked --offline)
cp "$review/self_review.rs" "$work/probe/tests/"
(cd "$work/probe" && cargo test --locked --offline --test self_review)
(cd "$work" && python3 "$review/verify_samples.py")
```
