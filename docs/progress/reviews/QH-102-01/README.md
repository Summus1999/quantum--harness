# QH-102 · 首轮独立自验退回

被测提交 `e263660f25fabfc401280c21872e63437e4466da`。[提验记录](../../evidence/QH-102-01/record.json)保持原样。[实际输出](checks.txt)记录另一次干净克隆和[三条附加反例](partial.rs)。

原有 Rust 29 项和管理测试 6 项复跑通过。第 2 条未通过独立自验。逐次删除 B 的读出功率、B 的参考平面、共享本振稳定性声明时，三次均在测试适配器反序列化处失败，未保留原来的五个请求。领域模型也无法单独表示这些缺项。已知偏置仍应保留，不能填入零或否定值，也不能因此丢弃整条工况。

按仓库 README 配置工具链，在仓库根目录运行以下命令复现第一次失败。临时探针只使用混合样例，编译时另有未使用的测试助手提示。

```sh
probe=$(mktemp -d)
git archive e263660f25fabfc401280c21872e63437e4466da | tar -xf - -C "$probe"
cp docs/progress/reviews/QH-102-01/partial.rs "$probe/tests/"
(cd "$probe" && cargo test --offline --locked --test partial -- --test-threads=1)
```
