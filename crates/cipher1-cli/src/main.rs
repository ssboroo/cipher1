mod native;
use cipher1_core::{decode_with_limits, encode, DecodeLimits};
#[cfg(feature = "streaming-zstd")]
use cipher1_compression::streaming::{compress_zstd, decompress_zstd, linked_zstd_version, StreamStats};
use std::env;
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

const DEFAULT_MAX_BYTES: usize = 64 * 1024 * 1024;
const FRAME_HEADER_BYTES: usize = 48;
const TEMP_ATTEMPTS: usize = 128;
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn usage() -> &'static str {
    "Usage:
  cipher1 --version
  cipher1 native-compress <input> <output.c1>
  cipher1 native-decompress <input.c1> <output> [--max-output-bytes <n>]
  cipher1 inspect <file> [--max-output-bytes <n>]
  cipher1 encode <input> <output>
  cipher1 decode <input> <output> [--max-output-bytes <n>]
  cipher1 stream-compress <input> <output.zst> (streaming-zstd feature)
  cipher1 stream-decompress <input.zst> <output> [--max-output-bytes <n>] (streaming-zstd feature)"
}

// Reject known non-regular paths before opening (e.g. a Unix FIFO).
// Recheck the opened handle; this is not a race-free hostile-directory sandbox.
fn open_native_source(path: &Path) -> io::Result<File> {
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "regular file required"));
    }
    let source = File::open(path)?;
    if !source.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "regular file required"));
    }
    Ok(source)
}

fn parse_limit(value: &str) -> Result<usize, Box<dyn Error>> {
    let limit = value.parse::<usize>()?;
    Ok(limit)
}

fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, usage()).into());
    };

    match command {
        "--version" | "version" if args.len() == 1 => {
            println!("cipher1 {}", env!("CARGO_PKG_VERSION"));
            #[cfg(feature = "streaming-zstd")]
            println!("experimental streaming-zstd: linked libzstd {}", linked_zstd_version());
        }
        "native-compress" if args.len() == 3 => {
            let source = open_native_source(Path::new(&args[1]))?;
            publish_new_with(Path::new(&args[2]), |out| native::compress(source, out))?;
        }
        "native-decompress" if args.len() == 3 || args.len() == 5 => {
            let limit = if args.len() == 5 && args[3] == "--max-output-bytes" { args[4].parse::<u64>()? } else if args.len() == 3 { DEFAULT_MAX_BYTES as u64 } else { return Err(io::Error::new(io::ErrorKind::InvalidInput, usage()).into()); };
            let source = open_native_source(Path::new(&args[1]))?;
            publish_new_with(Path::new(&args[2]), |out| native::decompress(source, out, limit))?;
        }
        "inspect" if args.len() == 2 || args.len() == 4 => {
            let max_output = if args.len() == 4 {
                if args[2] != "--max-output-bytes" {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, usage()).into());
                }
                parse_limit(&args[3])?
            } else {
                DEFAULT_MAX_BYTES
            };
            let info = inspect_file(Path::new(&args[1]), max_output)?;
            println!(
                "CIPHER-1 frame: version={}, payload_bytes={}, integrity=verified (unkeyed BLAKE3; not authentication)",
                info.version, info.payload_bytes
            );
        }
        "encode" if args.len() == 3 => {
            let input = read_bounded(Path::new(&args[1]), DEFAULT_MAX_BYTES)?;
            let frame = encode(&input);
            publish_new(Path::new(&args[2]), &frame)?;
            println!(
                "Encoded {} bytes into {} bytes (C1NX v1; unkeyed integrity digest, no compression).",
                input.len(),
                frame.len()
            );
        }
        "decode" if args.len() == 3 || args.len() == 5 => {
            let max_output = if args.len() == 5 {
                if args[3] != "--max-output-bytes" {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, usage()).into());
                }
                parse_limit(&args[4])?
            } else {
                DEFAULT_MAX_BYTES
            };
            let payload_bytes = decode_file(
                Path::new(&args[1]),
                Path::new(&args[2]),
                max_output,
            )?;
            println!("Decoded {payload_bytes} bytes from C1NX v1.");
        }
        #[cfg(feature = "streaming-zstd")]
        "stream-compress" if args.len() == 3 => {
            let stats = stream_file(Path::new(&args[1]), Path::new(&args[2]), None)?;
            println!("Compressed {} bytes into {} bytes (Zstandard frame).", stats.input_bytes, stats.output_bytes);
        }
        #[cfg(feature = "streaming-zstd")]
        "stream-decompress" if args.len() == 3 || args.len() == 5 => {
            let max_output = if args.len() == 5 {
                if args[3] != "--max-output-bytes" {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, usage()).into());
                }
                args[4].parse::<u64>()?
            } else {
                DEFAULT_MAX_BYTES as u64
            };
            let stats = stream_file(Path::new(&args[1]), Path::new(&args[2]), Some(max_output))?;
            println!("Decompressed {} bytes into {} bytes (Zstandard frame).", stats.input_bytes, stats.output_bytes);
        }
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, usage()).into()),
    }

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FrameInfo {
    version: u8,
    payload_bytes: usize,
}

fn read_bounded(path: &Path, max_bytes: usize) -> io::Result<Vec<u8>> {
    let read_limit = max_bytes
        .checked_add(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "input limit is too large"))?;
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(read_limit as u64).read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("input exceeds the configured limit of {max_bytes} bytes"),
        ));
    }
    Ok(bytes)
}

fn inspect_file(path: &Path, max_output: usize) -> Result<FrameInfo, Box<dyn Error>> {
    let max_frame = max_output
        .checked_add(FRAME_HEADER_BYTES)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "output limit is too large"))?;
    let bytes = read_bounded(path, max_frame)?;
    let decoded = decode_with_limits(&bytes, DecodeLimits { max_payload_len: max_output })?;
    Ok(FrameInfo {
        version: decoded.version,
        payload_bytes: decoded.payload.len(),
    })
}

fn decode_file(
    input: &Path,
    output: &Path,
    max_output: usize,
) -> Result<usize, Box<dyn Error>> {
    let max_frame = max_output
        .checked_add(FRAME_HEADER_BYTES)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "output limit is too large"))?;
    let bytes = read_bounded(input, max_frame)?;
    let decoded = decode_with_limits(&bytes, DecodeLimits { max_payload_len: max_output })?;
    let payload_bytes = decoded.payload.len();
    publish_new(output, &decoded.payload)?;
    Ok(payload_bytes)
}

// Native streaming is experimental and deliberately opt-in. Fail closed if the
// linked codec predates the required upstream security fix. A version check is
// only a minimum gate; release review must verify dependency provenance too.
#[cfg(feature = "streaming-zstd")]
fn stream_file(input: &Path, output: &Path, max_output: Option<u64>) -> io::Result<StreamStats> {
    if linked_zstd_version() < 10_600 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "streaming requires linked libzstd >= 1.6.0",
        ));
    }
    if !fs::metadata(input)?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "stream input must be a regular file"));
    }
    let source = File::open(input)?;
    if !source.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "stream input must be a regular file"));
    }
    publish_new_with(output, |file| {
        let (_, stats) = match max_output {
            Some(limit) => decompress_zstd(source, file, limit)?,
            None => compress_zstd(source, file, 3, 0)?,
        };
        Ok(stats)
    })
}

fn create_temp_file(output: &Path) -> io::Result<(PathBuf, File)> {
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = output.file_name().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "output path must name a file")
    })?;

    for _ in 0..TEMP_ATTEMPTS {
        let sequence = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_name = format!(
            ".{}.cipher1-{}-{sequence}.tmp",
            file_name.to_string_lossy(),
            std::process::id()
        );
        let temp_path = parent.join(temp_name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(file) => return Ok((temp_path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate a unique temporary output file",
    ))
}

fn publish_new(output: &Path, bytes: &[u8]) -> io::Result<()> {
    publish_new_with(output, |file| file.write_all(bytes))
}

fn publish_new_with<T>(
    output: &Path,
    write_contents: impl FnOnce(&mut File) -> io::Result<T>,
) -> io::Result<T> {
    let (temp_path, mut temp_file) = create_temp_file(output)?;
    let write_result = (|| {
        let value = write_contents(&mut temp_file)?;
        temp_file.sync_all()?;
        Ok(value)
    })();
    drop(temp_file);

    let value = match write_result {
        Ok(value) => value,
        Err(error) => {
            let _ = fs::remove_file(&temp_path);
            return Err(error);
        }
    };

    match fs::hard_link(&temp_path, output) {
        Ok(()) => {
            if let Err(error) = fs::remove_file(&temp_path) {
                eprintln!(
                    "warning: output was published, but temporary file cleanup failed: {error}"
                );
            }
            Ok(value)
        }
        Err(error) => {
            let _ = fs::remove_file(&temp_path);
            Err(error)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("cipher1: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let sequence = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = env::temp_dir().join(format!(
                "cipher1-cli-test-{}-{sequence}",
                std::process::id()
            ));
            fs::create_dir(&path).expect("create test directory");
            Self(path)
        }

        fn path(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn round_trips_empty_binary_and_large_inputs() {
        let dir = TestDir::new();
        let cases = [
            Vec::new(),
            vec![0, 1, 2, 0, 255, 128, 42],
            (0..1024 * 1024).map(|index| (index % 251) as u8).collect(),
        ];

        for (index, payload) in cases.iter().enumerate() {
            let input = dir.path(&format!("input-{index}.bin"));
            let frame = dir.path(&format!("frame-{index}.c1nx"));
            let output = dir.path(&format!("output-{index}.bin"));
            fs::write(&input, payload).expect("write input");

            let input_bytes = read_bounded(&input, DEFAULT_MAX_BYTES).expect("read input");
            publish_new(&frame, &encode(&input_bytes)).expect("publish frame");
            let decoded_len = decode_file(&frame, &output, DEFAULT_MAX_BYTES).expect("decode");
            assert_eq!(decoded_len, payload.len());
            assert_eq!(fs::read(&output).expect("read output"), *payload);
            assert_eq!(fs::read(&input).expect("source remains"), *payload);
        }
    }

    #[test]
    fn native_cli_rejects_bad_footer_without_publishing() {
        let dir = TestDir::new();
        let input = dir.path("source.bin");
        let archive = dir.path("archive.c1");
        let output = dir.path("restored.bin");
        let data = vec![42; 1024 * 1024 + 17];
        fs::write(&input, &data).unwrap();
        let args = |command: &str, source: &Path, target: &Path| {
            vec![command.to_owned(), source.to_str().unwrap().to_owned(), target.to_str().unwrap().to_owned()]
        };
        run(&args("native-compress", &input, &archive)).unwrap();
        run(&args("native-decompress", &archive, &output)).unwrap();
        assert_eq!(fs::read(&output).unwrap(), data);
        assert!(run(&args("native-decompress", &archive, &output)).is_err());
        assert_eq!(fs::read(&output).unwrap(), data);
        fs::remove_file(&output).unwrap();
        let mut packed = fs::read(&archive).unwrap();
        *packed.last_mut().unwrap() ^= 1;
        fs::write(&archive, packed).unwrap();
        assert!(run(&args("native-decompress", &archive, &output)).is_err());
        assert!(!output.exists());
        assert_eq!(fs::read(&input).unwrap(), data);
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
        assert!(run(&args("native-compress", &dir.0, &output)).is_err());
        assert!(!output.exists());
    }

    #[test]
    fn existing_output_is_never_overwritten() {
        let dir = TestDir::new();
        let input = dir.path("source.bin");
        let output = dir.path("existing.bin");
        fs::write(&input, b"source").expect("write source");
        fs::write(&output, b"keep-me").expect("write existing output");

        let result = publish_new(&output, b"replacement");
        assert_eq!(
            result.expect_err("existing destination must be rejected").kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(&input).expect("read source"), b"source");
        assert_eq!(fs::read(&output).expect("read existing"), b"keep-me");
        assert_eq!(fs::read_dir(&dir.0).expect("list directory").count(), 2);
    }

    #[test]
    fn interrupted_write_never_publishes_partial_output() {
        let dir = TestDir::new();
        let output = dir.path("interrupted.bin");

        let result: io::Result<()> = publish_new_with(&output, |file| {
            file.write_all(b"partial bytes")?;
            Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "simulated interrupted write",
            ))
        });

        assert_eq!(
            result.expect_err("interrupted write must fail").kind(),
            io::ErrorKind::Interrupted
        );
        assert!(!output.exists());
        assert_eq!(fs::read_dir(&dir.0).expect("list directory").count(), 0);
    }

    #[test]
    fn corrupt_frame_never_publishes_output() {
        let dir = TestDir::new();
        let input = dir.path("corrupt.c1nx");
        let output = dir.path("decoded.bin");
        let mut frame = encode(b"payload");
        *frame.last_mut().expect("payload byte") ^= 1;
        fs::write(&input, frame).expect("write corrupt frame");

        assert!(decode_file(&input, &output, DEFAULT_MAX_BYTES).is_err());
        assert!(!output.exists());
        assert_eq!(fs::read_dir(&dir.0).expect("list directory").count(), 1);
    }

    #[test]
    fn decode_limit_is_enforced_before_output_publication() {
        let dir = TestDir::new();
        let input = dir.path("frame.c1nx");
        let output = dir.path("decoded.bin");
        fs::write(&input, encode(&vec![7; 1024])).expect("write frame");

        assert!(decode_file(&input, &output, 128).is_err());
        assert!(!output.exists());
        assert_eq!(fs::read_dir(&dir.0).expect("list directory").count(), 1);
    }

    #[test]
    fn inspect_verifies_integrity_and_reports_payload_length() {
        let dir = TestDir::new();
        let input = dir.path("frame.c1nx");
        fs::write(&input, encode(b"inspect me")).expect("write frame");

        let info = inspect_file(&input, DEFAULT_MAX_BYTES).expect("inspect valid frame");
        assert_eq!(info.version, 1);
        assert_eq!(info.payload_bytes, 10);
    }

    #[test]
    fn bounded_reader_rejects_oversized_input() {
        let dir = TestDir::new();
        let input = dir.path("oversized.bin");
        fs::write(&input, b"12345").expect("write input");
        let error = read_bounded(&input, 4).expect_err("limit must be enforced");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn malformed_and_truncated_frames_do_not_create_outputs() {
        let dir = TestDir::new();
        for (index, bytes) in [b"C1NX".as_slice(), b"not-a-frame".as_slice()]
            .iter()
            .enumerate()
        {
            let input = dir.path(&format!("bad-{index}.c1nx"));
            let output = dir.path(&format!("bad-{index}.bin"));
            fs::write(&input, bytes).expect("write malformed frame");
            assert!(decode_file(&input, &output, DEFAULT_MAX_BYTES).is_err());
            assert!(!output.exists());
        }
    }
}
