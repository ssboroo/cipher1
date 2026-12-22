//! Bounded-memory streaming I/O for very large files.
//!
//! These APIs operate on Read/Write streams and never collect the whole input
//! or output in memory. File callers should write to a temporary file and
//! atomically rename it only after success: errors can leave partial output.
use std::io::{self, Read, Write};

/// Fixed transfer buffer. The codec also maintains its own bounded working state.
pub const STREAM_BUFFER_BYTES: usize = 8 * 1024 * 1024;

/// Reject streams declaring decoder windows larger than 128 MiB.
const MAX_DECODER_WINDOW_LOG: u32 = 27;

/// Report the version of the actually linked Zstandard codec.
pub fn linked_zstd_version() -> u32 {
    zstd::zstd_safe::version_number()
}

/// Byte counts use u64 so accounting is not limited by process address space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamStats {
    pub input_bytes: u64,
    pub output_bytes: u64,
}

fn checked_count(total: u64, count: usize) -> io::Result<u64> {
    total.checked_add(count as u64).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "stream byte count overflow")
    })
}

struct CountingWriter<W> {
    inner: W,
    bytes: u64,
}

impl<W: Write> Write for CountingWriter<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let written = self.inner.write(bytes)?;
        self.bytes = checked_count(self.bytes, written)?;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

struct CountingReader<R> {
    inner: R,
    bytes: u64,
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let read = self.inner.read(bytes)?;
        self.bytes = checked_count(self.bytes, read)?;
        Ok(read)
    }
}

/// Compress an arbitrarily long stream as one checksummed Zstandard frame.
///
/// workers=0 selects single-threaded mode. Nonzero workers require the
/// zstd-mt feature. Compression level follows libzstd (0 selects its default).
#[cfg(feature = "zstd")]
pub fn compress_zstd<R: Read, W: Write>(
    mut input: R,
    output: W,
    level: i32,
    workers: u32,
) -> io::Result<(W, StreamStats)> {
    let counted_output = CountingWriter { inner: output, bytes: 0 };
    let mut encoder = zstd::stream::write::Encoder::new(counted_output, level)?;
    encoder.include_checksum(true)?;
    #[cfg(feature = "zstd-mt")]
    if workers > 0 {
        encoder.multithread(workers)?;
    }
    #[cfg(not(feature = "zstd-mt"))]
    if workers > 0 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "nonzero worker count requires the zstd-mt feature",
        ));
    }

    let mut buffer = vec![0_u8; STREAM_BUFFER_BYTES];
    let mut input_bytes = 0_u64;
    loop {
        let count = input.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        encoder.write_all(&buffer[..count])?;
        input_bytes = checked_count(input_bytes, count)?;
    }
    let output = encoder.finish()?;
    let stats = StreamStats { input_bytes, output_bytes: output.bytes };
    Ok((output.inner, stats))
}

/// Decompress without buffering the decoded file in memory.
///
/// The configured limit is enforced before each write. On limit or decode
/// failure, the output writer may contain a prefix and must be discarded.
#[cfg(feature = "zstd")]
pub fn decompress_zstd<R: Read, W: Write>(
    input: R,
    mut output: W,
    max_output_bytes: u64,
) -> io::Result<(W, StreamStats)> {
    let mut counted_input = CountingReader { inner: input, bytes: 0 };
    let mut buffer = vec![0_u8; STREAM_BUFFER_BYTES];
    let mut output_bytes = 0_u64;
    {
        let mut decoder = zstd::stream::read::Decoder::new(&mut counted_input)?;
        decoder.window_log_max(MAX_DECODER_WINDOW_LOG)?;
        loop {
            let count = decoder.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            let next = checked_count(output_bytes, count)?;
            if next > max_output_bytes {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "decompressed output exceeds configured byte limit",
                ));
            }
            output.write_all(&buffer[..count])?;
            output_bytes = next;
        }
    }
    if counted_input.bytes == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "empty compressed stream"));
    }
    output.flush()?;
    Ok((output, StreamStats { input_bytes: counted_input.bytes, output_bytes }))
}

#[cfg(all(test, feature = "zstd"))]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn zstd_stream_round_trip_with_bounded_buffers() {
        let original = b"CIPHER-1 streaming file pipeline ".repeat(100_000);
        let (compressed, encoded_stats) =
            compress_zstd(Cursor::new(original.clone()), Vec::new(), 1, 0).unwrap();
        assert_eq!(encoded_stats.input_bytes, original.len() as u64);
        assert!(encoded_stats.output_bytes > 0);
        assert!(!compressed.is_empty());

        let compressed_len = compressed.len() as u64;
        let (decoded, decoded_stats) =
            decompress_zstd(Cursor::new(compressed), Vec::new(), original.len() as u64).unwrap();
        assert_eq!(decoded, original);
        assert_eq!(decoded_stats.output_bytes, decoded.len() as u64);
        assert_eq!(decoded_stats.input_bytes, compressed_len);
    }

    #[test]
    fn zstd_stream_rejects_output_limit() {
        let original = vec![0x5a; 1024 * 1024];
        let (compressed, _) =
            compress_zstd(Cursor::new(original), Vec::new(), 1, 0).unwrap();
        let error = decompress_zstd(Cursor::new(compressed), Vec::new(), 1024).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}
