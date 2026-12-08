//! Subtitle text helpers, SRT parsing, and sample-based language classification.

mod lang;
mod srt;
mod text;

pub use lang::{classify_lines, DetectedLang};
pub use srt::{
    clean_text, parse_file, parse_file_ms, parse_range_line, parse_timecode, plain_text,
    read_text, SrtBlock, SrtCue,
};
pub use text::{
    count_chars, decode_utf8, is_ascii_space, is_cjk, is_han, keep_cjk_only, normalize_newlines,
    normalize_ws, remove_cjk, remove_cjk_lines, short_zh, split_blocks, trim, trim_bytes,
};
