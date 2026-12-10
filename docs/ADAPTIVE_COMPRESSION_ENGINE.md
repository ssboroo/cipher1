# CIPHER-1 Adaptive Compression Engine

## Objective

Build a lossless, portable compression engine that optimizes real encode/decode performance rather than claiming one codec is universally fastest. The engine separates codec implementations from the planner and bases automatic selection on measurements collected on the current machine using a caller-provided representative sample.

## Current implementation boundary

The first engine crate provides:

- A small backend interface for identity and optional codecs.
- The existing NARF v3 transform as a measured backend, preserving the original mathematical research track.
- A portable LZ4 backend behind the default `lz4` feature.
- An optional Zstandard backend behind the `zstd` feature.
- Separate encode and decode calibration, encoded-size ratio reporting, and three selection goals: speed, balanced, and density.
- Output-size limits checked before decompression allocation where the frame exposes its declared size.
- A lossless round-trip contract and tests for selection and malformed/oversized input.

This crate is a codec execution layer, not a new compression format. The in-memory `EncodedBlock` is not yet a stable C1NX on-disk format. NARF remains an experimental reversible transform and is now available as one measured backend; it is never forced and is not treated as encryption.

## Planner policy

- **Speed:** maximize the slower of measured encode and decode throughput.
- **Balanced:** maximize that throughput divided by the measured encoded-size ratio.
- **Density:** minimize measured encoded-size ratio, using throughput as a tie-breaker.
- If a codec expands the input, the engine stores identity bytes instead.
- Without calibration, the portable LZ4 backend is the initial default when compiled in; otherwise identity is used.
- Measurements are advisory for the sample and machine used. Workload-specific planning and repeated calibration remain necessary before broad claims.

The original project vision and complete research, platform, security, and delivery gates are preserved in [CIPHER-1 Super Compression Engine Roadmap](CIPHER1_SUPER_ENGINE_ROADMAP.md).

## Performance roadmap

1. Validate correctness and CI across Linux, Windows, macOS, and supported ARM/WASM compile targets.
2. Add benchmark fixtures spanning tiny/medium/large blocks, incompressible bytes, text, executable-like data, and mixed files.
3. Measure throughput, compression ratio, allocation count/peak memory, latency distributions, and end-to-end I/O separately.
4. Add bounded block-parallel encode/decode with explicit memory and worker limits.
5. Add runtime CPU feature dispatch only after portable baselines and architecture-specific benchmarks demonstrate a win.
6. Add more codecs behind feature flags and license/supply-chain review; never make optional backends mandatory for every target.
7. Define a versioned framed streaming format only after compatibility, corruption handling, and conformance tests are specified.

## Cross-platform policy

The default backend is safe Rust and does not require architecture-specific intrinsics. SIMD and native libraries must be optional, feature-detected, and retain a portable fallback. Compile checks are not runtime validation; Windows, Linux, macOS, ARM64, and WASM require actual runtime testing before support claims.

## Security and correctness

- All codec paths are lossless and must pass byte-for-byte round-trip tests.
- Decoders must enforce caller-supplied output bounds before allocation where possible.
- Malformed frames, truncated data, oversized declarations, and integer boundaries require tests and fuzzing.
- Compression is not encryption. CIPHER-1's unkeyed digest does not authenticate senders.
- No speed, ratio, novelty, or production-readiness claim is made without reproducible public-corpus measurements and independent review.

## Benchmark acceptance gates

A performance change is accepted only when raw results include compiler/toolchain, CPU, OS, target features, codec settings, input sizes, sample counts, warmups, encode/decode distributions, complete frame overhead, and memory behavior. Use at least three independent runs on comparable hardware for public claims. Report regressions and negative results.
