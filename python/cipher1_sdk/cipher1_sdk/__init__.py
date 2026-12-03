"""Thin Python wrapper for the CIPHER-1 Developer Preview CLI."""

from __future__ import annotations

import os
import subprocess
from pathlib import Path
from typing import Optional, Union

PathLike = Union[str, os.PathLike[str]]


class Cipher1Error(RuntimeError):
    """Raised when the CIPHER-1 executable returns a non-zero status."""


class Cipher1:
    """Invoke a CIPHER-1 CLI executable without using a shell."""

    def __init__(self, binary: str = "cipher1", timeout: Optional[float] = None):
        self.binary = binary
        self.timeout = timeout

    def _run(self, *args: str) -> str:
        try:
            result = subprocess.run(
                [self.binary, *args],
                check=False,
                capture_output=True,
                text=True,
                timeout=self.timeout,
            )
        except (OSError, subprocess.TimeoutExpired) as exc:
            raise Cipher1Error(f"could not execute CIPHER-1: {exc}") from exc
        if result.returncode != 0:
            detail = result.stderr.strip() or f"exit status {result.returncode}"
            raise Cipher1Error(detail)
        return result.stdout.strip()

    def version(self) -> str:
        return self._run("--version")

    def inspect_frame(self, source: PathLike, max_output_bytes: int = 64 * 1024 * 1024) -> str:
        return self._run("inspect", str(Path(source)), "--max-output-bytes", str(max_output_bytes))

    def encode_frame(self, source: PathLike, destination: PathLike) -> str:
        return self._run("encode", str(Path(source)), str(Path(destination)))

    def decode_frame(
        self,
        source: PathLike,
        destination: PathLike,
        max_output_bytes: int = 64 * 1024 * 1024,
    ) -> str:
        return self._run(
            "decode", str(Path(source)), str(Path(destination)),
            "--max-output-bytes", str(max_output_bytes),
        )

    def transform(self, operation: str, source: PathLike, destination: PathLike,
                  max_output_bytes: int = 64 * 1024 * 1024) -> str:
        if operation == "encode":
            return self._run("transform", "encode", str(Path(source)), str(Path(destination)))
        if operation == "decode":
            return self._run(
                "transform", "decode", str(Path(source)), str(Path(destination)),
                "--max-output-bytes", str(max_output_bytes),
            )
        raise ValueError("operation must be 'encode' or 'decode'")


__all__ = ["Cipher1", "Cipher1Error"]
