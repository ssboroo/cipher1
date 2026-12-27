//! Experimental native block codec, not a frozen archive format.
use std::io::{self, Read, Write};
use cipher1_core::{encode, decode_with_limits, DecodeLimits};

const BLOCK: usize = 1024 * 1024;
const MAGIC: &[u8; 8] = b"C1BL\x02\0\0\0";
fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "invalid C1 block stream") }
// Chain verified frame digests in order; the footer detects missing or reordered
// complete blocks. This is unkeyed integrity, not sender authentication.
fn chain(previous: &[u8; 32], frame: &[u8]) -> [u8; 32] {
    let mut input = [0u8; 64];
    input[..32].copy_from_slice(previous);
    input[32..].copy_from_slice(&frame[16..48]);
    let encoded = encode(&input);
    let mut next = [0u8; 32];
    next.copy_from_slice(&encoded[16..48]);
    next
}
pub fn compress(mut src: impl Read, mut dst: impl Write) -> io::Result<()> {
    dst.write_all(MAGIC)?;
    let mut digest = [0u8; 32];
    let mut buf = vec![0; BLOCK];
    loop {
        let mut n = 0;
        while n < BLOCK {
            let k = src.read(&mut buf[n..])?;
            if k == 0 { break; }
            n += k;
        }
        if n == 0 { break; }
        let mut rle = vec![1];
        let mut i = 0;
        while i < n {
            let mut run = 1;
            while run < 255 && i + run < n && buf[i] == buf[i+run] { run += 1; }
            rle.extend_from_slice(&[run as u8, buf[i]]);
            i += run;
            if rle.len() > n { break; }
        }
        let payload = if i == n && rle.len() <= n { rle } else {
            let mut raw = vec![0]; raw.extend_from_slice(&buf[..n]); raw
        };
        // Bind the declared decoded length to the integrity-protected payload.
        let mut data = (n as u32).to_le_bytes().to_vec();
        data.extend_from_slice(&payload);
        let frame = encode(&data);
        dst.write_all(&(frame.len() as u32).to_le_bytes())?;
        dst.write_all(&frame)?;
        digest = chain(&digest, &frame);
    }
    dst.write_all(&0u32.to_le_bytes())?;
    dst.write_all(&digest)
}
pub fn decompress(mut src: impl Read, mut dst: impl Write, limit: u64) -> io::Result<()> {
    let mut magic = [0;8]; src.read_exact(&mut magic)?;
    if &magic != MAGIC { return Err(invalid()); }
    let mut total = 0u64;
    let mut digest = [0u8; 32];
    loop {
        let mut size = [0;4]; src.read_exact(&mut size)?;
        let size = u32::from_le_bytes(size) as usize;
        if size == 0 {
            let mut footer = [0u8; 32];
            src.read_exact(&mut footer)?;
            if footer != digest { return Err(invalid()); }
            if src.read(&mut [0])? != 0 { return Err(invalid()); }
            return Ok(());
        }
        if !(53..=BLOCK+53).contains(&size) { return Err(invalid()); }
        let mut frame = vec![0;size]; src.read_exact(&mut frame)?;
        let decoded = decode_with_limits(&frame, DecodeLimits { max_payload_len: BLOCK+5 }).map_err(|_| invalid())?;
        digest = chain(&digest, &frame);
        let data = decoded.payload;
        if data.len() < 5 { return Err(invalid()); }
        let n = u32::from_le_bytes(data[..4].try_into().map_err(|_| invalid())?) as usize;
        if n == 0 || n > BLOCK { return Err(invalid()); }
        total = total.checked_add(n as u64).filter(|v| *v <= limit).ok_or_else(invalid)?;
        let body = &data[5..];
        match data[4] {
            0 if body.len() == n => dst.write_all(body)?,
            1 if body.len()%2 == 0 => {
                let mut out = Vec::with_capacity(n);
                for pair in body.chunks_exact(2) {
                    let count = pair[0] as usize;
                    if count == 0 || count > n-out.len() { return Err(invalid()); }
                    out.resize(out.len()+count,pair[1]);
                }
                if out.len()!=n { return Err(invalid()); }
                dst.write_all(&out)?;
            }
            _ => return Err(invalid()),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_removed_and_reordered_blocks() {
        let mut data = vec![42; BLOCK];
        data.extend_from_slice(&[7; 17]);
        let mut packed = Vec::new();
        compress(&data[..], &mut packed).unwrap();
        let first = 12 + u32::from_le_bytes(packed[8..12].try_into().unwrap()) as usize;
        let second = first + 4 + u32::from_le_bytes(packed[first..first+4].try_into().unwrap()) as usize;
        let mut removed = packed[..8].to_vec();
        removed.extend_from_slice(&packed[first..]);
        assert!(decompress(&removed[..], io::sink(), u64::MAX).is_err());
        let mut swapped = packed[..8].to_vec();
        swapped.extend_from_slice(&packed[first..second]);
        swapped.extend_from_slice(&packed[8..first]);
        swapped.extend_from_slice(&packed[second..]);
        assert!(decompress(&swapped[..], io::sink(), u64::MAX).is_err());
    }
    // Valid outer checksums must not bypass semantic validation of a block.
    fn stream_with_payload(payload: &[u8]) -> Vec<u8> {
        let frame = encode(payload);
        let mut stream = MAGIC.to_vec();
        stream.extend_from_slice(&(frame.len() as u32).to_le_bytes());
        stream.extend_from_slice(&frame);
        stream.extend_from_slice(&0u32.to_le_bytes());
        stream.extend_from_slice(&chain(&[0; 32], &frame));
        stream
    }

    #[test]
    fn rejects_semantically_invalid_blocks_with_valid_checksums() {
        let cases: &[&[u8]] = &[
            &[0, 0, 0, 0, 0],       // zero decoded length
            &[1, 0, 16, 0, 0],      // decoded length above block limit
            &[1, 0, 0, 0, 2, 42],   // unknown method
            &[2, 0, 0, 0, 0, 42],   // short raw block
            &[1, 0, 0, 0, 0, 42, 7], // long raw block
            &[1, 0, 0, 0, 1, 1],    // incomplete RLE pair
            &[1, 0, 0, 0, 1, 0, 7], // zero RLE run
            &[1, 0, 0, 0, 1, 2, 7], // RLE expansion exceeds length
            &[2, 0, 0, 0, 1, 1, 7], // RLE expansion below length
        ];
        for payload in cases {
            let stream = stream_with_payload(payload);
            let mut output = Vec::new();
            assert!(decompress(&stream[..], &mut output, u64::MAX).is_err());
            assert!(output.is_empty());
        }
    }

    #[test]
    fn rejects_oversized_frame_before_reading_body() {
        let mut stream = MAGIC.to_vec();
        stream.extend_from_slice(&u32::MAX.to_le_bytes());
        let error = decompress(&stream[..], io::sink(), u64::MAX).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn every_truncated_prefix_is_rejected() {
        let mut packed = Vec::new();
        compress(&b"native block test"[..], &mut packed).unwrap();
        for end in 0..packed.len() {
            assert!(decompress(&packed[..end], io::sink(), 1024).is_err(),
                "accepted truncated prefix of length {end}");
        }
    }

    #[test]
    fn every_single_bit_mutation_is_rejected() {
        let mut packed = Vec::new();
        compress(&b"native block test"[..], &mut packed).unwrap();
        for index in 0..packed.len() {
            for bit in 0..8 {
                packed[index] ^= 1 << bit;
                assert!(decompress(&packed[..], io::sink(), 1024).is_err(),
                    "accepted mutation at byte {index}, bit {bit}");
                packed[index] ^= 1 << bit;
            }
        }
    }

    // Exercise arbitrary short inputs and mutations without unbounded output.
    // This deterministic smoke test is not a substitute for coverage-guided fuzzing.
    #[test]
    fn native_decoder_mutation_smoke() {
        let mut seed = 0x12345678u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as usize
        };
        let mut packed = Vec::new();
        compress(&b"native decoder mutation seed"[..], &mut packed).unwrap();
        for i in 0..2048 {
            let mut input = if i % 2 == 0 {
                (0..(next() % 256)).map(|_| next() as u8).collect::<Vec<_>>()
            } else {
                packed.clone()
            };
            if !input.is_empty() {
                for _ in 0..(1 + next() % 8) {
                    let index = next() % input.len();
                    input[index] ^= 1 << (next() % 8);
                }
            }
            let mut output = Vec::new();
            let _ = decompress(&input[..], &mut output, 4096);
            assert!(output.len() <= 4096);
        }
    }

    #[test]
    fn roundtrip_and_limits() {
        for data in [vec![], vec![42; BLOCK+17], (0..BLOCK).map(|i| (i%251) as u8).collect()] {
            let mut packed = Vec::new();
            compress(&data[..], &mut packed).unwrap();
            let mut out = Vec::new();
            decompress(&packed[..], &mut out, data.len() as u64).unwrap();
            assert_eq!(data,out);
            if !data.is_empty() { assert!(decompress(&packed[..],io::sink(),data.len() as u64-1).is_err()); }
            assert!(decompress(&packed[..packed.len()-1],io::sink(),u64::MAX).is_err());
            if !data.is_empty() {
                let mut corrupt = packed.clone();
                corrupt[16] ^= 1;
                assert!(decompress(&corrupt[..], io::sink(), u64::MAX).is_err());
            }
            packed.push(1);
            assert!(decompress(&packed[..],io::sink(),u64::MAX).is_err());
        }
    }
}
