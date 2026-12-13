//! Character and string helpers moved from `plcore::service::common`.

/// Decode one UTF-8 code point, returning `(code_point, byte_len)`.
///
/// Invalid leading bytes, invalid continuation bytes, and truncated sequences
/// pass through as a single byte, matching the existing C behavior.
pub fn decode_utf8(bytes: &[u8]) -> (u32, usize) {
    if bytes.is_empty() {
        return (0, 0);
    }
    let b0 = bytes[0];
    if b0 < 0x80 {
        return (b0 as u32, 1);
    }
    let seq_len = if (b0 & 0xE0) == 0xC0 {
        2
    } else if (b0 & 0xF0) == 0xE0 {
        3
    } else if (b0 & 0xF8) == 0xF0 {
        4
    } else {
        1
    };
    if bytes.len() < seq_len {
        return (b0 as u32, 1);
    }
    let mut cp = (b0 & (0x3F_u8 >> (seq_len - 1))) as u32;
    for i in 1..seq_len {
        let b = bytes[i];
        if (b & 0xC0) != 0x80 {
            return (b0 as u32, 1);
        }
        cp = (cp << 6) | ((b & 0x3F) as u32);
    }
    (cp, seq_len)
}

/// Remove the CJK ranges used by the existing text cleanup path.
///
/// This is intentionally narrower than [`is_cjk`]: it keeps the ranges from
/// `strutil.c` and leaves kana untouched.
pub fn remove_cjk(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let (cp, seq_len) = decode_utf8(&bytes[i..]);
        if !is_cjk_cp(cp) {
            out.extend_from_slice(&bytes[i..i + seq_len]);
        }
        i += seq_len;
    }
    out
}

/// Pure ASCII whitespace check.
pub fn is_ascii_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// Trim leading/trailing ASCII whitespace and return a slice.
pub fn trim_bytes(s: &[u8]) -> &[u8] {
    let mut start = 0;
    while start < s.len() && is_ascii_space(s[start]) {
        start += 1;
    }
    let mut end = s.len();
    while end > start && is_ascii_space(s[end - 1]) {
        end -= 1;
    }
    &s[start..end]
}

/// Trim leading/trailing ASCII whitespace.
pub fn trim(s: &str) -> &str {
    let b = trim_bytes(s.as_bytes());
    std::str::from_utf8(b).unwrap_or("")
}

/// Normalize CRLF and lone CR to LF.
pub fn normalize_newlines(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' {
            out.push(b'\n');
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 1;
            }
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    out
}

/// Split normalized text into blocks on `"\n\n"`.
pub fn split_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let b = text.as_bytes();
    let mut p = 0usize;
    while p < b.len() {
        while p < b.len() && b[p] == b'\n' {
            p += 1;
        }
        if p >= b.len() {
            break;
        }
        let mut end = b.len();
        let mut i = p;
        while i + 1 < b.len() {
            if b[i] == b'\n' && b[i + 1] == b'\n' {
                end = i;
                break;
            }
            i += 1;
        }
        let t = trim(&text[p..end]);
        if !t.is_empty() {
            blocks.push(t.to_string());
        }
        p = end;
    }
    blocks
}

/// Han characters only (excludes CJK punctuation and full-width symbols).
pub fn is_han(c: char) -> bool {
    matches!(c, '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}')
}

/// Broad CJK test used by subtitle language classification.
pub fn is_cjk(c: char) -> bool {
    matches!(c as u32,
        0x2E80..=0x2FFF | 0x3000..=0x303F | 0x3040..=0x30FF
        | 0x3100..=0x31FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF
        | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF
        | 0x20000..=0x2FA1F)
}

/// Narrow CJK ranges used by the existing removal helpers.
fn is_cjk_cp(cp: u32) -> bool {
    (0x4E00..=0x9FFF).contains(&cp)
        || (0x3400..=0x4DBF).contains(&cp)
        || (0x3000..=0x303F).contains(&cp)
        || (0xFF00..=0xFFEF).contains(&cp)
}

/// First Han run as a short gloss, retaining senses joined by `；`.
pub fn short_zh(zh: &str) -> String {
    let s = match zh.find('）') {
        Some(i) => &zh[i + '）'.len_utf8()..],
        None => zh,
    };
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if is_han(c) {
            out.push(c);
        } else if !out.is_empty() {
            let another_sense = chars.peek().map(|next| is_han(*next)).unwrap_or(false);
            if c == '；' && another_sense {
                out.push(c);
            } else {
                break;
            }
        }
    }
    if out.is_empty() {
        zh.trim().to_string()
    } else {
        out
    }
}

fn has_ascii_letter(s: &[u8]) -> bool {
    s.iter().any(|&c| c.is_ascii_alphabetic())
}

fn has_cjk(s: &[u8]) -> bool {
    let mut i = 0;
    while i < s.len() {
        let (cp, seq) = decode_utf8(&s[i..]);
        if is_cjk_cp(cp) {
            return true;
        }
        i += seq;
    }
    false
}

fn remove_cjk_by_char(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let (cp, seq) = decode_utf8(&s[i..]);
        if s[i] == b'\n' {
            out.push(b' ');
        } else if !is_cjk_cp(cp) {
            out.extend_from_slice(&s[i..i + seq]);
        }
        i += seq;
    }
    out
}

/// Collapse whitespace: trim start, collapse runs to one space, trim end.
pub fn normalize_ws(s: &[u8]) -> Vec<u8> {
    let mut i = 0;
    while i < s.len() && is_ascii_space(s[i]) {
        i += 1;
    }
    let mut out = Vec::with_capacity(s.len());
    let mut in_space = false;
    while i < s.len() {
        if is_ascii_space(s[i]) {
            in_space = true;
        } else {
            if in_space {
                out.push(b' ');
                in_space = false;
            }
            out.push(s[i]);
        }
        i += 1;
    }
    out
}

/// Prefer dropping whole CJK lines; mixed CJK/English lines fall back to
/// per-character removal. Whitespace is normalized afterward.
pub fn remove_cjk_lines(text: &[u8]) -> Vec<u8> {
    let mut kept: Vec<&[u8]> = Vec::new();
    let mut fallback = false;
    let mut p = 0usize;
    while p < text.len() && !fallback {
        while p < text.len() && text[p] == b'\n' {
            p += 1;
        }
        if p >= text.len() {
            break;
        }
        let eol = text[p..].iter().position(|&b| b == b'\n').map(|off| p + off);
        let line_end = eol.unwrap_or(text.len());
        let line = &text[p..line_end];
        let mut ls = p;
        while ls < text.len() && is_ascii_space(text[ls]) {
            ls += 1;
        }
        if ls == text.len() {
            p = eol.map(|e| e + 1).unwrap_or(text.len());
            continue;
        }
        if has_cjk(line) {
            if has_ascii_letter(line) {
                fallback = true;
                break;
            }
        } else {
            kept.push(line);
        }
        p = eol.map(|e| e + 1).unwrap_or(text.len());
    }

    if !fallback {
        let mut joined = Vec::new();
        for (i, k) in kept.iter().enumerate() {
            if i > 0 {
                joined.push(b' ');
            }
            joined.extend_from_slice(k);
        }
        return normalize_ws(&joined);
    }
    normalize_ws(&remove_cjk_by_char(text))
}

/// Keep CJK lines only; mixed CJK/English lines fall back to character-level
/// filtering. Whitespace is normalized afterward.
pub fn keep_cjk_only(text: &[u8]) -> Vec<u8> {
    let mut kept: Vec<&[u8]> = Vec::new();
    let mut fallback = false;
    let mut p = 0usize;
    while p < text.len() && !fallback {
        while p < text.len() && text[p] == b'\n' {
            p += 1;
        }
        if p >= text.len() {
            break;
        }
        let eol = text[p..].iter().position(|&b| b == b'\n').map(|off| p + off);
        let line_end = eol.unwrap_or(text.len());
        let line = &text[p..line_end];
        let mut ls = p;
        while ls < text.len() && is_ascii_space(text[ls]) {
            ls += 1;
        }
        if ls == text.len() {
            p = eol.map(|e| e + 1).unwrap_or(text.len());
            continue;
        }
        if has_cjk(line) {
            if has_ascii_letter(line) {
                fallback = true;
                break;
            }
            kept.push(line);
        }
        p = eol.map(|e| e + 1).unwrap_or(text.len());
    }

    if !fallback {
        let mut joined = Vec::new();
        for (i, k) in kept.iter().enumerate() {
            if i > 0 {
                joined.push(b' ');
            }
            joined.extend_from_slice(k);
        }
        return normalize_ws(&joined);
    }
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        let (cp, seq) = decode_utf8(&text[i..]);
        if text[i] == b'\n' || is_ascii_space(text[i]) {
            out.push(b' ');
        } else if is_cjk_cp(cp) {
            out.extend_from_slice(&text[i..i + seq]);
        } else if cp < 0x80 {
            if !(cp as u8).is_ascii_alphanumeric() {
                out.push(text[i]);
            }
        } else {
            out.extend_from_slice(&text[i..i + seq]);
        }
        i += seq;
    }
    normalize_ws(&out)
}

/// Count English letters and digits for pause timing:
/// normalize full-width ［］ → strip [..] annotations → count only [a-zA-Z0-9].
pub fn count_chars(text: &str) -> i32 {
    let b = text.as_bytes();

    // Normalize full-width brackets (U+FF3D ］ / U+FF3B ［).
    let mut norm: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == 0xEF
            && i + 2 < b.len()
            && b[i + 1] == 0xBC
            && (b[i + 2] == 0xBD || b[i + 2] == 0xBB)
        {
            norm.push(if b[i + 2] == 0xBD { b']' } else { b'[' });
            i += 3;
            continue;
        }
        norm.push(b[i]);
        i += 1;
    }

    // Strip [..] annotations; a [ without a matching ] is kept.
    let mut clean: Vec<u8> = Vec::with_capacity(norm.len());
    i = 0;
    while i < norm.len() {
        if norm[i] == b'[' {
            if let Some(rel) = norm[i + 1..].iter().position(|&c| c == b']') {
                i = i + 1 + rel + 1;
                continue;
            }
        }
        clean.push(norm[i]);
        i += 1;
    }

    clean.iter().filter(|c| c.is_ascii_alphanumeric()).count() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[u8]) -> &str {
        std::str::from_utf8(v).unwrap()
    }

    #[test]
    fn decode_utf8_edges() {
        assert_eq!(decode_utf8(b"a"), (97, 1));
        assert_eq!(decode_utf8("中".as_bytes()), (0x4E2D, 3));
        assert_eq!(decode_utf8(&[0xE4, 0xB8]), (0xE4, 1));
        assert_eq!(decode_utf8(b""), (0, 0));
    }

    #[test]
    fn normalize_ws_collapses() {
        assert_eq!(s(&normalize_ws(b"  a \t\n b  ")), "a b");
        assert_eq!(s(&normalize_ws(b"")), "");
    }

    #[test]
    fn remove_cjk_lines_by_line() {
        assert_eq!(
            s(&remove_cjk_lines("你好世界\nhello world".as_bytes())),
            "hello world"
        );
        assert_eq!(
            s(&remove_cjk_lines("hello 你好\nworld".as_bytes())),
            "hello world"
        );
    }

    #[test]
    fn keep_cjk_only_lines() {
        assert_eq!(
            s(&keep_cjk_only("hello world\n你好\n世界".as_bytes())),
            "你好 世界"
        );
    }

    #[test]
    fn han_and_cjk_are_different() {
        assert!(is_han('你'));
        assert!(!is_han('，'));
        assert!(is_cjk('，'));
        assert!(is_cjk('あ'));
    }

    #[test]
    fn short_zh_keeps_semicolon_separated_senses() {
        assert_eq!(short_zh("（正式）你好，欢迎"), "你好");
        assert_eq!(short_zh("a. 学习；刻意的"), "学习；刻意的");
        assert_eq!(short_zh("hello"), "hello");
    }

    #[test]
    fn count_chars_matches_pause_timing() {
        assert_eq!(count_chars("Hello World"), 10);
        assert_eq!(count_chars("[laughing] Hello"), 5);
        assert_eq!(count_chars("［sigh］abc123"), 6);
        assert_eq!(count_chars("你好 abc"), 3);
    }

}
