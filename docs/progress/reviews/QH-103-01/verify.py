"""Generate exact vectors, then check each tick against the original evidence."""
import json
import random
import subprocess
from decimal import Decimal, getcontext
from pathlib import Path

if not __debug__:
    raise RuntimeError("Run with Python assertions enabled")
getcontext().prec = 80
rng = random.Random(103)
vectors = []
for power, unit in enumerate(("Hz", "kHz", "MHz", "GHz")):
    scale = 10 ** (3 * power)
    ticks = [-(2**63) - 1, -(2**63), 2**63 - 1, 2**63, 0, 1, -1]
    ticks += [rng.randint(-(2**63), 2**63 - 1) for _ in range(250)]
    for tick in ticks:
        for extra in (Decimal(0), Decimal("0.0001")):
            text = format((tick + extra) / scale, "f")
            hz = Decimal(text) * scale
            wanted = int(hz)
            if hz != wanted:
                wanted = "SubHertz"
            elif not -(2**63) <= wanted < 2**63:
                wanted = "Overflow"
            vectors.append([text, unit, wanted])
Path("decimal.json").write_text(json.dumps(vectors))
subprocess.run(["cargo", "test", "--locked", "--offline", "--test", "probe", "--",
                "--test-threads=1", "--show-output"], check=True)
print(f"Decimal agreement: {len(vectors)} cases in four units")

examples = Path("docs/design/examples")
observed = json.loads(Path("coordinates.json").read_text())
mixed = json.loads((examples / "mixed-evidence.json").read_text())["input"]
model = json.loads((examples / "readout-comparison.json").read_text())
assert set(observed) == {"mixed", "full", "missing_lo_value", "missing_frequency_mapping"}
for name, result in observed.items():
    count = 0
    known = 0
    if name == "mixed":
        axes = mixed["shared_context"]["axes_hz"]
        lo = {c["capture_id"]: c["lo"]["readback_hz"] for c in mixed["captures"]}
        devices = [{r["channel_id"]: r["device_candidates"] for r in c["channels"]}
                   for c in mixed["captures"]]
        available = [all(len(devices[0][ch]) == 1 and devices[0][ch] == devices[1][ch]
                         for ch in q["channels"]) for q in mixed["analysis_spec"]["requested_quantities"]]
    else:
        g = model["generator"]
        axes = {ch: [base + i * g["step_hz"] for i in range(g["points_per_window"])]
                for ch, base in g["first_if_hz"].items()}
        omit = next(c["omit"] for c in model["cases"] if c["id"] == name)
        lo = {cap: item["lo_readback_hz"] for cap, item in model["captures"].items()
              if f"captures.{cap}.lo_readback_hz" not in omit and "context.sideband" not in omit}
        available = [len(lo) == 2 or (len(q["channels"]) == 2 and "context.shared_lo_confirmed" not in omit)
                     for q in model["analysis_spec"]["requested_quantities"]]
    assert result["available"] == available
    for capture in ("A", "B"):
        assert set(result[capture]) == set(axes)
        for ch, hz in axes.items():
            row = result[capture][ch]
            assert row["axis"] == hz
            assert row["rf"] == [x + lo[capture] if capture in lo else None for x in hz]
            count += len(hz)
            known += sum(x is not None for x in row["rf"])
    print(f"{name} IF={count} RF={known} withheld={count-known} available={available}")
