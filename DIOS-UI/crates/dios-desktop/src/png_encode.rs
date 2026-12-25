//! Minimal zero-dependency RGBA8 PNG encoder for headless `dios-desktop --render-dir`.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Write raw `RGBA8` pixels (`width * height * 4` bytes) to a PNG file.
pub fn save_rgba_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> std::io::Result<()> {
    let expected = (width as usize) * (height as usize) * 4;
    if rgba.len() != expected {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("expected {expected} RGBA bytes, got {}", rgba.len()),
        ));
    }

    let file = File::create(path)?;
    let mut w = BufWriter::new(file);

    // PNG signature
    w.write_all(&[137, 80, 78, 71, 13, 10, 26, 10])?;

    // IHDR: width, height, bit_depth=8, color_type=6 (RGBA), compression=0, filter=0, interlace=0
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    write_chunk(&mut w, b"IHDR", &ihdr)?;

    // Build unfiltered PNG scanlines (filter byte 0 + RGBA row)
    let row_bytes = (width as usize) * 4;
    let mut raw = Vec::with_capacity((row_bytes + 1) * (height as usize));
    for row in rgba.chunks_exact(row_bytes) {
        raw.push(0);
        raw.extend_from_slice(row);
    }

    // Wrap raw scanlines in valid RFC 1950 zlib stream using uncompressed DEFLATE stored blocks
    let zlib_data = encode_zlib_stored(&raw);
    write_chunk(&mut w, b"IDAT", &zlib_data)?;
    write_chunk(&mut w, b"IEND", &[])?;
    w.flush()
}

fn write_chunk<W: Write>(w: &mut W, kind: &[u8; 4], data: &[u8]) -> std::io::Result<()> {
    w.write_all(&(data.len() as u32).to_be_bytes())?;
    w.write_all(kind)?;
    w.write_all(data)?;
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(kind);
    crc_input.extend_from_slice(data);
    let crc = crc32(&crc_input);
    w.write_all(&crc.to_be_bytes())
}

fn encode_zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + 64);
    // Zlib header: CMF=0x78 (DEFLATE, 32K window), FLG=0x01 (FCHECK makes 0x7801 % 31 == 0)
    out.push(0x78);
    out.push(0x01);

    let max_block = 65535usize;
    let total = raw.len();
    let mut offset = 0usize;
    while offset < total || total == 0 {
        let end = (offset + max_block).min(total);
        let len = (end - offset) as u16;
        let is_final = end == total;
        out.push(if is_final { 0x01 } else { 0x00 });
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(&raw[offset..end]);
        offset = end;
        if total == 0 {
            break;
        }
    }

    let adler = adler32(raw);
    out.extend_from_slice(&adler.to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_valid_png_signature_and_ihdr() {
        let path = std::env::temp_dir().join("dios_png_encode_test.png");
        let rgba = vec![0x16, 0x16, 0x16, 0xFF, 0x0F, 0x62, 0xFE, 0xFF];
        save_rgba_png(&path, 2, 1, &rgba).expect("write png");
        let bytes = std::fs::read(&path).expect("read png");
        let _ = std::fs::remove_file(&path);
        assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(&bytes[12..16], b"IHDR");
        assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()), 2);
        assert_eq!(u32::from_be_bytes(bytes[20..24].try_into().unwrap()), 1);
    }
}
