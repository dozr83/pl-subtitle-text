//! Sample-based subtitle language classification moved from `pl-mpv-ipc`.

use crate::text::is_cjk;

/// Language classification for a subtitle text sample.
///
/// This is a sample classification, not a whole-track conclusion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedLang {
    EnglishOnly,
    Bilingual,
    NoEnglish,
    Unknown,
}

/// Classify a slice of cleaned subtitle lines.
///
/// The 80% threshold and broad CJK range match the existing
/// `content_detected` implementation.
pub fn classify_lines(lines: &[String]) -> DetectedLang {
    if lines.is_empty() {
        return DetectedLang::Unknown;
    }
    let mut eng_only = 0usize;
    let mut both = 0usize;
    for text in lines {
        let has_zh = text.chars().any(is_cjk);
        let has_eng = text.chars().any(|c| c.is_ascii_alphabetic());
        if has_eng && has_zh {
            both += 1;
        } else if has_eng {
            eng_only += 1;
        }
    }
    if eng_only * 100 >= lines.len() * 80 {
        DetectedLang::EnglishOnly
    } else if eng_only + both > 0 {
        DetectedLang::Bilingual
    } else if lines.iter().any(|t| t.chars().any(is_cjk)) {
        DetectedLang::NoEnglish
    } else {
        DetectedLang::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn classification_matches_existing_behavior() {
        assert_eq!(classify_lines(&[]), DetectedLang::Unknown);
        assert_eq!(classify_lines(&lines(&["hello"])), DetectedLang::EnglishOnly);
        assert_eq!(
            classify_lines(&lines(&["hello", "你好"])),
            DetectedLang::Bilingual
        );
        assert_eq!(
            classify_lines(&lines(&["hello\n你好"])),
            DetectedLang::Bilingual
        );
        assert_eq!(classify_lines(&lines(&["你好"])), DetectedLang::NoEnglish);
        assert_eq!(classify_lines(&lines(&["123"])), DetectedLang::Unknown);
    }

    #[test]
    fn eighty_percent_is_english_only() {
        assert_eq!(
            classify_lines(&lines(&["a", "b", "c", "d", "你好"])),
            DetectedLang::EnglishOnly
        );
        assert_eq!(
            classify_lines(&lines(&["a", "b", "c", "你好", "世界"])),
            DetectedLang::Bilingual
        );
    }
}
