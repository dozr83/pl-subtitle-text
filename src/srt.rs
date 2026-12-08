//! SRT parsing and subtitle text cleanup, moved from `plcore` and MePlayer.

use crate::text::{normalize_newlines, split_blocks, trim};

/// One parsed SRT block.
#[derive(Clone, Debug, PartialEq)]
pub struct SrtBlock {
    pub index: String,
    pub timecode: String,
    pub start: f64,
    pub end: f64,
    pub text: String,
}

/// One parsed SRT cue with millisecond timestamps.
#[derive(Clone, Debug, PartialEq)]
pub struct SrtCue {
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

/// Parse `HH:MM:SS,mmm` or `HH:MM:SS.mmm` into seconds.
/// Returns -1.0 when the input is invalid.
pub fn parse_timecode(s: &str) -> f64 {
    let s = trim(s);
    let bytes = s.as_bytes();
    let mut vals = [0i64; 4];
    let mut idx = 0usize;
    for (k, slot) in vals.iter_mut().enumerate() {
        let start = idx;
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            idx += 1;
        }
        if idx == start {
            return -1.0;
        }
        let v = std::str::from_utf8(&bytes[start..idx])
            .ok()
            .and_then(|t| t.parse::<i64>().ok());
        *slot = match v {
            Some(v) => v,
            None => return -1.0,
        };
        if k < 3 {
            let ok = idx < bytes.len()
                && if k < 2 {
                    bytes[idx] == b':'
                } else {
                    matches!(bytes[idx], b',' | b'.')
                };
            if !ok {
                return -1.0;
            }
            idx += 1;
        }
    }
    vals[0] as f64 * 3600.0
        + vals[1] as f64 * 60.0
        + vals[2] as f64
        + vals[3] as f64 / 1000.0
}

/// Parse a `HH:MM:SS,mmm --> HH:MM:SS,mmm` line.
pub fn parse_range_line(line: &str) -> Option<(f64, f64)> {
    let arrow = line.find("-->")?;
    let a = trim(&line[..arrow]);
    let b = trim(&line[arrow + 3..]);
    let s = parse_timecode(a);
    let e = parse_timecode(b);
    if s < 0.0 || e < 0.0 {
        return None;
    }
    Some((s, e))
}

/// Read a subtitle file as text.
///
/// Prefers UTF-8; falls back to GB18030; supports UTF-16 BOM; strips a UTF-8
/// BOM and normalizes newlines to `\n`.
pub fn read_text(path: &str) -> Option<String> {
    let mut data = std::fs::read(path).ok()?;
    if data.len() >= 2 && data[0] == 0xFF && data[1] == 0xFE {
        let units: Vec<u16> = data[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return Some(normalize_newlines_str(&String::from_utf16_lossy(&units)));
    }
    if data.len() >= 2 && data[0] == 0xFE && data[1] == 0xFF {
        let units: Vec<u16> = data[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return Some(normalize_newlines_str(&String::from_utf16_lossy(&units)));
    }
    if data.len() >= 3 && data[0] == 0xEF && data[1] == 0xBB && data[2] == 0xBF {
        data.drain(0..3);
    }
    let normalized = normalize_newlines(&data);
    if let Ok(s) = String::from_utf8(normalized.clone()) {
        return Some(s);
    }
    let (cow, _, _) = encoding_rs::GB18030.decode(&normalized);
    Some(cow.into_owned())
}

fn normalize_newlines_str(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// Parse an SRT file into blocks.
pub fn parse_file(path: &str) -> Option<Vec<SrtBlock>> {
    let text = read_text(path)?;
    let blocks = split_blocks(&text);
    let mut out = Vec::new();
    for blk in blocks {
        let lines: Vec<&str> = blk
            .split('\n')
            .map(trim)
            .filter(|l| !l.is_empty())
            .collect();
        if lines.len() >= 3 {
            if let Some((s, e)) = parse_range_line(lines[1]) {
                let mut t = String::new();
                for (k, line) in lines.iter().enumerate().skip(2) {
                    if k > 2 {
                        t.push('\n');
                    }
                    t.push_str(line);
                }
                out.push(SrtBlock {
                    index: lines[0].to_string(),
                    timecode: lines[1].to_string(),
                    start: s,
                    end: e,
                    text: t,
                });
            }
        }
    }
    Some(out)
}

/// Parse an SRT file into millisecond cues.
pub fn parse_file_ms(path: &str) -> Option<Vec<SrtCue>> {
    let blocks = parse_file(path)?;
    Some(
        blocks
            .into_iter()
            .map(|b| SrtCue {
                start_ms: (b.start * 1000.0).round() as i64,
                end_ms: (b.end * 1000.0).round() as i64,
                text: b.text,
            })
            .collect(),
    )
}

/// Clean subtitle text for display: strip `{...}`, `<...>`, and handle `\N`.
pub fn clean_text(raw: &str) -> String {
    let mut out = String::new();
    let mut in_brace = false;
    let mut in_tag = false;
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '{' => in_brace = true,
            '}' if in_brace => in_brace = false,
            '<' if !in_brace => in_tag = true,
            '>' if in_tag => in_tag = false,
            '\\' if !in_brace && !in_tag => {
                if matches!(chars.peek(), Some('N') | Some('n')) {
                    chars.next();
                    out.push('\n');
                } else {
                    out.push(' ');
                }
            }
            _ if in_brace || in_tag => {}
            _ => out.push(ch),
        }
    }
    out
}

/// Clean subtitle text for counting/analysis: strip paired tags, join lines,
/// and collapse whitespace.
pub fn plain_text(text: &str) -> String {
    let mut s = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            if let Some(rel) = bytes[i + 1..].iter().position(|&c| c == b'}') {
                i = i + 1 + rel + 1;
                continue;
            }
        }
        s.push(bytes[i] as char);
        i += 1;
    }

    let mut out = String::with_capacity(s.len());
    let sb = s.as_bytes();
    i = 0;
    while i < sb.len() {
        if sb[i] == b'<' {
            if let Some(rel) = sb[i + 1..].iter().position(|&c| c == b'>') {
                i = i + 1 + rel + 1;
                continue;
            }
        }
        out.push(sb[i] as char);
        i += 1;
    }

    out.split_whitespace().collect::<Vec<&str>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_timecode_accepts_comma_and_dot() {
        assert!((parse_timecode("00:00:01,250") - 1.25).abs() < 1e-9);
        assert!((parse_timecode("00:00:01.250") - 1.25).abs() < 1e-9);
        assert_eq!(parse_timecode("bad"), -1.0);
    }

    #[test]
    fn parse_file_skips_bad_blocks() {
        let mut p = std::env::temp_dir();
        p.push(format!("pl_subtitle_text_test_{}.srt", std::process::id()));
        let path = p.to_string_lossy().into_owned();
        std::fs::write(
            &path,
            "1\n00:00:01,000 --> 00:00:02,000\nhello world\n\n\
             bad block without range\n\n\
             3\n00:00:03,000 --> 00:00:04,000\nmulti\nline text\n",
        )
        .unwrap();
        let v = parse_file(&path).unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].index, "1");
        assert!((v[0].start - 1.0).abs() < 1e-9);
        assert_eq!(v[1].text, "multi\nline text");
        assert!(parse_file("/nonexistent/x.srt").is_none());
    }

    #[test]
    fn clean_text_strips_tags_and_handles_newlines() {
        assert_eq!(clean_text("{\\an8}<i>Hello</i>\\Nworld"), "Hello\nworld");
    }

    #[test]
    fn plain_text_joins_lines() {
        assert_eq!(plain_text("{\\an8}<i>Hello</i>   <b>world</b>"), "Hello world");
        assert_eq!(plain_text("line1\nline2"), "line1 line2");
    }
}
