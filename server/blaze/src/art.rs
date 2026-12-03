//! Placeholder pictures, drawn by this project.
//!
//! An image request must never be answered with "not found": the client then
//! falls back to a `notfound.png` its install doesn't have, builds a 0 x 0
//! texture and crashes (re_notes/fut_client.md, "Pictures").

const SIZE: usize = 256;

/// The picture for a path under the content server, if it is an image.
pub fn image(path: &str) -> Option<Vec<u8>> {
    let path = path.split('?').next().unwrap_or(path);
    let name = path.strip_prefix("/content/")?.rsplit('/').next()?.strip_suffix(".png")?;
    // Pack backgrounds are numbered by tier (shop.rs); anything else is grey.
    let (top, bottom) = match name.strip_prefix("packs_backgrounds_") {
        Some("1") => ([150, 100, 60], [70, 40, 20]),
        Some("2") => ([190, 195, 200], [90, 95, 105]),
        Some("3" | "4") => ([220, 185, 80], [115, 85, 20]),
        _ => ([90, 90, 100], [35, 35, 45]),
    };
    Some(gradient(top, bottom))
}

/// A square RGB PNG shading from `top` to `bottom`.
fn gradient(top: [usize; 3], bottom: [usize; 3]) -> Vec<u8> {
    let mut rows = Vec::with_capacity(SIZE * (1 + SIZE * 3));
    for y in 0..SIZE {
        rows.push(0); // filter: none
        let colour: [u8; 3] = std::array::from_fn(|i| ((top[i] * (SIZE - 1 - y) + bottom[i] * y) / (SIZE - 1)) as u8);
        for _ in 0..SIZE {
            rows.extend_from_slice(&colour);
        }
    }
    let mut header = Vec::new();
    header.extend_from_slice(&(SIZE as u32).to_be_bytes());
    header.extend_from_slice(&(SIZE as u32).to_be_bytes());
    header.extend_from_slice(&[8, 2, 0, 0, 0]); // 8-bit RGB, no interlace
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut png, b"IHDR", &header);
    chunk(&mut png, b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&rows, 9));
    chunk(&mut png, b"IEND", &[]);
    png
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = png.len();
    png.extend_from_slice(kind);
    png.extend_from_slice(data);
    let crc = crc32(&png[start..]);
    png.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |c, _| (c >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(c & 1)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_image_request_gets_a_whole_picture() {
        for path in [
            "/content/fut/packs/images/packs_backgrounds_1.png",
            "/content/fut/packs/images/packs_backgrounds_4.png?v=1",
            "/content/fut/items/images/anything.png",
        ] {
            let png = image(path).unwrap();
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
            assert_eq!(&png[12..24], b"IHDR\0\0\x01\0\0\0\x01\0");
            assert!(png.ends_with(b"IEND\xae\x42\x60\x82"), "{path}");
            let len = u32::from_be_bytes(png[33..37].try_into().unwrap()) as usize;
            let rows = miniz_oxide::inflate::decompress_to_vec_zlib(&png[41..41 + len]).unwrap();
            assert_eq!(rows.len(), SIZE * (1 + SIZE * 3));
            // The client registers this image cache with 0x2800.
            assert!(png.len() < 0x2800, "{} bytes", png.len());
        }
        assert!(image("/content/fut/loc/PC/icebreaker.en_us.xml").is_none());
        assert!(image("/futweb/x.png").is_none());
    }
}
