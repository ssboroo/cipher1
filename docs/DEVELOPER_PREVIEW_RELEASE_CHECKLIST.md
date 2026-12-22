# Developer Preview Release Checklist

This checklist is intentionally conservative. A green CI run is necessary, not sufficient, for a public release.

## Candidate scope

- [ ] Confirm the default preview is explicitly limited to C1NX v1 framing and integrity; separately approve the experimental streaming feature, if distributed.
- [ ] Confirm C1NX framing is not represented as compression and neither path claims encryption or sender authentication.
- [ ] Confirm NARF and C1AE are not exposed by the initial CLI.
- [ ] Confirm default and user-supplied input/output limits are documented.
- [ ] Confirm no-overwrite behavior and filesystem hard-link requirement are documented.

## Engineering

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo test --workspace`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] Rust 1.85 MSRV checks pass for libraries and binaries.
- [ ] Linux, Windows, and macOS CI pass.
- [ ] Decoder fuzzing passes on the exact release candidate commit.
- [ ] Verify CLI runtime behavior on each supported desktop OS.
- [ ] Verify output is never published after malformed input or a failed write.
- [ ] Verify existing destinations are never overwritten.

## Streaming feature release gates (additional; all open)

- [ ] Verify linked patched libzstd >= 1.6.0 and the exact resolved dependency graph, license and advisories.
- [ ] Review native decoder resource limits and malformed / truncated / corrupt streams on each OS.
- [ ] Verify byte-for-byte round trips and no-clobber publication across supported filesystems.
- [ ] Review CI source-corpus throughput, complete frame sizes, SHA-256 and peak RSS; run an independent representative public corpus and scaling tests before making performance claims.
- [ ] Freeze release dependency lockfile, reviewed supported targets, reproducible build inputs and checksums.
- [ ] Review external audit / conformance evidence and configure the protected preview-release environment before tagging.
- [ ] Explicit maintainer approval on the exact release candidate commit.

## Documentation and distribution

- [ ] Publish exact build/install commands and supported target list.
- [ ] Publish checksums and provenance for release artifacts.
- [ ] Include the limitations and security notice in release notes.
- [ ] Add a versioned changelog and reproducible build instructions.
- [ ] Establish a security contact and vulnerability disclosure process.
- [ ] Review third-party dependency licenses and release packaging.

## Not release blockers for this limited CLI, but blockers for broader claims

- [ ] Public-corpus benchmark study with multiple independent runs.
- [ ] Memory and streaming measurements.
- [ ] Independent implementation and format conformance evidence.
- [ ] External security review before any security claims about C1AE.
- [ ] Key lifecycle, sender identity, and replay protection design before network use.
- [ ] Prior-art review before novelty claims.

## Release decision

A preview may be published only after all candidate-scope and engineering checks above pass on the exact tagged commit and a maintainer explicitly approves the release. Do not describe the preview as production-ready, a new cryptographic algorithm, or faster than established codecs without independent evidence.
