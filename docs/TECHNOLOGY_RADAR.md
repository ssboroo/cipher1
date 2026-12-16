# CIPHER-1 Technology Radar

**Assessment date:** 2026-12-16  
**Repository baseline:** `main` at `1d4fc5a3a69df280607599d4c3ac23d41759869a` (rechecked 2026-12-12)  
**Product direction:** one MIT OR Apache-2.0 open-source engine for developers and everyday users  
**Priority:** correctness, safe usability, measured end-to-end performance, portability

This radar records facts verified from official release announcements, upstream repositories, and primary security advisories on the assessment date. It is an evaluation snapshot, not a dependency lockfile or a guarantee that every listed version is compatible with CIPHER-1. Do not update a dependency merely because a newer tag exists.

## Technology decisions at a glance

| Area | Latest verified release or status | Upstream license and platform notes | CIPHER-1 decision |
|---|---|---|---|
| Rust toolchain | Rust **1.100.1 stable**, released 2026-11-27. | Rust toolchain; supported host/target matrix is maintained by the Rust project. | Use stable Rust for product code. Keep the declared library MSRV at 1.85 until a separate compatibility review, CI matrix update, and release decision justify changing it. Test current stable in addition to MSRV. |
| LZ4 | **v1.10.0** is the latest release tag visible in the official upstream release listing checked 2026-12-12. | The upstream `liblz4` library is BSD-2-Clause; the upstream CLI is GPL-2.0-or-later. C library builds are available for common Linux, Windows, and macOS toolchains. | Strong low-latency candidate. Use the library API only. The earlier v1.11.1 entry could not be verified and is withdrawn. Before adoption, inspect the exact source tag, security advisories, Rust binding and transitive licenses; do not infer a security fix from an unverified version string. |
| Zstandard | **v1.6.0**, released 2026-11-23. | Upstream offers BSD OR GPL-2.0 licensing; select and preserve the BSD terms when redistributing the library. Upstream documents C/C++ builds across common desktop/server platforms. | Strong general-purpose candidate, but pin only after the chosen Rust binding is confirmed to use a patched upstream library. v1.6.0 fixes CVE-2026-124851; versions 1.5.1–1.5.7 are affected by that decoder information-disclosure issue. |
| Brotli | **v1.2.1**, released 2026-10-21. | MIT. Upstream source supports common native build environments; bindings may have different platform and build requirements. | Keep optional for workloads where its ratio is useful. CVE-2026-111497 affects upstream versions 1.0.3–1.2.0 on all platforms; use a fixed release (1.0.10, 1.1.1, or 1.2.1) or a verified vendor backport before decoding untrusted streams. |
| SIMD and runtime dispatch | Stable Rust `std::arch` architecture intrinsics are available; portable `std::simd` remains nightly-only. Google Highway latest release tag: **1.4.0**, released 2026-04-23. | Highway is C++, primarily dual-licensed Apache-2.0 OR BSD-3-Clause; `hwy/contrib/random/random-inl.h` is CC0-1.0. Release 1.4.0 adds or improves RVV, LSX/LASX, and SVE dispatch. C++ build and FFI boundaries add complexity. | Profile first. Prefer scalar reference code plus stable Rust architecture intrinsics and safe runtime feature detection for a proven hotspot. Do not use nightly portable SIMD in the stable engine. Keep Highway as an experimental comparison only. |
| CPU targets | AVX2/AVX-512-family, Arm NEON/SVE/SVE2, RISC-V Vector, and WebAssembly SIMD are relevant targets. | Availability depends on CPU, OS, compiler, and runtime. WebAssembly SIMD is a compile-time module feature; it is not equivalent to native per-function CPU dispatch. | Ship a portable scalar path. Add architecture-specific paths only behind tested feature detection or target-specific builds. Test unsupported-CPU fallback and avoid raising the baseline ISA accidentally. |
| Browser WebAssembly | Rust `wasm32-unknown-unknown` is a Tier 2 target. The Rust target documentation notes that filesystem operations fail and thread spawning panics on this target. | Browser integration normally uses a JavaScript boundary such as wasm-bindgen. WebAssembly SIMD requires a compatible browser engine and an appropriately built module. | Defer until the engine API has bounded-memory and streaming semantics. Use explicit browser file handles and cancellation; provide a scalar-compatible build and test browser memory limits. Do not treat a successful wasm compile as browser runtime validation. |
| WASI and sandboxed execution | Latest verified GitHub release remains WASI **v0.3.2** (2026-10-13). The upstream schedule lists v0.3.3 for 2026-12-08, but a v0.3.3 release tag was not visible in the release listing checked on 2026-12-10; cooperative-threading Component Model feature adoption is recorded upstream on 2026-12-03; wasi-sdk **wasi-sdk-34**, released 2026-08-25; Wasmtime **v51.0.0**, released 2026-11-20. | WASI 0.3 uses Component Model async primitives. wasi-sdk is an Apache-2.0 C/C++ toolchain, not a Rust dependency. Wasmtime is Apache-2.0 and supports WASI/component execution; keep runtimes patched and verify the exact component/WASI profile. | Not needed for the first CLI. Revisit WASI for a future sandbox/plugin boundary, separately from browser WASM. Choose a runtime only after threat-modeling filesystem, fuel, memory, and host-call permissions. |
| Desktop shell | Tauri **v2.13.1**, released 2026-12-12; stable 2.13.x line. | MIT OR Apache-2.0. Tauri v2 uses WebView2 on Windows, WKWebView on macOS, and WebKitGTK 4.1 on Linux. The 2.13 release raises Tauri's MSRV to Rust 1.92. | Candidate for a later desktop beta, not a current dependency. The engine workspace currently declares MSRV 1.85, so a Tauri shell cannot be added to the same 1.85 build graph without a deliberate MSRV policy change or isolated application workspace. Re-run cargo-audit on the exact selected graph and runtime-test each OS. |
| Fuzzing | cargo-fuzz **0.13.2**, released 2026-06-09; libFuzzer remains the underlying engine. | MIT OR Apache-2.0. The upstream project requires nightly Rust and LLVM sanitizer support; documented support is x86-64/AArch64 on Unix-like systems, not Windows. | Keep fuzzing separate from stable product builds. Retain deterministic regression seeds and run supported fuzz jobs in CI. Do not imply Windows fuzz coverage from Windows unit-test coverage. |
| Undefined-behavior testing | Miri is available as a Rust nightly component. Rust sanitizers use unstable `-Zsanitizer` flags. | Miri is an interpreter and does not model most native FFI or OS APIs; sanitizer support varies by sanitizer and target. | Use as supplemental targeted checks for pure-Rust unsafe code and supported targets. Neither replaces native runtime tests, fuzzing, or review. |
| Dependency policy and audit | Latest verified cargo-audit tag in this review: **0.23.0** (2026-11-10); upstream `main` manifest says 0.24.0, which is not treated as a release. cargo-deny **0.22.2** is the latest release-list tag verified in this review; its upstream changelog records 0.22.3 dated 2026-12-03, but that entry is not treated as a verified release tag here. | Both tools are MIT OR Apache-2.0. cargo-deny 0.22.2 requires Rust 1.95; treat these as development tools, not project runtime dependencies. Advisory results depend on fresh database data and accurate configuration. | Keep audit and license checks in CI using a toolchain suitable for the tools' MSRV. Review ignored advisories and allowed licenses explicitly; never convert a warning into an undocumented blanket allow. |
| SBOM | Syft **v1.57.2**, released 2026-11-16. | Apache-2.0; generates SBOMs across multiple package ecosystems and filesystem/archive targets. | Generate a release SBOM from the exact release inputs. Verify that the selected output format includes Rust/Cargo dependencies and retain the tool version and raw output. |
| Release packaging | cargo-dist **0.34.0**, released 2026-11-02. | MIT OR Apache-2.0. Upstream provides release packaging for common Linux, macOS, and Windows targets; signing and runner coverage vary by target (the 0.34.0 release changes the Apple Silicon macOS runner). | Evaluate after the CLI is stable. Do not equate generated checksums or attestations with reproducible builds. Verify each artifact on its target OS. |
| Artifact signing and verification | cosign **v3.1.6**, released 2026-11-25. | Apache-2.0. The release tightens verification around the expected cosign signature payload type and checks that locally read manifests match their claimed digest. | Evaluate keyless or managed-key signing with a documented identity and trust policy. Pin the verifier version and test verification from a clean machine before claiming signed releases. |

## Security-sensitive upstream changes

Three upstream codec changes materially affect future engine integration:

- **LZ4 release verification:** the official release listing checked on 2026-12-12 shows v1.10.0 as the latest visible tag. The previously recorded v1.11.1 release and associated fix could not be substantiated from the upstream release listing and are withdrawn from this radar. Recheck the exact source tag and security advisories before pinning a newer version.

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

## Sources checked on 2026-12-12

This delta review rechecked the official Rust release channel, LZ4/Zstandard/Brotli release listings, Tauri 2.13 release notes and MSRV, WASI release schedule/listing, cargo-deny changelog, and cargo-fuzz release listing. The LZ4 v1.11.1 claim in the prior radar could not be verified and has been withdrawn. Rust remains at 1.100.1 stable; 1.101 is still listed as beta, not stable. WASI 0.3.3 was scheduled for 2026-12-08, but the official release listing checked here still exposed 0.3.2; do not treat the scheduled date as proof of a published tag. cargo-deny 0.22.3 appears in its changelog dated 2026-12-03, but was not confirmed as a tagged release. Entries not rechecked in this delta review retain their previous assessment date and must not be interpreted as newly verified.

All links below point to official release announcements, upstream repositories, upstream documentation, or primary security advisories.

### Rust and SIMD
- Rust 1.100.1 announcement (2026-11-27): https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/
- Rust release announcements: https://blog.rust-lang.org/releases/
- Rust portable SIMD status (nightly-only): https://doc.rust-lang.org/stable/std/simd/
- Rust WebAssembly target notes: https://doc.rust-lang.org/beta/rustc/platform-support/wasm32-unknown-unknown.html
- Rust WebAssembly SIMD intrinsics: https://doc.rust-lang.org/core/arch/wasm32/
- Google Highway 1.4.0 release: https://github.com/google/highway/releases/tag/1.4.0
- Google Highway targets and design: https://github.com/google/highway
- Google Highway license and CC0 exception: https://github.com/google/highway/blob/1.4.0/LICENSE

### Compression
- LZ4 official release listing (latest visible tag v1.10.0 on 2026-12-12): https://github.com/lz4/lz4/releases
- LZ4 library and license distinction: https://github.com/lz4/lz4
- Zstandard v1.6.0 release and CVE-2026-124851 notes: https://github.com/meta/zstd/releases/tag/v1.6.0
- Zstandard upstream license: https://github.com/meta/zstd/blob/dev/LICENSE
- Zstandard CVE-2026-124851: https://www.cve.org/CVERecord?id=CVE-2026-124851
- Brotli v1.2.1 release: https://github.com/google/brotli/releases/tag/v1.2.1
- Brotli upstream license: https://github.com/google/brotli/blob/master/LICENSE
- Brotli CVE-2026-111497 (NVD): https://nvd.nist.gov/vuln/detail/CVE-2026-111497

### WebAssembly and desktop
- WASI releases (latest verified tag v0.3.2): https://github.com/WebAssembly/WASI/releases
- WASI release train (v0.3.3 scheduled 2026-12-08): https://github.com/WebAssembly/WASI/blob/main/docs/Release.md
- WASI Component Model feature adoption (cooperative threading adopted 2026-12-03): https://github.com/WebAssembly/WASI/blob/main/docs/ComponentModelFeatures.md
- WASI Component Model roadmap: https://github.com/bytecodealliance/wasi.dev/blob/main/docs/roadmap.md
- wasi-sdk-34 release: https://github.com/WebAssembly/wasi-sdk/releases/tag/wasi-sdk-34
- Wasmtime v51.0.0 release: https://github.com/bytecodealliance/wasmtime/releases/tag/v51.0.0
- Tauri v2.13.1 release: https://github.com/tauri-apps/tauri/releases/tag/tauri-v2.13.1
- Tauri 2.13 announcement and MSRV 1.92 change (2026-12-07): https://tauri.app/blog/tauri-2.13/
- Tauri platform and architecture documentation: https://github.com/tauri-apps/tauri
- Tauri ecosystem release index: https://v2.tauri.app/release/
- Tauri license metadata: https://github.com/tauri-apps/tauri/blob/dev/LICENSE.spdx

### Testing and release tooling
- cargo-fuzz 0.13.2 release: https://github.com/rust-fuzz/cargo-fuzz/releases/tag/0.13.2
- cargo-fuzz requirements and license: https://github.com/rust-fuzz/cargo-fuzz
- Miri usage and limitations: https://github.com/rust-lang/miri
- Rust sanitizer status: https://doc.rust-lang.org/stable/unstable-book/compiler-flags/sanitizer.html
- cargo-audit v0.23.0 release: https://github.com/rustsec/rustsec/releases/tag/cargo-audit/v0.23.0
- cargo-audit license and usage: https://github.com/rustsec/rustsec
- cargo-deny release listing: https://github.com/EmbarkStudios/cargo-deny/releases
- cargo-deny changelog (0.22.3 dated 2026-12-03): https://github.com/EmbarkStudios/cargo-deny/blob/main/CHANGELOG.md
- cargo-deny license and policy features: https://github.com/EmbarkStudios/cargo-deny
- Syft v1.57.2 release: https://github.com/anchore/syft/releases/tag/v1.57.2
- Syft license and supported SBOM inputs: https://github.com/anchore/syft
- cargo-dist 0.34.0 release: https://github.com/axodotdev/cargo-dist/releases/tag/v0.34.0
- cargo-dist upstream repository: https://github.com/axodotdev/cargo-dist
- cosign v3.1.6 release: https://github.com/sigstore/cosign/releases/tag/v3.1.6
- cosign license: https://github.com/sigstore/cosign/blob/main/LICENSE

## Recheck trigger

Re-run this review before changing codec, SIMD, runtime, desktop, fuzzing, or release dependencies; after a relevant security advisory; and at least once per monthly roadmap review. Store exact dependency versions in Cargo.lock and release metadata rather than relying on moving `latest` labels.


## Delta verification — 2026-12-13

The following official upstream pages were rechecked for this delta. No runtime dependency or version pin is changed by this review.

- **Rust:** the official release index still lists Rust 1.100.1 (2026-11-27) as the newest stable announcement; no later stable release is listed. Keep workspace MSRV 1.85 unchanged and test current stable separately. Source: https://blog.rust-lang.org/releases/
- **LZ4:** the upstream release listing still identifies v1.10.0 as latest. Do not infer an unlisted v1.11.x tag or security fix. Source: https://github.com/lz4/lz4/releases
- **Zstandard:** upstream v1.6.0 remains the latest visible release; it fixes CVE-2026-124851, including malformed streaming-decompression exposure of uninitialized memory. Confirm the exact linked native library, not just the Rust crate version. Source: https://github.com/meta/zstd/releases
- **Brotli:** the upstream release listing did not provide evidence of a release newer than the already-recorded v1.2.1 in this review. Retain the existing fixed-version/security gate; do not infer the binding's bundled C source version. Source: https://github.com/google/brotli/releases
- **WASI:** the schedule lists v0.3.3 for 2026-12-08, but the official releases page still did not show a v0.3.3 tag at this check. A scheduled date is not a published release. Source: https://github.com/WebAssembly/WASI/releases and https://github.com/WebAssembly/WASI/blob/main/docs/Release.md
- **Tauri:** the official ecosystem release page continues to show Tauri 2.13.0 dated 2026-11-28. The MSRV/platform isolation caveat above remains in force. Source: https://tauri.app/release/
- **cargo-fuzz:** upstream still lists 0.13.2 as latest. Nightly and supported Unix host constraints remain; do not imply Windows fuzz execution. Source: https://github.com/rust-fuzz/cargo-fuzz/releases
- **cargo-deny:** upstream changelog contains a 0.22.3 entry dated 2026-12-03, while the releases listing did not independently establish a corresponding tag in this check. Keep the distinction between changelog entries and verified releases. Source: https://github.com/EmbarkStudios/cargo-deny/blob/main/CHANGELOG.md

**Decision:** no codec, SIMD, WASM, desktop, or supply-chain tool adoption is justified solely by this delta. Keep scalar fallback, stable Rust, exact dependency provenance, and measured end-to-end benchmarking as the gates for future integration.


## Delta verification — 2026-12-14

This is a focused follow-up to the 2026-12-13 assessment. Official upstream release indexes and changelogs were checked again on 2026-12-14. No runtime dependency, version pin, or supported-platform claim is changed by this review.

- **Rust:** the official release index still lists Rust 1.100.1 (2026-11-27) as the newest stable announcement. Keep workspace MSRV 1.85 unchanged; test current stable separately. Source: https://blog.rust-lang.org/releases/
- **Zstandard:** upstream v1.6.0 remains the latest release visible in the checked release listing. Its release notes explicitly identify CVE-2026-124851 and multiple decoder/streaming and multithreaded fixes. The exact linked native library and binding source still require verification before enabling it for untrusted input. Source: https://github.com/meta/zstd/releases
- **WASI:** the release schedule still lists v0.3.3 as scheduled for 2026-12-08, but the checked release listing did not establish a v0.3.3 release tag. Keep v0.3.2 as the latest verified 0.3.x tag for this assessment; do not treat the scheduled date as proof of publication. Sources: https://github.com/WebAssembly/WASI/releases and https://github.com/WebAssembly/WASI/blob/main/docs/Release.md
- **Tauri:** the release listing now includes Tauri v3.0.0-alpha.7, published 2026-12-13. This is a prerelease with breaking changes and must not replace the stable v2.13.0 candidate. Keep the desktop decision on stable v2 and defer integration until the engine API and isolated MSRV policy are ready. Source: https://github.com/tauri-apps/tauri/releases
- **cargo-fuzz:** upstream release listing continues to identify 0.13.2 as the latest verified release. Keep it as a development-only tool with nightly/LLVM and host-platform constraints. Source: https://github.com/rust-fuzz/cargo-fuzz/releases
- **cargo-deny:** upstream changelog has a 0.22.3 entry dated 2026-12-03, but this check did not establish a corresponding published release tag. Record it as a changelog entry, not as a verified released version. Source: https://github.com/EmbarkStudios/cargo-deny/blob/main/CHANGELOG.md

**Decision:** no dependency adoption or version pin is justified by this delta. In particular, do not adopt Tauri 3 alpha, do not claim WASI 0.3.3 is released without a tag, and do not enable a codec based only on its top-level binding version. Continue to require source provenance, license review, malformed-input tests, scalar fallback, and full end-to-end benchmarks.


## Delta verification — 2026-12-16

This delta corrects two release-state details using the official upstream release pages checked on 2026-12-16. No runtime dependencies, lockfile entries, or supported-platform claims are changed.

- **Rust:** Rust 1.100.1 remains the latest stable release listed by the official Rust release announcements. Rust 1.101 is still beta with a planned stable date of 2026-12-24. Keep the workspace MSRV at 1.85 and test current stable separately. Sources: https://blog.rust-lang.org/releases/ and https://forge.rust-lang.org/
- **LZ4:** the official upstream release page explicitly lists and marks v1.11.1 as Latest, published 2026-11-10. This supersedes the erroneous 2026-12-12 note claiming v1.10.0 was the latest visible tag. v1.11.1 restores the prior behavior of the obsolete LZ4_resetStreamHC() initializer for dirty state; upstream notes that v1.11.0 could write out of bounds at compression levels >= 10 in this scenario. Use maintained APIs and verify the exact Rust binding and linked library. Source: https://github.com/lz4/lz4/releases
- **Tauri:** stable Tauri 2.13.1 and tauri-cli 2.13.1 are listed with a 2026-12-12 release date. This is a patch release in the stable 2.x line; it does not change the decision to defer desktop integration until the engine API and isolated MSRV policy are ready. Keep Tauri 3 alpha out of product dependencies. Sources: https://tauri.app/release/ and https://beta.tauri.app/release/core/
- **Zstandard:** upstream v1.6.0 remains the latest visible release and is recommended by upstream for the CVE-2026-124851 decoder issue. The exact native library linked by any Rust binding must still be verified. Source: https://github.com/meta/zstd/releases
- **cargo-fuzz:** 0.13.2 remains the latest verified release tag; nightly and LLVM requirements remain development-only constraints. Source: https://github.com/rust-fuzz/cargo-fuzz/releases
- **cargo-deny:** the upstream changelog contains a 0.22.3 entry dated 2026-12-03, but the release listing checked here did not independently establish a corresponding published release tag. Record this as a changelog entry, not a verified released version. Sources: https://github.com/EmbarkStudios/cargo-deny/blob/main/CHANGELOG.md and https://github.com/EmbarkStudios/cargo-deny/releases
- **Brotli:** retain the existing fixed-version/security gate, but verify the exact upstream tag and Rust binding source before adoption; the release page currently presents an inconsistent tag listing in the rendered index. Do not pin a version based solely on a package version string. Source: https://github.com/google/brotli/releases

**Decision:** no dependency upgrade is made in this delta. The earlier LZ4 v1.10.0 "latest" statement is withdrawn; v1.11.1 is confirmed by the official upstream release page. Stable Tauri is now 2.13.1. Continue to require exact source provenance, license/security review, malformed-input tests, portable fallback, and end-to-end benchmark evidence before adoption.
