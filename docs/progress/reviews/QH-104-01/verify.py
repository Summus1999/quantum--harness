"""Independent exact rational oracle. Run at the root of a disposable source checkout."""
import itertools
import json
import math
import random
import struct
import subprocess
from collections import Counter
from fractions import Fraction as F
from pathlib import Path

if not __debug__:
    raise RuntimeError("Run with assertions enabled")

rng = random.Random(104)
cases = []
expected = []


def integers(i, q, si="0.1", sq="0.1"):
    cases.append(dict(kind="int", i=i, q=q, si=si, sq=sq))
    raw = [x*x + y*y for x, y in zip(i, q)]
    physical = [(x*F(si))**2 + (y*F(sq))**2 for x, y in zip(i, q)]
    expected.append(([(p, p) for p in physical], raw if F(si) == F(sq) else None))


def squared(pair):
    lo, hi = map(F, pair)
    return (0 if lo <= 0 <= hi else min(lo*lo, hi*hi), max(lo*lo, hi*hi))


def bounds(iq):
    return [tuple(a+b for a, b in zip(squared(i), squared(q))) for i, q in iq]


def bits(x):
    return int.from_bytes(struct.pack(">d", x), "big")


def floating(iq):
    cases.append(dict(kind="float", bits=[[[bits(x) for x in pair] for pair in point] for point in iq]))
    expected.append((bounds(iq), None))


for a, b in itertools.combinations(range(7), 2):
    i, q = [12]*7, [3]*7
    i[a], q[a], i[b], q[b] = 1, 7, 5, 5
    integers(i, q)
for _ in range(512):
    i, q = ([rng.randrange(-32768, 32768) for _ in range(7)] for _ in range(2))
    i[0] = q[0] = -32768
    integers(i, q, "0.100", "0.1")
    integers(i, q, "-0.23", "0.041")

# Exhaust three variable positions, including overlap, touching and sign changes.
choices = [(-2, -1), (-1, 1), (0, 0), (0, 1), (1, 1), (1, 2), (2, 2), (2, 3), (3, 4)]
for triple in itertools.product(choices, repeat=3):
    points = [((8, 8), (0, 0))]*7
    for k, pair in zip((0, 3, 6), triple):
        points[k] = (pair, (0, 0))
    floating(points)

# Force all seven indices to be competitive. Check inclusion even with tiny FMA residuals.
for _ in range(512):
    i, q = (math.ldexp(rng.uniform(1, 2), rng.randrange(-505, 505)) for _ in range(2))
    floating([((i, i), (q, q))]*7)
    floating([((-i, i), (-q, q))]*7)

Path("vectors.json").write_text(json.dumps(cases))
subprocess.run(["cargo", "test", "--release", "--locked", "--offline", "--test", "probe"], check=True)
results = json.loads(Path("observed.json").read_text())
assert len(results) == len(cases) + 6
for row in results[-6:]:
    assert len(row["samples"]) == 161
    expected.append((bounds([((x, x), (y, y)) for x, y in row["samples"]]), None))


def encloses(actual, target):
    return F(actual[0]) <= target[0] <= target[1] <= F(actual[1])


counts = Counter()
for case, (row, (powers, raw)) in enumerate(zip(results, expected)):
    assert row["count"] == len(powers)
    # Candidate iff no other upper bound lies strictly below its lower bound.
    possible = [k for k, (lo, _) in enumerate(powers) if not any(hi < lo for _, hi in powers)]
    assert [k for k, _ in row["candidates"]] == possible, case
    for k, interval in row["candidates"]:
        assert encloses(interval, powers[k]), (case, k)
    if raw is not None:
        assert row["scores"] == sorted(raw)[:2]
    else:
        low, high = [sorted(endpoints) for endpoints in zip(*powers)]
        for j in (0, 1):
            assert encloses(row["scores"][j], (low[j], high[j])), (case, j)
    if len(possible) > 1:
        exact = all(powers[k][0] == powers[k][1] for k in possible)
        code = "tied_minimum" if exact else "precision_unresolved"
    else:
        code = "edge_minimum" if possible[0] in (0, len(powers)-1) else None
    assert row["codes"] == ([code] if code else []), (case, code, row)
    assert row["ties"] == (None if code == "precision_unresolved" else len(possible))
    assert row["dip"] == (None if code else possible[0])
    counts[code or "unique"] += 1
print("exact rational agreement:", len(cases), "seven-point windows and 6 generated traces (966 samples)")
print("21 tie placements, 1024 integer windows, 729 interval triples, 1024 wide-exponent cases")
print("quality counts:", dict(counts))
print("generated A/B indices:", [row["dip"] for row in results[-6:]])
