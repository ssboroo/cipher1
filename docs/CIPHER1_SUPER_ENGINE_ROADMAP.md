# CIPHER-1 Super Compression Engine — Research and Delivery Roadmap

Last updated: 2026-12-09

## North-star objective

Build a world-class, cross-platform, high-throughput lossless compression and decompression system with a genuinely original research contribution. The long-term ambition is to establish a defensible world-first result in a precisely defined category. "World first", "fastest", "best ratio", and "universal" are hypotheses to test, not current product claims.

CIPHER-1 must not become a thin wrapper around LZ4, Zstandard, or Brotli. Established codecs are mandatory baselines and optional execution backends. The project's own research contribution must be specified, independently implemented, reproducibly measured, and compared against prior art.

## Preserve the original CIPHER-1 program

The super-engine direction extends—not replaces—the original program:

1. **NARF / NEXUS mathematical research:** reversible finite-ring residual transforms, adaptive coefficient selection, run/literal coding, formal invertibility, blockwise and streaming extensions, and prior-art review.
2. **C1NX framing:** versioned envelope, bounded parsing, integrity, explicit metadata, and backward compatibility.
3. **Compression layer:** NARF plus external codecs behind explicit backend contracts; compression remains separate from framing, integrity, FEC, and cryptography.
4. **C1AE / security boundary:** continue using established AEAD primitives; no experimental compression transform is encryption. C1AE remains unaudited and is not promoted as production security.
5. **Developer tooling:** Rust core, safe CLI, Python SDK, reproducible benchmarks, fuzzing, test vectors, release artifacts and checksums.
6. **Cross-platform reach:** Windows, Linux, macOS, Android, iOS, ARM64, x86_64, and WebAssembly/WASI, with runtime support claims only after actual execution tests.
7. **Consumer delivery:** desktop GUI and other frontends only after the core format and APIs stabilize.

## Proposed high-level architecture

```text
Input bytes / stream
       |
       v
Bounded reader + workload profiler
       |
       v
Adaptive segment planner
       |
       +--> identity / already-compressed bypass
       +--> NARF research transform candidates
       +--> LZ4 / Zstandard / Brotli baselines
       +--> future CIPHER-1 native codec candidates
       |
       v
Block scheduler + bounded worker pool
       |
       v
Entropy / token coding and block framing
       |
       v
C1NX versioned container + integrity metadata
       |
       v
Output stream / file / network
```

Decoding validates framing and resource limits first, dispatches by explicit block codec/version, reconstructs blocks in bounded parallel work, verifies integrity, and writes in deterministic order. Encryption and error-correction remain optional, separately specified layers.

## Research tracks

### Track A — NARF evolution

The current NARF v3 is an experimental reversible second-order recurrence transform over Z/256Z with a 64-pair coefficient search, a run/literal coder, deterministic tie-breaking, and raw fallback. The fixed-coefficient transform is bijective, but that alone does not establish a compression advantage or novelty.

Research next:
- block-local and segment-local coefficient selection;
- low-overhead change-point detection and boundary cost;
- higher-order and vector-valued predictor families only when a proof and cost model exist;
- exact token-cost estimation and candidate pruning;
- SIMD-friendly residual generation and scoring;
- incremental/streaming transforms with bounded state;
- deterministic output across architectures;
- held-out corpus evaluation and systematic literature/patent review.

Do not force NARF onto data where it expands or loses on end-to-end cost.

### Track B — Adaptive codec planner

The first implementation measures codec throughput and encoded ratio on caller-supplied calibration data. This is a starting point, not a mature adaptive classifier.

Evolve it toward:
- per-workload profiles instead of one global codec winner;
- low-cost block sampling and feature extraction;
- explicit probe overhead accounting;
- prediction confidence and safe fallback;
- per-block codec selection and complete framing cost;
- online calibration with bounded history and no unbounded state;
- policies for speed, balanced throughput/ratio, and density;
- stable deterministic metadata for reproducibility.

The planner must not spend more time probing than it saves. Measure planner overhead as part of end-to-end results.

### Track C — Parallel streaming runtime

- Fixed or adaptive block sizes selected from measured workloads.
- Bounded queues and backpressure.
- Bounded worker count and memory budget.
- Parallel independent block encode/decode with ordered output.
- Avoid nested oversubscription and benchmark scaling from one thread to all cores.
- Streaming input/output without buffering entire files.
- Cancellation, I/O errors, short reads/writes, and partial-output recovery tests.

### Track D — Hardware acceleration

- Keep a portable safe-Rust baseline.
- Add runtime-dispatched AVX2/AVX-512, ARM NEON/SVE, and WebAssembly SIMD paths only after scalar-vs-vector equivalence tests.
- Do not assume wider SIMD is always faster; test frequency, memory bandwidth, alignment, and CPU generations.
- Keep architecture-specific code behind narrow modules and retain a tested fallback.
- Evaluate GPU/FPGA/NPU paths only for workloads where transfer and launch overheads are justified.

### Track E — New native coding engine

Potential research candidates include specialized tokenization, integer/delta transforms, table-driven entropy coding, multi-stream entropy pipelines, and workload-specific prediction. Each candidate must state:
- the exact input class and hypothesis;
- mathematical assumptions and inverse;
- worst-case expansion and memory bounds;
- serial dependencies and parallelization strategy;
- implementation complexity and platform coverage;
- prior art and license review;
- ablation tests showing which component contributes the gain.

No custom entropy coder or transform enters the default path solely because it is novel.

## Benchmark and proof protocol

### Required baselines

Identity/raw, pair-RLE, NARF v3, LZ4, Zstandard at declared levels, Brotli at declared qualities, and any relevant domain-specific baselines. Compare complete encoded representations including all headers and metadata.

### Required datasets

Use checksum-pinned, license-reviewed versions of Canterbury, Silesia, Calgary, and additional representative text, source, JSON, CSV, executable, image, audio, video, scientific, already-compressed, encrypted, and random data. Separate public tuning corpora from held-out validation corpora. Never tune on the held-out set.

### Required metrics

- complete encoded bytes and aggregate compression ratio;
- encode and decode throughput separately;
- p50/p95/p99 latency with enough repetitions for meaningful tails;
- CPU cycles per byte and utilization where available;
- peak resident memory and allocation behavior;
- small-file overhead and many-file throughput;
- streaming throughput and bounded-memory behavior;
- multicore scaling and energy per GiB where hardware allows;
- planner/probe overhead;
- exact round-trip and corruption detection.

### Reproducibility gates

Record raw samples, dataset manifests and provenance, CPU model/microarchitecture, OS/kernel, compiler, flags, dependency lockfile, codec settings, thread count, memory limits, warmups, repetitions, and commit SHA. Use at least five independent process runs on comparable documented hardware for public performance claims. Publish negative results and confidence intervals. Independent replication is required before superiority claims.

## Platform and quality gates

- Rust 1.85 MSRV remains the current compatibility baseline unless changed in a separate reviewed decision.
- Linux, Windows, and macOS CI must pass.
- Cross-target compilation is not runtime support evidence.
- ARM64 and WASM require actual runtime conformance and benchmark runs before support claims.
- Run formatting, Clippy, unit/property tests, fuzzing, Miri where applicable, dependency and license audits, and reproducible release checks.
- Golden vectors must cover every supported container and codec version.
- Decoder output limits, overflow checks, malformed frames, and allocation failure must be tested.

## Staged delivery

### Stage 0 — Foundation (current)
- Preserve NARF/NEXUS and existing C1NX/C1AE boundaries.
- Introduce the codec backend API and measured calibration.
- Integrate NARF, LZ4, and optional Zstandard as measured backends.
- Keep PR #19 open until cross-platform CI and fuzzing finish.

### Stage 1 — Real evidence
- Repair public-corpus acquisition with verified provenance and checksums.
- Add compression-engine-specific benchmark outputs.
- Run independent public corpus repetitions on x86_64 and ARM64.
- Publish baseline comparison without superiority claims.

### Stage 2 — Adaptive blocks
- Implement low-overhead block profiling and per-block planner.
- Compare fixed selection against adaptive selection and account for probe cost.
- Define a versioned experimental block frame with corruption and size-limit tests.

### Stage 3 — Parallel streaming
- Add bounded worker pool, streaming I/O, backpressure, and memory budgets.
- Benchmark one-thread and multicore encode/decode, with deterministic output.

### Stage 4 — Native research breakthrough
- Advance NARF and native entropy-coding research.
- Require formal specification, prior-art review, ablation evidence, independent decoder, and held-out corpus gains.
- Promote only validated candidates to default.

### Stage 5 — Universal delivery
- Complete platform runtime matrix, Python SDK, CLI, release artifacts and checksums.
- Stabilize format and API, then build desktop GUI and wider integrations.

## Claim policy

Until the evidence gates are satisfied, describe CIPHER-1 as an experimental research engine. Do not claim the world's first, fastest, best compression ratio, universal superiority, encryption, quantum resistance, standards compliance, or production readiness. A defensible claim must specify the category, dataset, hardware, settings, comparison set, independent replication, and limitations.

## Prior-art watchlist

This research direction overlaps active work in learned universal lossless compression, adaptive segment selection, and parallel inference. Review at minimum:
- [Survey and benchmark evaluation for neural-network-based lossless universal compressors](https://doi.org/10.1007/s11704-024-40300-5) (published 2025).
- [Adaptive lossless segmented compression integrating temporal dependencies and data features](https://doi.org/10.19678/j.issn.1000-3428.0069787) (2026).
- [Learned lossless image compression with interleaved parallel inference](https://doi.org/10.1145/3770855.3817757) (KDD 2026).
- [SEP: A general lossless compression framework with semantics enhancement and multi-stream pipelines](https://doi.org/10.24963/ijcai.2025/370) (IJCAI 2025).

This list is a starting point, not a complete literature or patent search.
