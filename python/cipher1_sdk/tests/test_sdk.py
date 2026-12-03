import os
import shutil
import tempfile
import unittest
from pathlib import Path

from cipher1_sdk import Cipher1, Cipher1Error


class SdkTests(unittest.TestCase):
    def test_narf_round_trip_through_sdk(self):
        binary = os.environ.get("CIPHER1_BIN") or shutil.which("cipher1")
        if not binary:
            self.skipTest("cipher1 executable not available")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, encoded, restored = root / "source", root / "encoded", root / "restored"
            source.write_bytes(b"SDK smoke test" * 1000)
            engine = Cipher1(binary=binary)
            engine.transform("encode", source, encoded)
            engine.transform("decode", encoded, restored)
            self.assertEqual(source.read_bytes(), restored.read_bytes())

    def test_rejects_unknown_transform_operation(self):
        with self.assertRaises(ValueError):
            Cipher1().transform("compress", "a", "b")


if __name__ == "__main__":
    unittest.main()
