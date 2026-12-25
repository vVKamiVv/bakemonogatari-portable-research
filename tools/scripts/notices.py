# SPDX-License-Identifier: MPL-2.0
"""Write the notices of the Rust crates built into kamimashita_engine.exe (Windows): each crate's name, version,
license and authors, then the text of its license files (LICENSE*, COPYING*, NOTICE*, as the crate ships them).
Crates reached only as build or dev dependencies, and proc-macros, are left out: they are not in the program.
Reads `cargo metadata` (offline, from the crates already downloaded by a build).

Usage: python tools/scripts/notices.py OUT.txt
"""
import json
import pathlib
import subprocess
import sys

ENGINE = pathlib.Path(__file__).resolve().parents[2] / "engine"
TARGET = "x86_64-pc-windows-msvc"


def built_in():
    """The packages the program links, root excluded, sorted by name."""
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--offline", "--filter-platform", TARGET],
        cwd=ENGINE, check=True, capture_output=True, text=True).stdout)
    pkgs = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    seen, todo = set(), [meta["resolve"]["root"]]
    while todo:
        for d in nodes[todo.pop()]["deps"]:
            normal = any(k["kind"] is None for k in d["dep_kinds"])
            macro = any("proc-macro" in t["kind"] for t in pkgs[d["pkg"]]["targets"])
            if normal and not macro and d["pkg"] not in seen:
                seen.add(d["pkg"])
                todo.append(d["pkg"])
    return sorted((pkgs[i] for i in seen), key=lambda p: (p["name"], p["version"]))


def main():
    out = []
    for p in built_in():
        folder = pathlib.Path(p["manifest_path"]).parent
        files = sorted(f for f in folder.iterdir()
                       if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE")))
        out.append("=" * 100)
        out.append(f"{p['name']} {p['version']}  license: {p.get('license') or p.get('license_file') or '?'}")
        if p.get("authors"):
            out.append("authors: " + ", ".join(p["authors"]))
        if p.get("repository"):
            out.append("source: " + p["repository"])
        if not files:
            out.append("(the crate ships no license file; its license is the one named above)")
        for f in files:
            out.append(f"--- {f.name}")
            out.append(f.read_text(encoding="utf-8", errors="replace").strip())
        out.append("")
    head = ("Notices of the Rust crates built into kamimashita_engine.exe, written by tools/scripts/notices.py.\n"
            "OpenH264's own notice is in LICENSE-OpenH264.txt.\n\n")
    pathlib.Path(sys.argv[1]).write_text(head + "\n".join(out), encoding="utf-8")
    print(sum(l.startswith("=") for l in out), "crates ->", sys.argv[1])


if __name__ == "__main__":
    main()
