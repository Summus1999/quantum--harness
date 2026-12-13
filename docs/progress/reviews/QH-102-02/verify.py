"""在被测提交根目录运行。只读混合样例的 input，用标准库直接重建提验字节。"""
import copy
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

evidence = Path(sys.argv[1]).read_text()
sample = json.loads(Path("docs/design/examples/mixed-evidence.json").read_text())["input"]
registration = hashlib.sha256(Path("src/science/method.rs").read_bytes()).digest()
version = re.search(r'^version = "(.+)"$', Path("Cargo.toml").read_text(), re.M)[1]


def size(n):
    return struct.pack(">Q", n)


def value(x):
    if type(x) is bool:
        return b"t" if x else b"f"
    if type(x) is int:
        return b"i" + struct.pack(">q", x)
    if isinstance(x, str):
        return b"s" + size(len(x.encode())) + x.encode()
    if isinstance(x, list):
        return b"a" + size(len(x)) + b"".join(map(value, x))
    raise TypeError(x)


def optional(x):
    return b"-" if x is None else b"+" + value(x)


def fields(obj, keys):
    return b"".join(value(obj[key]) for key in keys.split())


def encode_spec(s):
    assert s["parameters"] == {} and not s.get("window_overrides")
    questions = s["requested_quantities"]
    return b"".join([
        value("qh/spec/v1"), fields(s, "batch_order difference"), b"a", size(len(questions)),
        *(fields(q, "quantity channels") for q in questions),
        fields(s["window"], "coordinate start end_exclusive"),
        b"a", size(0), value(s["algorithm_version"]), b"m", size(0),
        fields(s, "numeric_policy_version quality_version condition_rule_version evidence_rule_version")
    ])


def trace(ctx, row):
    hz = ctx["axes_hz"][row["channel_id"]]
    n = len(hz)
    assert n == len(row["I"]) == len(row["Q"]) == len(ctx["valid_mask"])
    payload = (b"qh/if-hz-mask-iq/v1" + size(n) + struct.pack(f">{n}q", *hz)
               + bytes(ctx["valid_mask"]) + b"i16" + struct.pack(f">{2*n}h", *row["I"], *row["Q"]))
    return (value(row["channel_id"]) + optional(row["port"]) + value(row["device_candidates"])
            + b"n" + size(n) + value("int16-iq") + fields(ctx["scale"], "I Q")
            + b"h" + hashlib.sha256(payload).digest())


def capture(ctx, batch):
    lo = batch["lo"]
    c = batch["conditions"]
    return b"".join([
        value(batch["capture_id"]), b"+",
        fields(batch, "dataset_id source_ref config_revision binding_revision path_revision interval_utc"),
        optional(lo["at"]), optional(lo["source_ref"]), optional(c["source_ref"]),
        optional(lo["readback_hz"]), b"+", optional(c["readout_power_dbm"]),
        optional(c["reference_plane"]), optional(c["bias_mv"]), b"a", size(len(batch["channels"])),
        *(trace(ctx, row) for row in batch["channels"])
    ])


def encode(data):
    ctx = data["shared_context"]
    spec = encode_spec(data["analysis_spec"])
    assert [x["capture_id"] for x in data["captures"]] == data["analysis_spec"]["batch_order"]
    manifest = b"".join([
        value("qh/manifest/v2"), b"b", size(len(spec)), spec, value(version), b"h", registration,
        value("synthetic-iq-v1"), optional(ctx["lab_id"]), value(ctx["chip_id"]),
        optional(ctx["mount_id"]), fields(ctx, "cooldown_id namespace"),
        optional(ctx["clock_id"]), optional(ctx["condition_scope"]), optional(ctx["shared_lo_group"]),
        optional(bool(ctx["shared_lo_group"])), optional(ctx["lo_constant_within_capture"]),
        optional(ctx["sideband"]), optional(ctx["mixing_stages"]), value(ctx["decoder_version"]),
        b"a", size(len(data["captures"])), *(capture(ctx, batch) for batch in data["captures"])
    ])
    return spec, manifest


def sha(data):
    return hashlib.sha256(data).hexdigest()


forward, manifest = encode(sample)
assert manifest == bytes.fromhex(re.search(r"^manifest-v2-hex (\w+)$", evidence, re.M)[1])
print(f"byte match: {len(forward)} spec bytes, {len(manifest)} manifest bytes, 6 channel hashes")
reverse = copy.deepcopy(sample)
reverse["analysis_spec"]["requested_quantities"][3]["channels"].reverse()
for pair, data in [("R2-R1", sample), ("R1-R2", reverse)]:
    s, m = encode(data)
    line = f"{pair} spec={sha(s)} manifest={sha(m)}"
    assert line in evidence
    print(line)

bias_hashes = []
for bias in (None, 0):
    changed = copy.deepcopy(sample)
    changed["captures"][1]["conditions"]["bias_mv"] = bias
    s, m = encode(changed)
    assert s == forward
    bias_hashes.append(sha(m))
assert len(set(bias_hashes)) == 2
assert f"bias absent={bias_hashes[0]} zero={bias_hashes[1]}" in evidence
print("missing and zero bias: two distinct hashes, both matched")
