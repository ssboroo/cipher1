# Public Corpus Benchmark

The repository includes a reproducible corpus-manifest generator and a Rust benchmark runner comparing identity, pair-RLE, NARF v3, LZ4, Zstandard level 3, and Brotli quality 5.

## 1. Prepare a corpus

Use legally redistributable public datasets only. Keep corpus files outside the repository and record each dataset's name, source URL, license, retrieval date, and version. Do not mix different corpus versions in one benchmark report.

The first reproducible baseline should use the fixed 11-file **Canterbury Corpus**. Its official project describes it as a benchmark for lossless compression research and publishes the corpus as `cantrbry.zip` / `cantrbry.tar.gz` ([official corpus descriptions](https://corpus.canterbury.ac.nz/descriptions/)).

Download and prepare it (keep the downloaded archive and extracted data outside the Git repository):

```sh
mkdir -p ./bench-data/canterbury
curl -fL https://corpus.canterbury.ac.nz/resources/cantrbry.zip -o ./bench-data/cantrbry.zip
unzip -q ./bench-data/cantrbry.zip -d ./bench-data/canterbury
python tools/narf-corpus-bench/scripts/create_manifest.py \
  --corpus-dir ./bench-data/canterbury \
  --output ./bench-data/canterbury.tsv
```

If the archive extracts into a nested directory, point `--corpus-dir` at the directory containing the corpus files. Record the archive SHA-256 and retrieval date alongside the results.

The manifest format is UTF-8 TSV:

```text
sha256<TAB>bytes<TAB>path
```

The manifest generator validates file paths and records file hashes. Keep the manifest with benchmark metadata; do not commit copyrighted corpus contents.

## 2. Run the benchmark

```sh
cargo run --release -p narf-corpus-bench --features host-benchmark -- \
  --corpus-id canterbury-1997 \
  --corpus-dir /path/to/corpus \
  --manifest /path/to/manifest.tsv \
  --output-csv ./narf-public-corpus.csv \
  --metadata-out ./narf-public-corpus-metadata.txt \
  --warmups 5 --samples 30
```

The runner verifies manifest hashes, applies per-file and total-size bounds, performs warmups and repeated samples, and reports aggregate and per-file size ratios plus encode/decode latency percentiles.

## 3. Reporting rules

- Publish exact corpus versions, source URLs, licenses, manifest SHA-256, and retrieval date.
- Publish CPU, OS, kernel, Rust/Cargo versions, compiler flags, and power/performance mode.
- Report all codecs and all corpus files; do not cherry-pick favorable samples.
- Separate compression ratio, throughput, and latency. NARF is a preprocessing transform; the NARF-only output size is not a like-for-like compressed archive.
- Run at least three independent benchmark sessions and report median plus spread.
- Do not claim NARF is faster or compresses better than Zstandard/LZ4 unless the full reproducible report supports that statement.
- Archive CSV and metadata as GitHub Actions artifacts; attach the report to the preview release after review.
