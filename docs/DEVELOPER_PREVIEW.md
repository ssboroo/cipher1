# CIPHER-1 Developer Preview

Status: experimental developer preview candidate. This document describes the current CLI scope; it is not a production-readiness statement.

## What is included

The `cipher1` CLI currently exposes the C1NX v1 binary frame API:

- `cipher1 --version` prints the package version.
- `cipher1 inspect <file>` validates a C1NX frame and reports its version and payload size.
- `cipher1 encode <input> <output>` wraps a file in a C1NX v1 frame.
- `cipher1 decode <input> <output>` verifies a frame and extracts its payload.
- `--max-output-bytes <n>` can be supplied to `inspect` and `decode`; the default limit is 64 MiB.

The CLI refuses to overwrite an existing destination, reads inputs with a configured bound, and publishes outputs through a same-directory temporary file followed by a no-clobber hard link. The source file is not modified.

## What is not included

- No compression is performed by the C1NX CLI.
- C1NX's BLAKE3 digest is unkeyed: it detects accidental corruption but does not authenticate a sender.
- The CLI does not expose NARF or C1AE in this first preview.
- The default C1NX CLI buffers each input in memory; opt-in experimental streaming is separate.
- No key management, sender identity, replay protection, or network protocol is provided.
- The preview is not a security-certified or production-supported release.

## Build from source

Requirements: Rust 1.85 or newer.

```sh
cargo build --release -p cipher1-cli
```

The binary is created at `target/release/cipher1` (Windows: `target/release/cipher1.exe`).

## Quick start

```sh
cipher1 --version
cipher1 encode ./message.bin ./message.c1nx
cipher1 inspect ./message.c1nx
cipher1 decode ./message.c1nx ./message-restored.bin
```

To use a smaller decode/inspection limit:

```sh
cipher1 inspect ./message.c1nx --max-output-bytes 1048576
cipher1 decode ./message.c1nx ./restored.bin --max-output-bytes 1048576
```

The output file must not already exist. Choose a new destination path for each run.

## Validation before sharing a build

Run:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Also verify the CLI on Linux, Windows, and macOS. CI compilation for a target is not equivalent to runtime validation on that platform.

## Feedback to report

Please include:

- operating system and architecture;
- Rust version (`rustc --version`);
- exact command and exit code;
- whether the input was a regular file, symlink, or special file;
- expected and actual output sizes;
- a minimal reproducible test case (do not attach confidential data).

Report security-sensitive issues privately using the repository's published security contact once one is established. Until then, do not send secrets or production data through this experimental tool.

## Opt-in streaming compression (native developer experiment)

The default CLI retains the original C1NX v1 commands and 64 MiB buffered limit.
Build the experimental, native Zstandard CLI separately:

```sh
cargo build --release -p cipher1-cli --features streaming-zstd
cipher1 --version
cipher1 stream-compress input.bin input.zst
cipher1 stream-decompress input.zst restored.bin --max-output-bytes 1073741824
```

The commands use standard Zstandard frames, **not** the C1NX container. Compression
uses level 3, one codec thread and a reusable 8 MiB transfer buffer; the codec
also allocates working state. The decoder caps the declared window at 128 MiB
and enforces the caller's u64 output limit before writing each buffer. The
default decoded-output limit is 64 MiB; set an explicit larger limit only when
adequate disk space is available. Source and existing destinations are preserved.
A decode error, truncation, or limit violation discards the temporary output;
hard-link publication fails safely if the filesystem lacks support. An abrupt
process kill can leave a temporary file that must be removed manually.

The encoder adds a Zstandard frame checksum; the decoder verifies checksums
when present. Neither a checksum nor C1NX's BLAKE3 digest authenticates a sender.
The CLI reports the linked libzstd version and fails closed below 1.6.0. This is
a minimum version gate, not a provenance or security audit. Keep the feature
opt-in and do not distribute a streaming build until the exact dependency graph,
license and runtime tests are independently reviewed.

Sequential compression/extraction only: no adaptive container, parallel
extraction, archive paths, NARF preprocessing or verified 1 TB claim.
