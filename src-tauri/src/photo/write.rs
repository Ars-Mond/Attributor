//! Multi-block write: duplicates the managed fields into every supported block
//! (EXIF, IPTC, XMP) and removes fields the user cleared. Unrelated EXIF and IPTC
//! tags are preserved. Persisted via `little_exif`'s `write_to_file`.

use log::{info, warn};

use little_exif::exif_tag::ExifTag;
use little_exif::exif_tag_format::Utf16String;
use little_exif::iptc::IptcData;
use little_exif::metadata::Metadata as LeMetadata;
use little_exif::xmp::XmpData;

use super::xmp::{build_xmp_packet, PNG_XMP_KEYWORD};
use super::{Metadata, Photo};

const R2: u8 = 2;
const DS_OBJECT_NAME: u8 = 5;
const DS_KEYWORDS: u8 = 25;
const DS_HEADLINE: u8 = 105;
const DS_CAPTION_ABSTRACT: u8 = 120;

pub(crate) fn save_metadata(photo: &Photo, meta: &Metadata) -> Result<(), String> {
    let path = photo.path();
    info!("save_metadata: {}", path.display());

    // The XMP of PNG and WebP files is removed first: `little_exif` keeps it when asked to clear it, and does not replace an XMP chunk it does not expect (as in a simple VP8 WebP), while the reader takes the first chunk it finds.
    if !photo.is_jpeg() {
        strip_xmp(path)?;
    }

    // Load existing metadata (streaming) so unrelated EXIF/IPTC tags are preserved.
    let mut le = LeMetadata::new_from_path(path).unwrap_or_else(|e| {
        warn!("save_metadata: parse failed, starting fresh: {e}");
        LeMetadata::new()
    });

    write_exif(&mut le, meta);
    if photo.is_jpeg() {
        write_iptc(&mut le, meta);
    }
    write_xmp(&mut le, meta);

    le.write_to_file(path).map_err(|e| e.to_string())?;
    info!("save_metadata: done → {}", path.display());
    Ok(())
}

fn has_xmp_content(m: &Metadata) -> bool {
    !m.title.is_empty() || !m.description.is_empty() || !m.keywords.is_empty() || !m.category.is_empty()
}

// ── EXIF ───────────────────────────────────────────────────────────────────

fn write_exif(le: &mut LeMetadata, m: &Metadata) {
    // title → XPTitle
    if m.title.is_empty() {
        le.remove_tag(ExifTag::XPTitle(Utf16String::from("")));
    } else {
        le.set_tag(ExifTag::XPTitle(Utf16String::from(m.title.as_str())));
    }

    // description → ImageDescription + XPSubject
    if m.description.is_empty() {
        le.remove_tag(ExifTag::ImageDescription(String::new()));
        le.remove_tag(ExifTag::XPSubject(Utf16String::from("")));
    } else {
        le.set_tag(ExifTag::ImageDescription(m.description.clone()));
        le.set_tag(ExifTag::XPSubject(Utf16String::from(m.description.as_str())));
    }

    // keywords → XPKeywords (semicolon-joined)
    if m.keywords.is_empty() {
        le.remove_tag(ExifTag::XPKeywords(Utf16String::from("")));
    } else {
        le.set_tag(ExifTag::XPKeywords(Utf16String::from(m.keywords.join(";").as_str())));
    }
}

// ── IPTC (JPEG only) ─────────────────────────────────────────────────────────

fn write_iptc(le: &mut LeMetadata, m: &Metadata) {
    // Preserve unrelated IPTC datasets: start from the existing block, drop only the
    // managed datasets, then re-add the non-empty values.
    let mut iptc = le.get_iptc().cloned().unwrap_or_else(IptcData::new);
    iptc.remove_fields(R2, DS_OBJECT_NAME);
    iptc.remove_fields(R2, DS_HEADLINE);
    iptc.remove_fields(R2, DS_CAPTION_ABSTRACT);
    iptc.remove_fields(R2, DS_KEYWORDS);

    if !m.title.is_empty() {
        iptc.set_field(R2, DS_OBJECT_NAME, m.title.as_bytes().to_vec());
        iptc.set_field(R2, DS_HEADLINE, m.title.as_bytes().to_vec());
    }
    if !m.description.is_empty() {
        iptc.set_field(R2, DS_CAPTION_ABSTRACT, m.description.as_bytes().to_vec());
    }
    for kw in &m.keywords {
        iptc.add_field(R2, DS_KEYWORDS, kw.as_bytes().to_vec());
    }

    if iptc.fields.is_empty() {
        le.clear_iptc();
    } else {
        le.set_iptc(iptc);
    }
}

// ── XMP ──────────────────────────────────────────────────────────────────────

fn write_xmp(le: &mut LeMetadata, m: &Metadata) {
    if has_xmp_content(m) {
        le.set_xmp(XmpData::from_raw(build_xmp_packet(m)));
    } else {
        le.clear_xmp();
    }
}

// ── XMP removal (PNG, WebP) ──────────────────────────────────────────────────

/// Removes every XMP container from a PNG or WebP file; other formats and files without XMP are left as they are.
fn strip_xmp(path: &std::path::Path) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if let Some(stripped) = strip_png_xmp(&bytes).or_else(|| strip_webp_xmp(&bytes)) {
        std::fs::write(path, stripped).map_err(|e| e.to_string())?;
        info!("save_metadata: removed the XMP container of {}", path.display());
    }
    Ok(())
}

const PNG_SIGNATURE: &[u8] = &[137, 80, 78, 71, 13, 10, 26, 10];

/// The PNG without its XMP `iTXt` chunks (wherever they are, also after the image data), or `None` when it is not a PNG, has none, or is malformed.
fn strip_png_xmp(bytes: &[u8]) -> Option<Vec<u8>> {
    if !bytes.starts_with(PNG_SIGNATURE) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(PNG_SIGNATURE);
    let mut pos = PNG_SIGNATURE.len();
    let mut removed = false;
    while pos < bytes.len() {
        let len = usize::try_from(u32::from_be_bytes(bytes.get(pos..pos + 4)?.try_into().ok()?)).ok()?;
        // Length, type, data and CRC.
        let end = pos.checked_add(12)?.checked_add(len)?;
        let chunk = bytes.get(pos..end)?;
        let kind = chunk.get(4..8)?;
        if kind == b"iTXt" && chunk.get(8..)?.starts_with(PNG_XMP_KEYWORD) {
            removed = true;
        } else {
            out.extend_from_slice(chunk);
        }
        pos = end;
        if kind == b"IEND" {
            out.extend_from_slice(bytes.get(pos..)?);
            break;
        }
    }
    removed.then_some(out)
}

/// The WebP without its `XMP ` chunks, with the VP8X XMP flag cleared and the RIFF size corrected, or `None` when it is not a WebP, has none, or is malformed.
fn strip_webp_xmp(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WEBP" {
        return None;
    }
    let riff_size = usize::try_from(u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?)).ok()?;
    let riff_end = riff_size.checked_add(8)?.min(bytes.len());
    let mut chunks = Vec::with_capacity(riff_end);
    let mut pos: usize = 12;
    let mut removed = false;
    let mut vp8x_at = None;
    while pos.checked_add(8)? <= riff_end {
        let fourcc = bytes.get(pos..pos + 4)?;
        let size = usize::try_from(u32::from_le_bytes(bytes.get(pos + 4..pos + 8)?.try_into().ok()?)).ok()?;
        let data_end = pos.checked_add(8)?.checked_add(size)?;
        if data_end > riff_end {
            return None;
        }
        // Chunks are padded to an even size; a missing pad byte on the last chunk is tolerated.
        let end = (data_end + (size & 1)).min(riff_end);
        if fourcc == b"XMP " {
            removed = true;
        } else {
            if fourcc == b"VP8X" {
                vp8x_at = Some(chunks.len());
            }
            chunks.extend_from_slice(bytes.get(pos..end)?);
        }
        pos = end;
    }
    if !removed {
        return None;
    }
    // The first VP8X data byte holds the feature flags; 0x04 announces XMP.
    if let Some(flags) = vp8x_at.and_then(|at: usize| chunks.get_mut(at + 8)) {
        *flags &= !0x04;
    }
    let size = u32::try_from(chunks.len().checked_add(4)?).ok()?;
    let mut out = Vec::with_capacity(chunks.len() + 12 + bytes.len().saturating_sub(riff_end));
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(b"WEBP");
    out.extend_from_slice(&chunks);
    out.extend_from_slice(bytes.get(riff_end..)?);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_chunk(kind: &[u8], data: &[u8]) -> Vec<u8> {
        let mut c = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
        c.extend_from_slice(kind);
        c.extend_from_slice(data);
        c.extend_from_slice(&[0, 0, 0, 0]);
        c
    }

    fn riff_chunk(fourcc: &[u8], data: &[u8]) -> Vec<u8> {
        let mut c = fourcc.to_vec();
        c.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
        c.extend_from_slice(data);
        if data.len() % 2 == 1 {
            c.push(0);
        }
        c
    }

    #[test]
    fn png_xmp_chunks_are_removed_wherever_they_are() {
        let mut xmp = PNG_XMP_KEYWORD.to_vec();
        xmp.extend_from_slice(b"\0\0\0\0\0<x:xmpmeta/>");
        let mut png = PNG_SIGNATURE.to_vec();
        png.extend(png_chunk(b"IHDR", &[0; 13]));
        png.extend(png_chunk(b"iTXt", &xmp));
        png.extend(png_chunk(b"IDAT", &[1, 2, 3]));
        png.extend(png_chunk(b"iTXt", &xmp));
        png.extend(png_chunk(b"tEXt", b"Comment\0kept"));
        png.extend(png_chunk(b"IEND", &[]));
        let out = strip_png_xmp(&png).unwrap();
        let mut expected = PNG_SIGNATURE.to_vec();
        expected.extend(png_chunk(b"IHDR", &[0; 13]));
        expected.extend(png_chunk(b"IDAT", &[1, 2, 3]));
        expected.extend(png_chunk(b"tEXt", b"Comment\0kept"));
        expected.extend(png_chunk(b"IEND", &[]));
        assert_eq!(out, expected);
        assert_eq!(strip_png_xmp(&out), None);
        assert_eq!(strip_png_xmp(b"not a png"), None);
    }

    #[test]
    fn webp_xmp_chunks_are_removed_and_the_header_fixed() {
        let mut body = b"WEBP".to_vec();
        body.extend(riff_chunk(b"VP8X", &[0x04 | 0x10, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
        body.extend(riff_chunk(b"VP8L", &[9, 9, 9]));
        body.extend(riff_chunk(b"XMP ", b"<x:xmpmeta/>!"));
        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
        webp.extend(body);
        let out = strip_webp_xmp(&webp).unwrap();
        assert_eq!(&out[..4], b"RIFF");
        assert_eq!(usize::try_from(u32::from_le_bytes(out[4..8].try_into().unwrap())).unwrap(), out.len() - 8);
        assert_eq!(out[20], 0x10, "the XMP flag is cleared, the alpha flag kept");
        assert!(!out.windows(4).any(|w| w == b"XMP "));
        assert!(out.windows(4).any(|w| w == b"VP8L"));
        assert_eq!(strip_webp_xmp(&out), None);
    }

    #[test]
    fn saving_empty_fields_clears_png_and_webp_files() {
        let dir = std::env::temp_dir().join(format!("attributor-strip-xmp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let images = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../test_images");
        for name in ["1662451436_803a15.png", "1662451436_e25f90.webp"] {
            let path = dir.join(name);
            std::fs::copy(images.join(name), &path).unwrap();
            let p = path.to_string_lossy().into_owned();
            let filled = Metadata {
                title: "T".into(),
                description: "D".into(),
                keywords: vec!["k".into()],
                category: "C".into(),
            };
            crate::photo::write_metadata(p.clone(), filled).unwrap();
            assert_eq!(crate::photo::read_metadata(p.clone()).unwrap().title, "T", "{name}");
            crate::photo::write_metadata(p.clone(), Metadata::default()).unwrap();
            let read = crate::photo::read_metadata(p.clone()).unwrap();
            assert!(read.title.is_empty() && read.description.is_empty() && read.keywords.is_empty() && read.category.is_empty(), "{name}: {read:?}");
            crate::photo::Photo::open(&path).unwrap().decode_image().unwrap();
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
