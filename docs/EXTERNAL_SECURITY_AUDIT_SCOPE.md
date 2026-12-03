# External Security Audit Scope — CIPHER-1 Developer Preview

Status: preparation document only. No external auditor has been engaged and no audit has been completed.

## Required independent review

1. **C1NX parser and framing:** length validation, integer conversions, malformed/truncated inputs, integrity checks, resource limits.
2. **NARF/NEXUS transform:** decoder canonicalization, malformed run streams, allocation behavior, legacy-version compatibility, differential testing against the Python reference decoder.
3. **CLI filesystem behavior:** symlinks, hard-link support, no-clobber guarantees, temporary-file cleanup, path traversal assumptions, special files, interrupted writes.
4. **C1AE cryptographic integration:** nonce generation, key lifecycle, misuse resistance, associated data, error handling, and protocol composition. Do not certify it from source review alone.
5. **Supply chain:** dependency versions, build provenance, release artifact integrity, CI permissions and third-party actions.
6. **Cross-platform behavior:** Linux, Windows, macOS, supported architectures and filesystems.

## Evidence to provide

- Exact commit SHA and reproducible build instructions.
- Threat model and architecture documents.
- Unit, property, fuzz and cross-implementation tests.
- Benchmark corpus manifest and integrity hashes.
- Dependency inventory and CI workflow definitions.

## Acceptance criteria

The auditor must deliver a written report with scope, commit SHA, methodology, findings by severity, reproduction steps, remediation recommendations, and retest status. Release notes must link the report and clearly state exclusions.

## Current status

Not audited. This document is a request-for-proposal scope, not evidence of certification or a security assessment.
