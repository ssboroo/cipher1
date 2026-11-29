# CIPHER-1 Technology Radar

**Assessment date:** 2026-11-29  
**Repository baseline:** `main` at `d07d4523c1bccdd56b299140535e502ff146f025`  
**Product direction:** one MIT OR Apache-2.0 open-source engine for developers and everyday users  
**Priority:** correctness, safe usability, measured end-to-end performance, portability

This radar records facts verified from official release announcements, upstream repositories, and primary security advisories on the assessment date. It is an evaluation snapshot, not a dependency lockfile or a guarantee that every listed version is compatible with CIPHER-1. Do not update a dependency merely because a newer tag exists.

## Technology decisions at a glance

| Area | Latest verified release or status | Upstream license and platform notes | CIPHER-1 decision |
|---|---|---|---|
| Rust toolchain | Rust **1.100.1 stable**, released 2026-11-27. | Rust toolchain; supported host/target matrix is maintained by the Rust project. | Use stable Rust for product code. Keep the declared library MSRV at 1.85 until a separate compatibility review, CI matrix update, and release decision justify changing it. Test current stable in addition to MSRV. |
| LZ4 | **v1.11.0**, released 2026-11-04. | The upstream `liblz4` library is BSD-2-Clause; the upstream CLI is GPL-2.0-or-later. C library builds are available for common Linux, Windows, and macOS toolchains. | Strong low-latency candidate. Evaluate the library API only; do not accidentally bundle the GPL CLI. Verify the Rust binding's exact version, feature flags, and transitive licenses. |
| Zstandard | **v1.6.0**, released 2026-11-23. | Upstream offers BSD OR GPL-2.0 licensing; select and preserve the BSD terms when redistributing the library. Upstream documents C/C++ builds across common desktop/server platforms. | Strong general-purpose candidate, but pin only after the chosen Rust binding is confirmed to use a patched upstream library. v1.6.0 fixes CVE-2026-124851; versions 1.5.1–1.5.7 are affected by that decoder information-disclosure issue. |
| Brotli | **v1.2.1**, released 2026-10-21. | MIT. Upstream source supports common native build environments; bindings may have different platform and build requirements. | Keep optional for workloads where its ratio is useful. CVE-2026-111497 affects upstream versions 1.0.3–1.2.0 on all platforms; use a fixed release (1.0.10, 1.1.1, or 1.2.1) or a verified vendor backport before decoding untrusted streams. |
| SIMD and runtime dispatch | Stable Rust `std::arch` architecture intrinsics are available; portable `std::simd` remains nightly-only. Google Highway latest visible release tag: **1.2.0**. | Highway is C++, dual-licensed Apache-2.0 OR BSD-3-Clause, and documents x86, Arm, RISC-V, and WebAssembly targets. C++ build and FFI boundaries add complexity. | Profile first. Prefer scalar reference code plus stable Rust architecture intrinsics and safe runtime feature detection for a proven hotspot. Do not use nightly portable SIMD in the stable engine. Keep Highway as an experimental comparison only. |
| CPU targets | AVX2/AVX-512-family, Arm NEON/SVE/SVE2, RISC-V Vector, and WebAssembly SIMD are relevant targets. | Availability depends on CPU, OS, compiler, and runtime. WebAssembly SIMD is a compile-time module feature; it is not equivalent to native per-function CPU dispatch. | Ship a portable scalar path. Add architecture-specific paths only behind tested feature detection or target-specific builds. Test unsupported-CPU fallback and avoid raising the baseline ISA accidentally. |
| Browser WebAssembly | Rust `wasm32-unknown-unknown` is a Tier 2 target. The Rust target documentation notes that filesystem operations fail and thread spawning panics on this target. | Browser integration normally uses a JavaScript boundary such as wasm-bindgen. WebAssembly SIMD requires a compatible browser engine and an appropriately built module. | Defer until the engine API has bounded-memory and streaming semantics. Use explicit browser file handles and cancellation; provide a scalar-compatible build and test browser memory limits. Do not treat a successful wasm compile as browser runtime validation. |
| WASI and sandboxed execution | WASI **0.3.2**, released 2026-10-13; wasi-sdk **34.0**, released 2026-08-25; Wasmtime **v50.0.0** is the latest release shown by the upstream release page checked. | WASI 0.3 uses Component Model async primitives. wasi-sdk is a C/C++ toolchain, not a Rust dependency. Wasmtime release notes include security and correctness fixes; keep runtimes patched. | Not needed for the first CLI. Revisit WASI for a future sandbox/plugin boundary, separately from browser WASM. Choose a runtime only after threat-modeling filesystem, fuel, memory, and host-call permissions. |
| Desktop shell | Tauri **v2.12.7**, released 2026-11-18. | MIT OR Apache-2.0. Tauri v2 uses the system webview: WebView2 on Windows, WKWebView on macOS, and WebKitGTK 4.1 on Linux. Upstream lists Windows 10+, macOS 10.15+, and Linux with the required WebKitGTK runtime. | Preferred candidate for a later desktop beta, not a current dependency. Build and runtime-test on each target OS; system webview versions and Linux packaging are operational dependencies. |
| Fuzzing | cargo-fuzz **0.13.2**, released 2026-06-09; libFuzzer remains the underlying engine. | MIT OR Apache-2.0. The upstream project requires nightly Rust and LLVM sanitizer support; documented support is x86-64/AArch64 on Unix-like systems, not Windows. | Keep fuzzing separate from stable product builds. Retain deterministic regression seeds and run supported fuzz jobs in CI. Do not imply Windows fuzz coverage from Windows unit-test coverage. |
| Undefined-behavior testing | Miri is available as a Rust nightly component. Rust sanitizers use unstable `-Zsanitizer` flags. | Miri is an interpreter and does not model most native FFI or OS APIs; sanitizer support varies by sanitizer and target. | Use as supplemental targeted checks for pure-Rust unsafe code and supported targets. Neither replaces native runtime tests, fuzzing, or review. |
| Dependency policy and audit | cargo-audit **0.22.2** is the latest release verified on the RustSec release page; cargo-deny **0.20.2** is the latest release verified on its upstream page. | Both projects are MIT OR Apache-2.0. They inspect advisory and dependency/license policy; results depend on fresh advisory data and accurate configuration. | Keep audit and license checks in CI. Review ignored advisories and allowed licenses explicitly; never convert a warning into an undocumented blanket allow. |
| SBOM | Syft **v1.57.1**, released 2026-11-09. | Apache-2.0; generates SBOMs across multiple package ecosystems and filesystem/archive targets. | Generate a release SBOM from the exact release inputs. Verify that the selected output format includes Rust/Cargo dependencies and retain the tool version and raw output. |
| Release packaging | cargo-dist **0.33.0**, released 2026-09-10. | MIT OR Apache-2.0. Upstream release artifacts cover common Linux, macOS, and Windows architectures; signing support varies by platform and provider. | Evaluate after the CLI is stable. Do not equate generated checksums or attestations with reproducible builds. Verify each artifact on its target OS. |
| Artifact signing and verification | cosign **v3.1.3**, released 2026-08-06. | Apache-2.0. Supports signing and verification workflows; the upstream release fixed a verification bypass involving an unexpected public key in a legacy bundle. | Evaluate keyless or managed-key signing with a documented identity and trust policy. Pin the verifier version and test verification from a clean machine before claiming signed releases. |

## Security-sensitive upstream changes

Two codec advisories materially affect the future engine's decoder choices:

- **Zstandard CVE-2026-124851:** upstream v1.6.0 is the fixed release for the issue affecting v1.5.1–v1.5.7. The upstream v1.6.0 release notes describe the streaming-decompression memory disclosure and additional decoder/encoder fixes. Do not vendor or statically link an affected library version.
- **Brotli CVE-2026-111497:** NVD records affected Google Brotli versions 1.0.3 through 1.2.0 and lists 1.0.10, 1.1.1, and 1.2.1 as fixed versions. The issue is a decoder buffer overflow; treat all untrusted compressed input as security-sensitive.

These advisories are not a substitute for auditing the exact crate binding, bundled C sources, system-library resolution, or vendor backports used by a particular build.

## Adoption policy

1. **No version-only upgrades.** Check upstream release notes, tags, changelog, maintenance activity, security advisories, and the exact binding used by the project.
2. **License before integration.** Record SPDX identifiers for the direct package and relevant transitive packages. Preserve third-party notices. CIPHER-1's MIT OR Apache-2.0 license does not relicense dependencies, corpora, or assets.
3. **Correctness before speed.** Every optimized path must match a scalar/reference implementation byte-for-byte and pass shared conformance, malformed-input, and boundary tests.
4. **Measure the whole representation.** Include frame headers, codec identifiers, lengths, checksums, transform overhead, planner time, allocations, and output verification.
5. **Portable by default.** A scalar fallback remains available. Native SIMD dispatch must be safe on CPUs without the optional instruction set. WebAssembly SIMD needs a separately validated compatibility strategy.
6. **Do not conflate targets.** Compile checks are not runtime tests. WASI is not browser WebAssembly. A Tauri build on one host is not evidence of support on every desktop OS.
7. **Keep experimental tools out of product dependencies.** Fuzzers, Miri, sanitizers, SBOM generators, and release tools belong in development or release workflows unless a specific product need is proven.
8. **Record negative results.** If an integration increases binary size, build time, memory use, latency, or licensing complexity without a measured benefit, reject or defer it.

## Immediate CIPHER-1 sequence

1. Complete the documentation review and keep the exact license state aligned with `main`: MIT OR Apache-2.0 is now present on the default branch; third-party materials remain separately licensed.
2. Resolve the NARF v3 compatibility policy before freezing or advertising that format. Keep the active NARF canonical-tokenization PR unmerged until its compatibility contract is explicit.
3. Implement the safe CLI using existing stable library APIs; do not add codec dependencies before the API and file-safety tests exist.
4. For codec integration, test identity, RLE, LZ4, Zstandard, and Brotli on the same checksum-verified corpus, with full frame overhead and patched decoder versions.
5. Profile planner overhead and the NARF candidate search before introducing SIMD, parallelism, or C++ FFI.
6. Add desktop and browser builds only after stable API, bounded streaming, cancellation, and platform runtime tests.

## Sources checked on 2026-11-29

All links below point to official release announcements, upstream repositories, upstream documentation, or primary security advisories.

### Rust and SIMD
- Rust 1.100.1 announcement (2026-11-27): https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/
- Rust release announcements: https://blog.rust-lang.org/releases/
- Rust portable SIMD status (nightly-only): https://doc.rust-lang.org/stable/std/simd/
- Rust WebAssembly target notes: https://doc.rust-lang.org/beta/rustc/platform-support/wasm32-unknown-unknown.html
- Rust WebAssembly SIMD intrinsics: https://doc.rust-lang.org/core/arch/wasm32/
- Google Highway releases: https://github.com/google/highway/releases
- Google Highway targets and design: https://github.com/google/highway
- Google Highway license: https://github.com/google/highway/blob/master/LICENSE

### Compression
- LZ4 v1.11.0 release: https://github.com/lz4/lz4/releases/tag/v1.11.0
- LZ4 library and license distinction: https://github.com/lz4/lz4
- Zstandard v1.6.0 release and CVE-2026-124851 notes: https://github.com/meta/zstd/releases/tag/v1.6.0
- Zstandard upstream license: https://github.com/meta/zstd/blob/dev/LICENSE
- Zstandard CVE-2026-124851: https://www.cve.org/CVERecord?id=CVE-2026-124851
- Brotli v1.2.1 release: https://github.com/google/brotli/releases/tag/v1.2.1
- Brotli upstream license: https://github.com/google/brotli/blob/master/LICENSE
- Brotli CVE-2026-111497 (NVD): https://nvd.nist.gov/vuln/detail/CVE-2026-111497

### WebAssembly and desktop
- WASI v0.3.2 release: https://github.com/WebAssembly/WASI/releases/tag/v0.3.2
- WASI Component Model roadmap: https://github.com/bytecodealliance/wasi.dev/blob/main/docs/roadmap.md
- wasi-sdk 34.0 release: https://github.com/WebAssembly/wasi-sdk/releases/tag/wasi-sdk-34.0
- Wasmtime releases: https://github.com/bytecodealliance/wasmtime/releases
- Tauri v2.12.7 release: https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.12.7
- Tauri platform and architecture documentation: https://github.com/tauri-apps/tauri
- Tauri license metadata: https://github.com/tauri-apps/tauri/blob/dev/LICENSE.spdx

### Testing and release tooling
- cargo-fuzz 0.13.2 release: https://github.com/rust-fuzz/cargo-fuzz/releases/tag/0.13.2
- cargo-fuzz requirements and license: https://github.com/rust-fuzz/cargo-fuzz
- Miri usage and limitations: https://github.com/rust-lang/miri
- Rust sanitizer status: https://doc.rust-lang.org/stable/unstable-book/compiler-flags/sanitizer.html
- cargo-audit releases: https://github.com/rustsec/rustsec/releases
- cargo-audit license and usage: https://github.com/rustsec/rustsec
- cargo-deny 0.20.2 release: https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.20.2
- cargo-deny license and policy features: https://github.com/EmbarkStudios/cargo-deny
- Syft v1.57.1 release: https://github.com/anchore/syft/releases/tag/v1.57.1
- Syft license and supported SBOM inputs: https://github.com/anchore/syft
- cargo-dist 0.33.0 release: https://github.com/axodotdev/cargo-dist/releases/tag/v0.33.0
- cargo-dist upstream repository: https://github.com/axodotdev/cargo-dist
- cosign v3.1.3 release: https://github.com/sigstore/cosign/releases/tag/v3.1.3
- cosign license: https://github.com/sigstore/cosign/blob/main/LICENSE

## Recheck trigger

Re-run this review before changing codec, SIMD, runtime, desktop, fuzzing, or release dependencies; after a relevant security advisory; and at least once per monthly roadmap review. Store exact dependency versions in Cargo.lock and release metadata rather than relying on moving `latest` labels.
