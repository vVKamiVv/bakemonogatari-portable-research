# SPDX-License-Identifier: MPL-2.0
"""Build the Windows download of the Kamimashita Engine: dist/kamimashita-engine-<version>-windows.zip holding
kamimashita_engine.exe (built here with cargo, release), README.txt (engine/README.txt), LICENSE and
LICENSE-OpenH264.txt (the notice of the movie decoder built into the program) and THIRD-PARTY.txt (the other
crates' notices, tools/scripts/notices.py). No game data.

Usage: python tools/scripts/package.py
"""
import pathlib
import re
import subprocess
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
ENGINE = ROOT / "engine"


def main():
    subprocess.run(["cargo", "build", "--release"], cwd=ENGINE, check=True)
    version = re.search(r'^version = "(.+)"', (ENGINE / "Cargo.toml").read_text(), re.M).group(1)
    out = ROOT / "dist" / f"kamimashita-engine-{version}-windows.zip"
    out.parent.mkdir(exist_ok=True)
    files = {
        "kamimashita_engine.exe": ENGINE / "target" / "release" / "kamimashita_engine.exe",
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
