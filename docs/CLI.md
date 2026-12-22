# CIPHER-1 CLI Developer Preview

The initial `cipher1` command-line interface uses the existing C1NX version-1
frame API from `cipher1-core`. It is a bounded framing and integrity wrapper,
not a compression command. It does not invoke NARF.

## Build

```sh
cargo build --release -p cipher1-cli
```

The executable is produced by Cargo as `cipher1`.

## Commands

```sh
cipher1 --version
cipher1 inspect backup.c1nx
cipher1 encode backup.bin backup.c1nx
cipher1 decode backup.c1nx restored.bin
cipher1 decode backup.c1nx restored.bin --max-output-bytes 16777216
```

- `encode` wraps the input bytes in a C1NX v1 frame.
- `inspect` validates the complete frame and its unkeyed BLAKE3 digest.
- `decode` validates the frame and writes the original payload.
- The default input/output limit is 64 MiB. Decode and inspect limits can be
  lowered or raised with `--max-output-bytes`.
- The source file is never modified.
- Existing destination files are never overwritten.
- Output is written to a temporary file in the destination directory, synced,
  then published using a same-directory hard link. This is an atomic
  create-if-absent operation on filesystems that support hard links. If the
  filesystem does not support hard links, the command fails without falling
  back to a potentially overwriting rename.
- A failed encode/decode does not publish a partial destination.

## Format and security boundaries

C1NX v1 adds a 48-byte header and an unkeyed BLAKE3 digest. The digest detects
accidental corruption but does not authenticate the sender. C1NX v1 does not
compress or encrypt data.

NARF remains a separate experimental reversible transform and is not exposed by
this CLI. C1AE is not part of this command interface and has not received an
independent security audit.

## Current limitations

- The implementation buffers each input and encoded/decoded result in memory.
  The default 64 MiB limit bounds this behavior; this is not streaming I/O.
- Atomic no-overwrite publication depends on same-filesystem hard-link support.
- The CLI is a developer preview, not a stable compatibility promise.
- A simulated interrupted write and a failed no-clobber publication are tested
  for temporary-file cleanup. Process termination and power-loss durability are
  not fault-injected or guaranteed; directory metadata durability also varies
  across platforms.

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
