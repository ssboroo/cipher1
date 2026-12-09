import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


def find_cli():
    configured = os.environ.get("CIPHER1_BIN")
    if configured:
        return configured
    name = "cipher1.exe" if os.name == "nt" else "cipher1"
    candidate = Path("target") / "release" / name
    if candidate.exists():
        return str(candidate.resolve())
    found = shutil.which("cipher1")
    if found:
        return found
    raise RuntimeError("cipher1 binary not found; build with cargo build --release -p cipher1-cli")


class CliSmokeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.binary = find_cli()

    def run_cli(self, *args):
        return subprocess.run([self.binary, *map(str, args)], check=True, capture_output=True, text=True)

    def test_version_and_c1nx_round_trip(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, frame, restored = root / "source.bin", root / "frame.c1nx", root / "restored.bin"
            source.write_bytes(bytes(range(256)) * 16)
            self.assertIn("cipher1", self.run_cli("--version").stdout)
            self.run_cli("encode", source, frame)
            self.assertIn("integrity=verified", self.run_cli("inspect", frame).stdout.replace("Encoded", ""))
            self.run_cli("decode", frame, restored)
            self.assertEqual(source.read_bytes(), restored.read_bytes())

    def test_narf_transform_round_trip(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, encoded, restored = root / "source.bin", root / "source.narf", root / "restored.bin"
            source.write_bytes((b"nexus-transform-" * 8192) + bytes(range(256)))
            self.run_cli("transform", "encode", source, encoded)
            self.run_cli("transform", "decode", encoded, restored)
            self.assertEqual(source.read_bytes(), restored.read_bytes())

    def test_existing_output_is_not_overwritten(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, output = root / "source.bin", root / "output.c1nx"
            source.write_bytes(b"input")
            output.write_bytes(b"keep")
            result = subprocess.run([self.binary, "encode", str(source), str(output)], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(output.read_bytes(), b"keep")


if __name__ == "__main__":
    unittest.main()
