# SPDX-License-Identifier: MPL-2.0
"""Build the Windows download of the Kamimashita Engine: dist/kamimashita-engine-<version>-windows.zip holding
kamimashita_engine.exe (built here with cargo, release), README.txt (engine/README.txt), LICENSE and
LICENSE-OpenH264.txt (the notice of the movie decoder built into the program) and THIRD-PARTY.txt (the other
crates' notices, tools/scripts/notices.py). No game data, and none of this PC's paths: rustc writes source paths into
a program, and those under the user's folder hold the user's name.

Usage: python tools/scripts/package.py
"""
import os
import pathlib
import re
import subprocess
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
ENGINE = ROOT / "engine"


def main():
    cargo_home = pathlib.Path(os.environ.get("CARGO_HOME", pathlib.Path.home() / ".cargo"))
    # This build gets a folder of its own, so that it and the normal one don't replace each other's program.
    target = ENGINE / "target" / "package"
    flags = [f"--remap-path-prefix={cargo_home}=cargo", f"--remap-path-prefix={ROOT}=repo"]
    env = {**os.environ, "CARGO_ENCODED_RUSTFLAGS": "\x1f".join(flags)}
    subprocess.run(["cargo", "build", "--release", "--target-dir", target], cwd=ENGINE, env=env, check=True)
    exe = target / "release" / "kamimashita_engine.exe"
    program = exe.read_bytes().lower().replace(b"\\", b"/")
    for folder in (pathlib.Path.home(), ROOT):
        if folder.as_posix().lower().encode() in program:
            sys.exit(f"{exe} holds a path of this PC: {folder}")
    version = re.search(r'^version = "(.+)"', (ENGINE / "Cargo.toml").read_text(), re.M).group(1)
    out = ROOT / "dist" / f"kamimashita-engine-{version}-windows.zip"
    out.parent.mkdir(exist_ok=True)
    files = {
        "kamimashita_engine.exe": exe,
        "README.txt": ENGINE / "README.txt",
        "LICENSE": ROOT / "LICENSE",
        "LICENSE-OpenH264.txt": ENGINE / "LICENSE-OpenH264.txt",
        "THIRD-PARTY.txt": ROOT / "dist" / "THIRD-PARTY.txt",
    }
    notices = pathlib.Path(__file__).with_name("notices.py")
    subprocess.run([sys.executable, "-I", notices, files["THIRD-PARTY.txt"]], check=True)
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for name, path in files.items():
            z.write(path, name)
    print(out, out.stat().st_size, "bytes")


if __name__ == "__main__":
    main()
