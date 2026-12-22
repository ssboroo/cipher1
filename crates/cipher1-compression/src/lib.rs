#![forbid(unsafe_code)]

//! Measured, lossless codec selection for CIPHER-1.
//!
//! The engine deliberately keeps codec implementations behind a small backend
//! interface. Selection uses measurements collected on the current machine and
//! a caller-provided representative sample; it never claims one codec is
//! universally fastest.

use std::time::Instant;

const MIB: f64 = 1024.0 * 1024.0;

/// Built-in codec identifiers stored in an encoded block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodecId {
    Identity,
    Narf,
    Lz4,
    Zstd,
}

/// The optimization objective used by the measured planner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptimizationGoal {
    /// Prefer the best measured minimum of encode and decode throughput.
    Speed,
    /// Balance throughput against the measured encoded-size ratio.
    Balanced,
    /// Prefer the smallest measured representation; throughput breaks ties.
    Density,
}

/// A self-describing in-memory result. A stable on-disk C1NX block format is
/// intentionally not implied by this Rust struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedBlock {
    pub codec: CodecId,
    pub original_len: usize,
    pub payload: Vec<u8>,
}

/// Measurements from one calibration sample on the current machine.
#[derive(Debug, Clone, PartialEq)]
pub struct BackendMeasurement {
    pub codec: CodecId,
    pub sample_bytes: usize,
    pub encoded_bytes: usize,
    pub encoded_ratio: f64,
    pub encode_mib_per_second: f64,
    pub decode_mib_per_second: f64,
    pub iterations: usize,
}

/// Errors are explicit so callers can enforce limits before allocating output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompressionError {
    EmptyCalibrationSample,
    ZeroIterations,
    InputTooLarge,
    InvalidFrame,
    OutputLimitExceeded { declared: usize, limit: usize },
    BackendUnavailable(CodecId),
    BackendFailure(String),
    OutputLengthMismatch { expected: usize, actual: usize },
}

impl std::fmt::Display for CompressionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyCalibrationSample => write!(f, "calibration sample must not be empty"),
            Self::ZeroIterations => write!(f, "calibration iterations must be greater than zero"),
            Self::InputTooLarge => write!(f, "input exceeds the codec's supported size"),
            Self::InvalidFrame => write!(f, "compressed frame is invalid or truncated"),
            Self::OutputLimitExceeded { declared, limit } => {
                write!(f, "declared output {declared} exceeds limit {limit}")
            }
            Self::BackendUnavailable(codec) => write!(f, "codec backend {codec:?} is unavailable"),
            Self::BackendFailure(message) => write!(f, "codec backend failed: {message}"),
            Self::OutputLengthMismatch { expected, actual } => {
                write!(f, "decoded length {actual} does not match expected length {expected}")
            }
        }
    }
}

impl std::error::Error for CompressionError {}

/// Implement this trait to add a codec without changing the planner.
pub trait CodecBackend: Send + Sync {
    fn id(&self) -> CodecId;
    fn compress(&self, input: &[u8]) -> Result<Vec<u8>, CompressionError>;
    fn decompress(
        &self,
        input: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CompressionError>;
}

struct IdentityBackend;

impl CodecBackend for IdentityBackend {
    fn id(&self) -> CodecId {
        CodecId::Identity
    }

    fn compress(&self, input: &[u8]) -> Result<Vec<u8>, CompressionError> {
        Ok(input.to_vec())
    }

    fn decompress(
        &self,
        input: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CompressionError> {
        if input.len() > max_output_bytes {
            return Err(CompressionError::OutputLimitExceeded {
                declared: input.len(),
                limit: max_output_bytes,
            });
        }
        Ok(input.to_vec())
    }
}

/// Existing NARF v3 reversible preprocessing transform from the research core.
/// This backend is measured like every other codec; it is never assumed to win.
struct NarfBackend;

impl CodecBackend for NarfBackend {
    fn id(&self) -> CodecId {
        CodecId::Narf
    }

    fn compress(&self, input: &[u8]) -> Result<Vec<u8>, CompressionError> {
        Ok(nexus_transform::encode(input))
    }

    fn decompress(
        &self,
        input: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CompressionError> {
        if input.starts_with(b"NXAR") && input.len() >= 17 {
            let declared_bytes: [u8; 8] = input[7..15]
                .try_into()
                .map_err(|_| CompressionError::InvalidFrame)?;
            let declared_u64 = u64::from_be_bytes(declared_bytes);
            let declared = usize::try_from(declared_u64).unwrap_or(usize::MAX);
            if declared > max_output_bytes {
                return Err(CompressionError::OutputLimitExceeded {
                    declared,
                    limit: max_output_bytes,
                });
            }
        }
        nexus_transform::decode_with_limits(
            input,
            nexus_transform::DecodeLimits { max_output_len: max_output_bytes },
        )
        .map_err(|error| CompressionError::BackendFailure(error.to_string()))
    }
}

#[cfg(feature = "lz4")]
struct Lz4Backend;

#[cfg(feature = "lz4")]
impl CodecBackend for Lz4Backend {
    fn id(&self) -> CodecId {
        CodecId::Lz4
    }

    fn compress(&self, input: &[u8]) -> Result<Vec<u8>, CompressionError> {
        if input.len() > u32::MAX as usize {
            return Err(CompressionError::InputTooLarge);
        }
        Ok(lz4_flex::compress_prepend_size(input))
    }

    fn decompress(
        &self,
        input: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CompressionError> {
        let prefix: [u8; 4] = input
            .get(..4)
            .ok_or(CompressionError::InvalidFrame)?
            .try_into()
            .map_err(|_| CompressionError::InvalidFrame)?;
        let declared = u32::from_le_bytes(prefix) as usize;
        if declared > max_output_bytes {
            return Err(CompressionError::OutputLimitExceeded {
                declared,
                limit: max_output_bytes,
            });
        }
        let decoded = lz4_flex::decompress_size_prepended(input)
            .map_err(|error| CompressionError::BackendFailure(error.to_string()))?;
        if decoded.len() != declared {
            return Err(CompressionError::OutputLengthMismatch {
                expected: declared,
                actual: decoded.len(),
            });
        }
        Ok(decoded)
    }
}

#[cfg(feature = "zstd")]
struct ZstdBackend {
    level: i32,
}

#[cfg(feature = "zstd")]
impl CodecBackend for ZstdBackend {
    fn id(&self) -> CodecId {
        CodecId::Zstd
    }

    fn compress(&self, input: &[u8]) -> Result<Vec<u8>, CompressionError> {
        zstd::bulk::compress(input, self.level)
            .map_err(|error| CompressionError::BackendFailure(error.to_string()))
    }

    fn decompress(
        &self,
        input: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CompressionError> {
        zstd::bulk::decompress(input, max_output_bytes)
            .map_err(|error| CompressionError::BackendFailure(error.to_string()))
    }
}

/// A small engine with portable defaults. Optional codec features add backends.
pub struct CompressionEngine {
    backends: Vec<Box<dyn CodecBackend>>,
    measurements: Vec<BackendMeasurement>,
}

impl Default for CompressionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl CompressionEngine {
    pub fn new() -> Self {
        let mut engine = Self {
            backends: vec![Box::new(IdentityBackend), Box::new(NarfBackend)],
            measurements: Vec::new(),
        };
        #[cfg(feature = "lz4")]
        engine.backends.push(Box::new(Lz4Backend));
        #[cfg(feature = "zstd")]
        engine.backends.push(Box::new(ZstdBackend { level: 3 }));
        engine
    }

    /// Register a custom backend. A codec identifier may be registered once.
    pub fn register_backend(
        &mut self,
        backend: Box<dyn CodecBackend>,
    ) -> Result<(), CompressionError> {
        let id = backend.id();
        if self.backends.iter().any(|existing| existing.id() == id) {
            return Err(CompressionError::BackendFailure(format!(
                "codec {id:?} is already registered"
            )));
        }
        self.backends.push(backend);
        self.measurements.retain(|measurement| measurement.codec != id);
        Ok(())
    }

    pub fn measurements(&self) -> &[BackendMeasurement] {
        &self.measurements
    }

    /// Benchmark each registered backend using a representative caller sample.
    /// Warmups are excluded; encode and decode are timed separately.
    pub fn calibrate(
        &mut self,
        sample: &[u8],
        warmups: usize,
        iterations: usize,
    ) -> Result<&[BackendMeasurement], CompressionError> {
        if sample.is_empty() {
            return Err(CompressionError::EmptyCalibrationSample);
        }
        if iterations == 0 {
            return Err(CompressionError::ZeroIterations);
        }

        let mut measured = Vec::with_capacity(self.backends.len());
        for backend in &self.backends {
            for _ in 0..warmups {
                let encoded = backend.compress(sample)?;
                let decoded = backend.decompress(&encoded, sample.len())?;
                if decoded != sample {
                    return Err(CompressionError::OutputLengthMismatch {
                        expected: sample.len(),
                        actual: decoded.len(),
                    });
                }
            }

            let encode_start = Instant::now();
            let mut encoded = Vec::new();
            for _ in 0..iterations {
                encoded = backend.compress(sample)?;
            }
            let encode_seconds = encode_start.elapsed().as_secs_f64().max(f64::MIN_POSITIVE);

            let decode_start = Instant::now();
            let mut decoded = Vec::new();
            for _ in 0..iterations {
                decoded = backend.decompress(&encoded, sample.len())?;
            }
            let decode_seconds = decode_start.elapsed().as_secs_f64().max(f64::MIN_POSITIVE);
            if decoded != sample {
                return Err(CompressionError::OutputLengthMismatch {
                    expected: sample.len(),
                    actual: decoded.len(),
                });
            }

            let total_mib = sample.len() as f64 * iterations as f64 / MIB;
            measured.push(BackendMeasurement {
                codec: backend.id(),
                sample_bytes: sample.len(),
                encoded_bytes: encoded.len(),
                encoded_ratio: encoded.len() as f64 / sample.len() as f64,
                encode_mib_per_second: total_mib / encode_seconds,
                decode_mib_per_second: total_mib / decode_seconds,
                iterations,
            });
        }

        self.measurements = measured;
        Ok(&self.measurements)
    }

    /// Choose a codec from current-machine measurements and encode one block.
    /// If compression expands the input, identity is used instead.
    pub fn compress_auto(
        &self,
        input: &[u8],
        goal: OptimizationGoal,
    ) -> Result<EncodedBlock, CompressionError> {
        let codec = self.choose_codec(goal).unwrap_or_else(|| {
            if self.backends.iter().any(|backend| backend.id() == CodecId::Lz4) {
                CodecId::Lz4
            } else {
                CodecId::Identity
            }
        });
        let codec = if codec == CodecId::Lz4 && input.len() > u32::MAX as usize {
            CodecId::Identity
        } else {
            codec
        };
        let backend = self.backend(codec)?;
        let payload = backend.compress(input)?;
        if payload.len() >= input.len() && codec != CodecId::Identity {
            return Ok(EncodedBlock {
                codec: CodecId::Identity,
                original_len: input.len(),
                payload: input.to_vec(),
            });
        }
        Ok(EncodedBlock {
            codec,
            original_len: input.len(),
            payload,
        })
    }

    /// Decode with an explicit output cap; the cap is checked before backend
    /// allocation wherever the underlying frame exposes its output length.
    pub fn decompress(
        &self,
        block: &EncodedBlock,
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, CompressionError> {
        if block.original_len > max_output_bytes {
            return Err(CompressionError::OutputLimitExceeded {
                declared: block.original_len,
                limit: max_output_bytes,
            });
        }
        let backend = self.backend(block.codec)?;
        let decoded = backend.decompress(&block.payload, max_output_bytes)?;
        if decoded.len() != block.original_len {
            return Err(CompressionError::OutputLengthMismatch {
                expected: block.original_len,
                actual: decoded.len(),
            });
        }
        Ok(decoded)
    }

    fn backend(&self, codec: CodecId) -> Result<&dyn CodecBackend, CompressionError> {
        self.backends
            .iter()
            .find(|backend| backend.id() == codec)
            .map(|backend| backend.as_ref())
            .ok_or(CompressionError::BackendUnavailable(codec))
    }

    fn choose_codec(&self, goal: OptimizationGoal) -> Option<CodecId> {
        self.measurements
            .iter()
            .filter(|measurement| {
                self.backends.iter().any(|backend| backend.id() == measurement.codec)
            })
            .max_by(|left, right| {
                let left_speed = left
                    .encode_mib_per_second
                    .min(left.decode_mib_per_second);
                let right_speed = right
                    .encode_mib_per_second
                    .min(right.decode_mib_per_second);
                let left_score = match goal {
                    OptimizationGoal::Speed => left_speed,
                    OptimizationGoal::Balanced => left_speed / left.encoded_ratio.max(f64::MIN_POSITIVE),
                    OptimizationGoal::Density => -left.encoded_ratio,
                };
                let right_score = match goal {
                    OptimizationGoal::Speed => right_speed,
                    OptimizationGoal::Balanced => right_speed / right.encoded_ratio.max(f64::MIN_POSITIVE),
                    OptimizationGoal::Density => -right.encoded_ratio,
                };
                left_score.total_cmp(&right_score)
            })
            .map(|measurement| measurement.codec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_narf_transform_is_a_measured_backend() {
        let mut engine = CompressionEngine::new();
        let input = b"narf remains part of the original CIPHER-1 research direction ".repeat(1024);
        let measurements = engine.calibrate(&input, 1, 3).unwrap();
        assert!(measurements.iter().any(|entry| entry.codec == CodecId::Narf));
        let block = engine.compress_auto(&input, OptimizationGoal::Balanced).unwrap();
        assert_eq!(engine.decompress(&block, input.len()).unwrap(), input);
    }

    #[test]
    fn narf_decoder_obeys_engine_output_limit() {
        let engine = CompressionEngine::new();
        let input = b"bounded NARF output ".repeat(100);
        let payload = nexus_transform::encode(&input);
        let block = EncodedBlock {
            codec: CodecId::Narf,
            original_len: input.len(),
            payload,
        };
        assert!(matches!(
            engine.decompress(&block, input.len() - 1),
            Err(CompressionError::OutputLimitExceeded { .. })
        ));
    }

    #[cfg(feature = "lz4")]
    #[test]
    fn lz4_round_trip_and_output_limit() {
        let engine = CompressionEngine::new();
        let input = b"cipher1 adaptive compression ".repeat(256);
        let block = engine.compress_auto(&input, OptimizationGoal::Balanced).unwrap();
        let decoded = engine.decompress(&block, input.len()).unwrap();
        assert_eq!(decoded, input);
        assert!(matches!(
            engine.decompress(&block, input.len() - 1),
            Err(CompressionError::OutputLimitExceeded { .. })
        ));
    }

    #[test]
    fn calibration_records_real_backend_measurements() {
        let mut engine = CompressionEngine::new();
        let input = b"measured codec selection must be based on observed results ".repeat(512);
        let measurements = engine.calibrate(&input, 1, 3).unwrap();
        assert!(measurements.iter().any(|entry| entry.codec == CodecId::Identity));
        #[cfg(feature = "lz4")]
        assert!(measurements.iter().any(|entry| entry.codec == CodecId::Lz4));
        assert!(measurements.iter().all(|entry| {
            entry.encode_mib_per_second.is_finite()
                && entry.decode_mib_per_second.is_finite()
                && entry.encoded_ratio > 0.0
        }));
    }

    #[test]
    fn planner_uses_measurements_and_round_trips() {
        let mut engine = CompressionEngine::new();
        let input = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".repeat(1024);
        engine.calibrate(&input, 1, 5).unwrap();
        for goal in [
            OptimizationGoal::Speed,
            OptimizationGoal::Balanced,
            OptimizationGoal::Density,
        ] {
            let block = engine.compress_auto(&input, goal).unwrap();
            assert_eq!(engine.decompress(&block, input.len()).unwrap(), input);
        }
    }

    #[cfg(feature = "lz4")]
    #[test]
    fn corrupt_lz4_prefix_is_bounded_before_decode() {
        let engine = CompressionEngine::new();
        let block = EncodedBlock {
            codec: CodecId::Lz4,
            original_len: 4096,
            payload: vec![0xff, 0xff, 0xff, 0x7f, 1, 2],
        };
        assert!(matches!(
            engine.decompress(&block, 1024),
            Err(CompressionError::OutputLimitExceeded { .. })
        ));
    }

    #[test]
    fn identity_is_always_available_without_optional_features() {
        let engine = CompressionEngine::new();
        let block = EncodedBlock {
            codec: CodecId::Identity,
            original_len: 3,
            payload: b"abc".to_vec(),
        };
        assert_eq!(engine.decompress(&block, 3).unwrap(), b"abc");
    }
}

/// Bounded-memory streaming APIs for large files.
#[cfg(feature = "zstd")]
pub mod streaming;
