//! Tiny PNG writer (RGB, no filters) for the cloud recognisers.
use crate::ports::Image;

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend(kind);
    out.extend(data);
    let crc = crc32(&out[start..]);
    out.extend(crc.to_be_bytes());
}

pub fn encode(img: &Image) -> Vec<u8> {
    let mut rows = Vec::with_capacity((img.width as usize * 3 + 1) * img.height as usize);
    for row in img.bgra.chunks_exact(img.width.max(1) as usize * 4) {
        rows.push(0);
        rows.extend(row.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0]]));
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = Vec::new();
    head.extend(img.width.to_be_bytes());
    head.extend(img.height.to_be_bytes());
    head.extend([8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    chunk(&mut out, b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&rows, 4));
    chunk(&mut out, b"IEND", &[]);
    out
}
/// The checksum PNG and zip files share.
pub fn crc32(data: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let (mut t, mut i) = ([0u32; 256], 0);
        while i < 256 {
            let (mut c, mut k) = (i as u32, 0);
            while k < 8 {
                c = if c & 1 == 1 { c >> 1 ^ 0xEDB88320 } else { c >> 1 };
                k += 1;
            }
            t[i] = c;
            i += 1;
        }
        t
    };
    !data.iter().fold(!0u32, |c, b| c >> 8 ^ TABLE[(c as u8 ^ b) as usize])
}
