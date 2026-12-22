#!/usr/bin/env python3
"""Stage an internally smoke-tested default CLI binary and SHA-256 (no release)."""
import hashlib
import os
import platform
import shutil
import subprocess
import tempfile
from pathlib import Path


def main():
    name = "cipher1.exe" if os.name == "nt" else "cipher1"
    binary = (Path("target") / "release" / name).resolve(strict=True)
    version = subprocess.check_output([binary, "--version"], text=True).strip()
    if "streaming-zstd" in version:
        raise RuntimeError("default preview candidate unexpectedly exposes streaming")
    with tempfile.TemporaryDirectory(prefix="cipher1-preview-") as directory:
        temp = Path(directory)
        source, frame, restored = (temp / n for n in ("source.bin", "frame.c1nx", "restored.bin"))
        payload = bytes(range(256)) * 33
        source.write_bytes(payload)
        for command in (["encode", source, frame], ["inspect", frame], ["decode", frame, restored]):
            subprocess.run([binary, *command], check=True)
        if restored.read_bytes() != payload or source.read_bytes() != payload:
            raise RuntimeError("release-mode CLI smoke round trip failed")
        overwrite = subprocess.run([binary, "decode", frame, restored], capture_output=True)
        if overwrite.returncode == 0 or restored.read_bytes() != payload:
            raise RuntimeError("release-mode output protection failed")
    stage = Path("target/preview-candidate")
    stage.mkdir(parents=True, exist_ok=True)
    artifact = stage / name
    shutil.copy2(binary, artifact)
    with artifact.open("rb") as handle:
        sha = hashlib.file_digest(handle, "sha256").hexdigest()
    (stage / "SHA256SUMS").write_text(f"{sha}  {name}\n", encoding="ascii")
    (stage / "BUILD.txt").write_text(
        f"{version}\n{platform.platform()}\n{platform.machine()}\n"
        + subprocess.check_output(["git", "rev-parse", "HEAD"], text=True)
        + subprocess.check_output(["rustc", "--version", "--verbose"], text=True)
        + "CI candidate only; not a public release.\n",
        encoding="utf-8",
    )
    for license_file in ("LICENSE", "LICENSE-MIT", "LICENSE-APACHE"):
        shutil.copy2(license_file, stage / license_file)
    shutil.copy2("Cargo.lock", stage / "Cargo.lock")


if __name__ == "__main__":
    main()
