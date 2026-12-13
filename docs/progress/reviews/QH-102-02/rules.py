"""在独立临时目录模拟单项规则登记换版。保持实现标识和全部观测不变。"""
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

review = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory() as t:
    root = Path(t)
    for f in ("Cargo.toml", "Cargo.lock"):
        shutil.copy(f, root)
    for f in ("src", "tests/support", "docs/design/examples"):
        shutil.copytree(f, root / f)
    shutil.copy(review / "probe.rs", root / "tests")
    registry = root / "src/science/method.rs"
    fixture = root / "docs/design/examples/mixed-evidence.json"
    source = registry.read_text()
    original = json.loads(fixture.read_text())["input"]
    specs, manifests = set(), set()
    for key in (None, "numeric_policy_version", "quality_version",
                "condition_rule_version", "evidence_rule_version"):
        spec = original["analysis_spec"].copy()
        if key:
            old = spec[key]
            assert source.count(f'"{old}"') == 1
            spec[key] = "review-next"
            registry.write_text(source.replace(f'"{old}"', '"review-next"'))
        fixture.write_text(json.dumps({"input": dict(original, analysis_spec=spec)}))
        output = subprocess.check_output(
            ["cargo", "test", "--quiet", "--locked", "--offline", "--test", "probe",
             "rule_snapshot", "--", "--exact", "--nocapture"], cwd=root, text=True)
        pair = re.search(r"SNAPSHOT \[(.*?)\] \[(.*?)\]", output)
        a, b = (v.replace(", ", "") for v in pair.groups())
        print(key or "base", a, b)
        specs.add(a)
        manifests.add(b)
    assert len(specs) == len(manifests) == 5
