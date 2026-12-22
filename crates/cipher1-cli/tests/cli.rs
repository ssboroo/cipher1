use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let sequence = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "cipher1-cli-integration-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create temporary test directory");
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

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cipher1"))
        .args(args)
        .output()
        .expect("run cipher1 CLI")
}

#[test]
fn version_command_runs_as_a_process() {
    let output = invoke(&["--version"]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("version output is UTF-8");
    assert!(stdout.starts_with("cipher1 "));
}

#[test]
fn encode_inspect_decode_round_trip_preserves_source_and_refuses_overwrite() {
    let dir = TestDir::new();
    let input = dir.path("source.bin");
    let frame = dir.path("source.c1nx");
    let decoded = dir.path("decoded.bin");
    let payload: Vec<u8> = (0..=255).cycle().take(8193).collect();
    fs::write(&input, &payload).expect("write source");

    let encode = invoke(&[
        "encode",
        input.to_str().expect("UTF-8 input path"),
        frame.to_str().expect("UTF-8 frame path"),
    ]);
    assert!(encode.status.success(), "{}", String::from_utf8_lossy(&encode.stderr));
    assert_eq!(fs::read(&input).expect("read source"), payload);

    let inspect = invoke(&["inspect", frame.to_str().expect("UTF-8 frame path")]);
    assert!(
        inspect.status.success(),
        "{}",
        String::from_utf8_lossy(&inspect.stderr)
    );
    let inspection = String::from_utf8(inspect.stdout).expect("inspect output is UTF-8");
    assert!(inspection.contains("version=1"));
    assert!(inspection.contains("payload_bytes=8193"));

    let decode = invoke(&[
        "decode",
        frame.to_str().expect("UTF-8 frame path"),
        decoded.to_str().expect("UTF-8 decoded path"),
    ]);
    assert!(decode.status.success(), "{}", String::from_utf8_lossy(&decode.stderr));
    assert_eq!(fs::read(&decoded).expect("read decoded output"), payload);

    let overwrite = invoke(&[
        "decode",
        frame.to_str().expect("UTF-8 frame path"),
        decoded.to_str().expect("UTF-8 decoded path"),
    ]);
    assert!(!overwrite.status.success());
    assert_eq!(fs::read(&decoded).expect("read preserved output"), payload);
}

#[test]
fn malformed_frames_and_decode_limits_never_publish_output() {
    let dir = TestDir::new();
    let malformed = dir.path("malformed.c1nx");
    let malformed_output = dir.path("malformed.bin");
    fs::write(&malformed, b"not a C1NX frame").expect("write malformed frame");

    let malformed_result = invoke(&[
        "decode",
        malformed.to_str().expect("UTF-8 malformed path"),
        malformed_output.to_str().expect("UTF-8 output path"),
    ]);
    assert!(!malformed_result.status.success());
    assert!(!malformed_output.exists());

    let input = dir.path("source.bin");
    let frame = dir.path("valid.c1nx");
    let limited_output = dir.path("limited.bin");
    fs::write(&input, b"payload larger than limit").expect("write source");
    let encode = invoke(&[
        "encode",
        input.to_str().expect("UTF-8 input path"),
        frame.to_str().expect("UTF-8 frame path"),
    ]);
    assert!(encode.status.success());

    let limited = invoke(&[
        "decode",
        frame.to_str().expect("UTF-8 frame path"),
        limited_output.to_str().expect("UTF-8 output path"),
        "--max-output-bytes",
        "4",
    ]);
    assert!(!limited.status.success());
    assert!(!limited_output.exists());
}

#[test]
fn invalid_arguments_return_a_failure_exit_code() {
    assert!(!invoke(&[]).status.success());
    assert!(!invoke(&["encode"]).status.success());
}

#[cfg(feature = "streaming-zstd")]
#[test]
fn streaming_round_trips_empty_and_multibuffer_files() {
    let dir = TestDir::new();
    let version = invoke(&["--version"]);
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap();
    assert!(version.contains("experimental streaming-zstd: linked libzstd "));
    for (index, len) in [0, 9 * 1024 * 1024 + 17].into_iter().enumerate() {
        let input = dir.path(&format!("source-{index}.bin"));
        let compressed = dir.path(&format!("source-{index}.zst"));
        let output = dir.path(&format!("restored-{index}.bin"));
        let payload: Vec<u8> = (0..=255).cycle().take(len).collect();
        fs::write(&input, &payload).unwrap();
        let result = invoke(&["stream-compress", input.to_str().unwrap(), compressed.to_str().unwrap()]);
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        assert_eq!(fs::read(&input).unwrap(), payload);
        let limit = len.to_string();
        let result = invoke(&[
            "stream-decompress", compressed.to_str().unwrap(), output.to_str().unwrap(),
            "--max-output-bytes", &limit,
        ]);
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        assert_eq!(fs::read(&output).unwrap(), payload);
        assert!(!invoke(&[
            "stream-compress", input.to_str().unwrap(), compressed.to_str().unwrap(),
        ]).status.success());
        assert!(!invoke(&[
            "stream-decompress", compressed.to_str().unwrap(), output.to_str().unwrap(),
        ]).status.success());
        assert_eq!(fs::read(&output).unwrap(), payload);
    }
}

#[cfg(feature = "streaming-zstd")]
#[test]
fn streaming_rejects_corruption_truncation_and_limits_without_publishing() {
    let dir = TestDir::new();
    let input = dir.path("source.bin");
    let compressed = dir.path("source.zst");
    let payload = vec![42; 1024 * 1024];
    fs::write(&input, &payload).unwrap();
    let result = invoke(&["stream-compress", input.to_str().unwrap(), compressed.to_str().unwrap()]);
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let output = dir.path("limited.bin");
    assert!(!invoke(&[
        "stream-decompress", compressed.to_str().unwrap(), output.to_str().unwrap(),
        "--max-output-bytes", "1023",
    ]).status.success());
    assert!(!output.exists());
    let encoded = fs::read(&compressed).unwrap();
    let mut corrupt = encoded.clone();
    *corrupt.last_mut().unwrap() ^= 1;
    let mut truncated = encoded.clone();
    truncated.pop();
    for (index, bytes) in [corrupt, truncated, Vec::new(), b"invalid".to_vec()].into_iter().enumerate() {
        let invalid = dir.path(&format!("invalid-{index}.zst"));
        let output = dir.path(&format!("invalid-{index}.bin"));
        fs::write(&invalid, bytes).unwrap();
        assert!(!invoke(&[
            "stream-decompress", invalid.to_str().unwrap(), output.to_str().unwrap(),
        ]).status.success());
        assert!(!output.exists());
    }
    assert_eq!(fs::read(&input).unwrap(), payload);
    assert_eq!(fs::read(&compressed).unwrap(), encoded);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 6);
}

#[cfg(not(feature = "streaming-zstd"))]
#[test]
fn default_build_does_not_enable_native_streaming() {
    assert!(!invoke(&["stream-compress", "input.bin", "output.zst"]).status.success());
    assert!(!invoke(&["stream-decompress", "input.zst", "output.bin"]).status.success());
}
