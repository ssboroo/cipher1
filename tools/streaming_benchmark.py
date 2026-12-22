#!/usr/bin/env python3
"""Measure end-to-end CLI streaming on a real, versioned repository corpus.

Linux only: GNU time reports the peak RSS of each CLI process in KiB.
The corpus is a git archive of tracked public project files, not synthetic
data or a representative general-purpose compression benchmark.
"""
import argparse
import csv
import hashlib
import json
import platform
import subprocess
import tempfile
import time
from pathlib import Path


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def run_timed(command, rss_file):
    before = time.perf_counter_ns()
    completed = subprocess.run(
        ["/usr/bin/time", "-f", "%M", "-o", str(rss_file), *map(str, command)],
        check=True, capture_output=True, text=True,
    )
    return (time.perf_counter_ns() - before) / 1e9, int(rss_file.read_text().strip()), completed.stdout.strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    cli = args.binary.resolve(strict=True)
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    version = subprocess.check_output([cli, "--version"], text=True).strip()
    metadata = {
        "source": "https://github.com/ssboroo/cipher1",
        "corpus": "git archive of the checked-out project commit",
        "commit": commit,
        "license": "MIT OR Apache-2.0 for original project material; see repository license notices",
        "platform": platform.platform(),
        "machine": platform.machine(),
        "cpu": subprocess.check_output(["lscpu"], text=True),
        "rustc": subprocess.check_output(["rustc", "--version", "--verbose"], text=True),
        "cargo": subprocess.check_output(["cargo", "--version"], text=True),
        "cli": version,
        "codec_level": 3,
        "codec_workers": 0,
        "repetitions": 3,
        "timing": "CLI process wall time including file I/O and sync; digest outside timed interval",
        "memory": "GNU time maximum resident set size (KiB) of each CLI process",
        "limitations": "Small real source corpus; warm caches possible; no broad or 1 TB claims",
    }
    rows = []
    with tempfile.TemporaryDirectory(prefix="cipher1-stream-bench-") as tmp_dir:
        tmp = Path(tmp_dir)
        source = tmp / "source.tar"
        subprocess.run(["git", "archive", "--format=tar", "-o", str(source), commit], check=True)
        size = source.stat().st_size
        expected = digest(source)
        metadata.update({"source_bytes": size, "source_sha256": expected})
        for iteration in range(1, 4):
            archive = tmp / f"source-{iteration}.zst"
            restored = tmp / f"restored-{iteration}.tar"
            rss_file = tmp / "rss.txt"
            encode_s, encode_rss, encode_message = run_timed(
                [cli, "stream-compress", source, archive], rss_file
            )
            decode_s, decode_rss, decode_message = run_timed(
                [cli, "stream-decompress", archive, restored, "--max-output-bytes", str(size)], rss_file
            )
            if restored.stat().st_size != size or digest(restored) != expected or digest(source) != expected:
                raise RuntimeError("checksum or length mismatch")
            encoded_size = archive.stat().st_size
            rows.append({
                "iteration": iteration, "source_bytes": size,
                "encoded_bytes": encoded_size, "encoded_ratio": encoded_size / size,
                "encode_seconds": encode_s, "decode_seconds": decode_s,
                "encode_mib_s": size / (1024**2 * encode_s),
                "decode_mib_s": size / (1024**2 * decode_s),
                "encode_peak_rss_kib": encode_rss, "decode_peak_rss_kib": decode_rss,
                "source_sha256": expected, "encoded_sha256": digest(archive),
                "restored_sha256": digest(restored), "verified": True,
            })
            print(encode_message, decode_message, flush=True)
            archive.unlink()
            restored.unlink()
    with (out / "results.csv").open("w", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)
    (out / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
    print((out / "results.csv").read_text(), flush=True)


if __name__ == "__main__":
    main()
