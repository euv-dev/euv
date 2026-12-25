pub(crate) const MAGIC_PDF: &[u8] = b"%PDF-";
pub(crate) const PREFIX_PDF: &str = "%PDF-";
pub(crate) const MAGIC_GIF87A: &[u8] = b"GIF87a";
pub(crate) const MAGIC_GIF89A: &[u8] = b"GIF89a";
pub(crate) const MAGIC_RIFF: &[u8] = b"RIFF";
pub(crate) const MAGIC_WAVE: &[u8] = b"WAVE";
pub(crate) const MAGIC_WEBP: &[u8] = b"WEBP";
pub(crate) const MAGIC_PNG: &[u8] = &[0x89, b'P', b'N', b'G'];
pub(crate) const MAGIC_BMP: &[u8] = b"BM";
pub(crate) const MAGIC_ID3: &[u8] = b"ID3";
pub(crate) const MAGIC_FTYP: &[u8] = b"ftyp";
pub(crate) const MAGIC_WAV_FMT: &[u8] = b"fmt ";
pub(crate) const MAGIC_WAV_DATA: &[u8] = b"data";
pub(crate) const BYTE_PAREN_OPEN: u8 = b'(';
pub(crate) const BYTE_PAREN_CLOSE: u8 = b')';
pub(crate) const BYTE_ANGLE_OPEN: u8 = b'<';
pub(crate) const EXT_GIF: &str = ".gif";
pub(crate) const EXT_SVG: &str = ".svg";
pub(crate) const TAG_SVG_OPEN: &str = "<svg";
pub(crate) const TAG_SVG_SPACE: &[u8] = b"<svg ";
pub(crate) const TAG_DOCTYPE_HTML: &[u8] = b"<!doctype html";
pub(crate) const TAG_HTML_OPEN: &[u8] = b"<html";
pub(crate) const TAG_ARTICLE_OPEN: &[u8] = b"<article";
pub(crate) const TAG_DIV_OPEN: &[u8] = b"<div";
pub(crate) const EXT_LIVE_BYTES: &[u8] = b".live";
pub(crate) const EXT_LIVP_BYTES: &[u8] = b".livp";
pub(crate) const EXT_MP4_BYTES: &[u8] = b".mp4";
pub(crate) const EXT_MOV_BYTES: &[u8] = b".mov";
pub(crate) const EXT_WEBM_BYTES: &[u8] = b".webm";
pub(crate) const EXT_MKV_BYTES: &[u8] = b".mkv";
pub(crate) const EXT_WAV_BYTES: &[u8] = b".wav";
pub(crate) const EXT_MP3_BYTES: &[u8] = b".mp3";
pub(crate) const EXT_AAC_BYTES: &[u8] = b".aac";
pub(crate) const EXT_OGG_BYTES: &[u8] = b".ogg";
pub(crate) const EXT_FLAC_BYTES: &[u8] = b".flac";
pub(crate) const EXT_PDF_BYTES: &[u8] = b".pdf";
pub(crate) const EXT_HTML_BYTES: &[u8] = b".html";
pub(crate) const EXT_HTM_BYTES: &[u8] = b".htm";
pub(crate) const EXT_JPG_BYTES: &[u8] = b".jpg";
pub(crate) const EXT_JPEG_BYTES: &[u8] = b".jpeg";
pub(crate) const EXT_WEBP_BYTES: &[u8] = b".webp";
pub(crate) const EXT_BMP_BYTES: &[u8] = b".bmp";
pub(crate) const EXT_HEIC_BYTES: &[u8] = b".heic";
pub(crate) const EXT_HEIF_BYTES: &[u8] = b".heif";
pub(crate) const EXT_AVIF_BYTES: &[u8] = b".avif";
pub(crate) const HTML_TAG_SCRIPT: &[u8] = b"script";
pub(crate) const HTML_TAG_STYLE: &[u8] = b"style";
pub(crate) const HTML_TAG_CLOSE_SCRIPT: &[u8] = b"/script";
pub(crate) const HTML_TAG_CLOSE_STYLE: &[u8] = b"/style";
pub(crate) const HTML_TAG_TITLE: &[u8] = b"title";
pub(crate) const HTML_TAG_CLOSE_TITLE: &[u8] = b"/title";
pub(crate) const HTML_TAG_HR: &[u8] = b"hr";
pub(crate) const HTML_TAG_IMG: &[u8] = b"img";
pub(crate) const HTML_TAG_H1: &[u8] = b"h1";
pub(crate) const HTML_TAG_H2: &[u8] = b"h2";
pub(crate) const HTML_TAG_H3: &[u8] = b"h3";
pub(crate) const HTML_TAG_BLOCKQUOTE: &[u8] = b"blockquote";
pub(crate) const HTML_TAG_PRE: &[u8] = b"pre";
pub(crate) const HTML_TAG_CODE: &[u8] = b"code";
pub(crate) const HTML_TAG_LI: &[u8] = b"li";
pub(crate) const HTML_TAG_A_SPACE: &[u8] = b"a ";
pub(crate) const HTML_TAG_A: &[u8] = b"a";
pub(crate) const HTML_TAG_P_SPACE: &[u8] = b"p ";
pub(crate) const HTML_TAG_P: &[u8] = b"p";
pub(crate) const HTML_TAG_CLOSE_PREFIX: &[u8] = b"/";
/// Format badge string for decoded PNG images.
pub(crate) const FORMAT_LABEL_PNG: &str = "PNG";
/// Format badge string for decoded JPEG images.
pub(crate) const FORMAT_LABEL_JPEG: &str = "JPEG";
/// Format badge string for decoded HDR images.
pub(crate) const FORMAT_LABEL_HDR: &str = "HDR";
/// Format badge string for decoded WebP images.
pub(crate) const FORMAT_LABEL_WEBP: &str = "WEBP";
/// WAV format tag for uncompressed linear PCM.
pub(crate) const WAV_FORMAT_PCM: u16 = 0x0001;
/// WAV format tag for IEEE 754 32-bit floating-point PCM.
pub(crate) const WAV_FORMAT_IEEE_FLOAT: u16 = 0x0003;
/// WAV format tag for ITU-T G.711 A-Law compressed audio.
pub(crate) const WAV_FORMAT_ALAW: u16 = 0x0006;
/// WAV format tag for ITU-T G.711 Mu-Law compressed audio.
pub(crate) const WAV_FORMAT_MULAW: u16 = 0x0007;
/// WAV format tag for Microsoft/DVI IMA-ADPCM 4-bit compressed audio.
pub(crate) const WAV_FORMAT_IMA_ADPCM: u16 = 0x0011;
/// Standard IMA-ADPCM 89-entry quantization step table.
pub(crate) const IMA_ADPCM_STEP_TABLE: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];
/// Standard IMA-ADPCM 16-entry nibble index adjustment table.
pub(crate) const IMA_ADPCM_INDEX_TABLE: [i32; 16] =
    [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8];
/// Error string when WAV audio format or bit depth is unsupported.
pub(crate) const ERR_WAV_UNSUPPORTED: &str =
    "unsupported WAV audio format (expected PCM 8/16-bit, Float32, Mu-Law, A-Law, or IMA-ADPCM)";
/// Error string when image bytes cannot be decoded by any supported raster codec.
pub(crate) const ERR_DECODE_IMAGE_UNSUPPORTED: &str = "unsupported image payload";
/// Error string when a BMP payload is truncated or has overflowing dimensions.
pub(crate) const ERR_BMP_TRUNCATED: &str = "truncated BMP pixel payload";
