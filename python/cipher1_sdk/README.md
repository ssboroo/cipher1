# CIPHER-1 Python SDK (Developer Preview)

This package is a thin, dependency-free wrapper around the `cipher1` executable. It does not reimplement the binary formats in Python.

## Install

Build the CLI from the repository root, then install this package:

```sh
cargo build --release -p cipher1-cli
python -m pip install ./python/cipher1_sdk
```

Ensure `cipher1` is on PATH, or pass its path to `Cipher1(binary=...)`.

## Example

```python
from cipher1_sdk import Cipher1

engine = Cipher1()
engine.encode_frame("input.bin", "input.c1nx")
engine.decode_frame("input.c1nx", "restored.bin")
engine.transform("encode", "input.bin", "input.narf")
engine.transform("decode", "input.narf", "restored.bin")
```

The SDK uses argument arrays (never a shell), propagates process errors, and leaves destination overwrite policy to the CLI (existing destinations are rejected).

## Scope and safety

- C1NX framing and NARF/NEXUS v3 lossless preprocessing only.
- NARF is not encryption or authentication and is not guaranteed to reduce every input.
- The CLI buffers files in memory and currently applies a 64 MiB default limit.
- This is experimental software, not a production-supported or security-certified product.
