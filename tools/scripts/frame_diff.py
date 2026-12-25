# SPDX-License-Identifier: MPL-2.0
"""Compare two folders of frames (frame_00000.png ...), as two `--out` renders write them. For each frame: the pixels
where a channel differs by more than 8, and the mean absolute difference per channel (which also shows small even
shifts that the count misses). Prints the runs of frames that differ and the totals.

usage: python tools/scripts/frame_diff.py OLD NEW [--frames N]
       python tools/scripts/frame_diff.py --self-test
"""
import os
import sys

import numpy as np
from PIL import Image

THRESHOLD = 8


def diff(a, b):
    """(pixels with a channel off by more than THRESHOLD, mean absolute difference per channel)."""
    d = np.abs(a.astype(np.int16) - b.astype(np.int16))
    return int((d.max(axis=2) > THRESHOLD).sum()), float(d.mean())


def load(folder, i):
    return np.asarray(Image.open(os.path.join(folder, f"frame_{i:05d}.png")).convert("RGB"))


def main(old, new, frames):
    rows, total = [], 0.0
    for i in range(frames):
        n, mad = diff(load(old, i), load(new, i))
        total += mad
        if n or mad > 0.01:
            rows.append((i, n, mad))
    runs = []
    for i, n, mad in rows:
        if runs and runs[-1][1] == i - 1:
            r = runs[-1]
            r[1], r[2], r[3] = i, max(r[2], n), max(r[3], mad)
        else:
            runs.append([i, i, n, mad])
    for a, b, n, mad in runs:
        print(f"frames {a}-{b}: up to {n} pixels off by more than {THRESHOLD}, mean difference up to {mad:.3f}")
    print(f"{len(rows)} of {frames} frames differ; mean difference over all frames {total / max(frames, 1):.4f}")


def self_test():
    a = np.zeros((4, 4, 3), np.uint8)
    b = a.copy()
    b[0, 0] = [9, 0, 0]  # one pixel over the threshold
    b[1, :] = [2, 2, 2]  # a small even shift: under the threshold, but in the mean
    n, mad = diff(a, b)
    assert n == 1, n
    assert abs(mad - (9 + 4 * 2 * 3) / 48) < 1e-9, mad
    print("self-test ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    else:
        old, new = sys.argv[1], sys.argv[2]
        counts = [len([f for f in os.listdir(d) if f.startswith("frame_")]) for d in (old, new)]
        if counts[0] != counts[1]:
            print(f"frame counts differ: {counts[0]} old, {counts[1]} new; comparing the first {min(counts)}")
        count = min(counts)
        frames = int(sys.argv[sys.argv.index("--frames") + 1]) if "--frames" in sys.argv else count
        main(old, new, frames)
