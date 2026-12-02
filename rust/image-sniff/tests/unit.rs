//! Hand-written typed tests for the `&[u8]` sniffing domain — edge cases
//! the recorded corpus under-covers (VP8X/VP8L bit packing, JPEG segment
//! walk, ascii high-bit masking).

use image_sniff_rs::{ImageDimensions, ImageFormat, sniff_image_dimensions, sniff_image_format};

fn dim(w: u32, h: u32) -> Option<ImageDimensions> {
    Some(ImageDimensions { width: w, height: h })
}

#[test]
fn empty_and_tiny_inputs() {
    assert_eq!(sniff_image_format(&[]), None);
    assert_eq!(sniff_image_format(&[0x89]), None);
    assert_eq!(sniff_image_format(&[0xff, 0xd8]), None); // len < 3
    assert_eq!(sniff_image_dimensions(&[]), None);
    assert_eq!(sniff_image_dimensions(&[0xff, 0xd8, 0xff]), None);
}

#[test]
fn png_signature_and_dimensions() {
    // Signature + IHDR width/height at offsets 16/20 (big-endian u32).
    let mut png = vec![0u8; 24];
    png[0..4].copy_from_slice(&[0x89, 0x50, 0x4e, 0x47]);
    png[16..20].copy_from_slice(&640u32.to_be_bytes());
    png[20..24].copy_from_slice(&480u32.to_be_bytes());
    assert_eq!(sniff_image_format(&png), Some(ImageFormat::Png));
    assert_eq!(sniff_image_dimensions(&png), dim(640, 480));
    // Too short for dimensions but still a format hit? len 8..23 → format
    // yes (≥8 signature), dimensions no (<24).
    assert_eq!(sniff_image_format(&png[..8]), Some(ImageFormat::Png));
    assert_eq!(sniff_image_dimensions(&png[..23]), None);
}

#[test]
fn gif_magic_and_dimensions() {
    // "GIF89a" + LSD width/height little-endian at 6/8.
    let mut gif = b"GIF89a".to_vec();
    gif.extend_from_slice(&320u16.to_le_bytes());
    gif.extend_from_slice(&200u16.to_le_bytes());
    assert_eq!(sniff_image_format(&gif), Some(ImageFormat::Gif));
    assert_eq!(sniff_image_dimensions(&gif), dim(320, 200));
    // High-bit bytes in the magic region are masked by ascii decode.
    let mut weird = vec![0xc7, 0xc9, 0xc6]; // & 0x7f → "GIF"
    weird.extend_from_slice(&[0u8; 7]);
    assert_eq!(sniff_image_format(&weird), Some(ImageFormat::Gif));
}

#[test]
fn jpeg_dimensions_walk() {
    // SOI + APP0 segment (len 4) + SOF0 with height/width.
    let mut jpg = vec![0xff, 0xd8];
    jpg.extend_from_slice(&[0xff, 0xe0, 0x00, 0x04, 0x00, 0x00]); // APP0, skip 2+4
    jpg.extend_from_slice(&[0xff, 0xc0, 0x00, 0x11, 0x08]); // SOF0, len 17, precision 8
    jpg.extend_from_slice(&480u16.to_be_bytes()); // height at offset+5
    jpg.extend_from_slice(&640u16.to_be_bytes()); // width  at offset+7
    jpg.extend_from_slice(&[0u8; 10]);
    assert_eq!(sniff_image_format(&jpg), Some(ImageFormat::Jpeg));
    assert_eq!(sniff_image_dimensions(&jpg), dim(640, 480));
    // Truncated before SOF → format still jpeg, dimensions None.
    assert_eq!(sniff_image_format(&jpg[..4]), Some(ImageFormat::Jpeg));
    assert_eq!(sniff_image_dimensions(&jpg[..4]), None);
}

#[test]
fn webp_vp8x_vp8l() {
    // RIFF....WEBPVP8X + 24-bit LE packed width-1/height-1 at 24..30.
    let mut vp8x = b"RIFF\x00\x00\x00\x00WEBPVP8X".to_vec();
    vp8x.extend_from_slice(&[0u8; 8]); // chunk payload to offset 24
    // bytes 24..27 = w-1 LE24, 27..30 = h-1 LE24 → w=1000, h=500
    vp8x.extend_from_slice(&[999u32.to_le_bytes()[0], 999u32.to_le_bytes()[1], 999u32.to_le_bytes()[2], 499u32.to_le_bytes()[0], 499u32.to_le_bytes()[1], 499u32.to_le_bytes()[2]]);
    assert_eq!(sniff_image_format(&vp8x), Some(ImageFormat::Webp));
    assert_eq!(sniff_image_dimensions(&vp8x), dim(1000, 500));

    // VP8L: signature byte 0x2f at 20, bits at 21..25.
    let mut vp8l = b"RIFF\x00\x00\x00\x00WEBPVP8L".to_vec();
    vp8l.extend_from_slice(&[0u8; 4]);
    vp8l.push(0x2f);
    // bits: width-1 in low 14 bits, height-1 in bits 14..28.
    let w = 640u32 - 1;
    let h = 480u32 - 1;
    let bits = w | (h << 14);
    vp8l.extend_from_slice(&bits.to_le_bytes());
    vp8l.extend_from_slice(&[0u8; 5]); // outer guard needs len ≥ 30
    assert_eq!(sniff_image_dimensions(&vp8l), dim(640, 480));
}

#[test]
fn webp_vp8_lossy() {
    let mut vp8 = b"RIFF\x00\x00\x00\x00WEBPVP8 ".to_vec();
    vp8.extend_from_slice(&[0u8; 10]); // to offset 26
    vp8.extend_from_slice(&(0x1234u16 | 0x4000).to_le_bytes()); // w & 0x3fff
    vp8.extend_from_slice(&(0x0fffu16).to_le_bytes());
    assert_eq!(sniff_image_dimensions(&vp8), dim(0x1234, 0x0fff));
}

#[test]
fn unknown_data() {
    assert_eq!(sniff_image_format(b"not an image at all"), None);
    assert_eq!(sniff_image_dimensions(b"not an image at all"), None);
}
