# Large-file streaming design

## Scope

The streaming API is designed for sequential lossless compression and extraction of files up to 1 TB and beyond, subject to the host filesystem, available disk space, and a 64-bit process. It does not allocate a Vec containing the complete source or decoded file.

The first production candidate is a checksummed Zstandard stream. The Rust API lives in cipher1_compression::streaming:

- compress_zstd(reader, writer, level, workers)
- decompress_zstd(reader, writer, max_output_bytes)

Zstandard streaming is an explicit opt-in feature; the default build remains on the existing LZ4 backend. Enable zstd-mt only after verifying the exact linked libzstd build is patched for current upstream security advisories. Set workers to zero for single-threaded operation or provide a worker count after measuring the target machine. Worker memory and throughput depend on the libzstd version, level, job size, CPU, and storage device.

## Memory and throughput model

- The I/O pump uses one reusable 8 MiB buffer.
- The codec maintains bounded internal state; Zstandard's internal buffering and worker queues add to the process memory footprint.
- Memory does not grow with the total file length. It can grow with the configured worker count and codec parameters.
- Compression and decompression are streaming and sequential. The first implementation is not a seekable archive and does not support parallel random extraction.
- Use buffered file handles and fast local NVMe storage for throughput testing. Do not assume CPU codec speed is the end-to-end file speed; disk, filesystem, antivirus scanning, and thermal limits matter.

## Dependency security gate

The repository currently declares the Rust zstd 0.13 binding. The upstream Zstandard 1.6.0 release fixes CVE-2026-124851; do not ship this optional streaming path for untrusted input until the actual linked libzstd is verified as 1.6.0 or a vendor build with the corresponding security fix. Rust crate version alone is not evidence of the bundled C library version. Keep Zstandard opt-in until this verification and dependency update are complete.

## Safety contract

- Decompression enforces a caller-provided u64 output limit before writing each decoded buffer.
- Zstandard frame checksums are enabled during compression and validated during extraction.
- Errors can leave a prefix in the caller's output writer. File applications MUST write to a new temporary file, flush and sync it, and atomically rename it only after the complete operation succeeds.
- Never overwrite the source file. Refuse an existing destination unless the user explicitly authorizes replacement.
- A failed decode or output-limit violation must cause the temporary output to be deleted.
- A frame checksum detects accidental corruption; it is not encryption, sender authentication, or a digital signature.

## 1 TB acceptance plan

Before advertising 1 TB support as verified, run the following on 64-bit Windows, Linux, and macOS with adequate free disk space:

1. Generate deterministic 1 TB test data in streaming fashion (do not create it in RAM).
2. Compress and extract on a separate destination volume where possible.
3. Verify exact byte count and SHA-256 of source and extracted output.
4. Record wall-clock throughput, CPU utilization, peak resident memory, compressed size, worker count, codec level, filesystem, and storage model.
5. Repeat with incompressible, highly repetitive, mixed binary, and real-world file samples.
6. Test cancellation, disk-full, permission failure, truncated input, checksum mismatch, and interrupted process recovery.
7. Confirm peak memory remains bounded as file size increases from 1 GiB to 10 GiB and then to the largest test size.

A unit test over small in-memory buffers validates round-trip behavior only; it does not prove 1 TB throughput, memory ceilings, or platform support.

## Current limitations

- The initial streaming implementation uses one Zstandard frame. It is sequential and not seekable.
- The multithreaded option is a codec worker setting, not a custom multi-file scheduler.
- The current function returns accurate byte counters but does not provide progress callbacks or cancellation tokens.
- Atomic temporary-file management belongs in the file/CLI layer and must be implemented before a consumer-facing release.
- NARF is not applied to arbitrary 1 TB streams yet. It must be redesigned as a bounded streaming transform and benchmarked before being inserted into this path.
- LZ4 frame streaming, chunked seekable containers, per-file metadata, resumability, and independent parallel decode are follow-up work.

## Benchmark policy

Do not publish a speed claim from a synthetic microbenchmark alone. Compare uncompressed copy, LZ4, Zstandard single-threaded, and Zstandard multithreaded using the same files and storage path. Include checksum verification and full file I/O in end-to-end timing. Store raw results and hardware/software metadata with every report.
