"""Build the Windows download of the Kamimashita Engine: dist/kamimashita-engine-<version>-windows.zip holding
kamimashita_engine.exe (built here with cargo, release), README.txt (engine/README.txt), LICENSE and
LICENSE-OpenH264.txt (the notice of the movie decoder built into the program). No game data.

Usage: python tools/scripts/package.py
"""
import pathlib
import re
import subprocess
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
    }
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for name, path in files.items():
            z.write(path, name)
    print(out, out.stat().st_size, "bytes")


if __name__ == "__main__":
    main()
