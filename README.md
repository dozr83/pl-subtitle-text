# pl-subtitle-text

Chinese version: [README.zh-CN.md](README.zh-CN.md)

Repository: <https://github.com/dozr83/pl-subtitle-text>

A small pure-Rust crate for subtitle text helpers, SRT parsing, and
sample-based language classification.

It does three things:

- text helpers: Han/CJK detection, CJK removal, whitespace normalization,
  short Chinese glosses, and pause character counting;
- SRT parsing: turn an `.srt` file into blocks or millisecond cues;
- language classification: decide whether a small subtitle sample looks
  English-only, bilingual, without English, or unknown.

It does not parse ASS files. ASS overlay text is generated in `pl-mpv-ipc`;
ASS playback is handled by mpv/libass.

## Scope

- Decode one UTF-8 code point from a byte slice.
- Test whether a character is Han or CJK.
- Remove CJK characters, remove CJK lines, or keep CJK text only.
- Normalize ASCII whitespace.
- Extract a short Han gloss from a longer Chinese explanation.
- Count pause characters according to the existing timing rules.
- Parse SRT timecodes into seconds.
- Parse an SRT file into `SrtBlock` or millisecond `SrtCue` values.
- Clean subtitle text: strip `{...}` and `<...>` tags, handle `\N`.
- Classify a subtitle text sample into four language buckets.
- Read only the SRT file path passed by the caller; no application path
  discovery.

## Non-goals

- No ASS parsing. There is no ASS file parser in this crate.
- No ASS overlay layout or tag generation; that stays in `pl-mpv-ipc`.
- No external `.ass` discovery.
- No whole-track language scan. The input is a sample; the result is a sample
  classification.
- No subtitle duration analysis, character counting for timing, word
  statistics, or vocabulary workflow.
- No reading or normalizing metadata languages such as `eng`, `chi`, or `und`.
- No default subtitle selection.
- No `zh_sid` Chinese/English pairing.
- No final `sid` / `secondary-sid` switching.
- No application data-root or video-to-SRT path resolution.
- No UI, logging, configuration, or path resolution.
- No automatic removal of ASS tags beyond the small SRT text cleanup helpers.

## Dependency

```toml
[dependencies]
pl-subtitle-text = { git = "https://github.com/dozr83/pl-subtitle-text.git" }
```

## Public API

The crate root exposes SRT parsing, text helpers, and language classification:

```rust
/// One parsed SRT block.
#[derive(Clone, Debug, PartialEq)]
pub struct SrtBlock {
    pub index: String,    // SRT index line
    pub timecode: String, // raw timecode line
    pub start: f64,       // seconds
    pub end: f64,         // seconds
    pub text: String,     // subtitle text, lines joined with `\n`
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
pub fn parse_timecode(s: &str) -> f64;

/// Parse an SRT file into blocks.
/// Supports UTF-8, GB18030, UTF-16 BOM, and normalizes newlines.
/// Returns None when the file cannot be read.
pub fn parse_file(path: &str) -> Option<Vec<SrtBlock>>;

/// Parse an SRT file into millisecond cues.
pub fn parse_file_ms(path: &str) -> Option<Vec<SrtCue>>;

/// Clean subtitle text for display:
/// strip `{...}` and `<...>` tags, convert `\N` / `\n` to a newline.
pub fn clean_text(raw: &str) -> String;

/// Clean subtitle text for counting/analysis:
/// strip paired `{...}` and `<...>` tags, join lines with spaces,
/// and collapse whitespace.
pub fn plain_text(raw: &str) -> String;

/// Decode one UTF-8 code point from the start of `bytes`.
/// Returns `(code_point, byte_len)`; an invalid or truncated sequence
/// returns the first byte and length 1.
pub fn decode_utf8(bytes: &[u8]) -> (u32, usize);

/// Han characters only: U+4E00..=U+9FFF and U+3400..=U+4DBF.
/// Excludes CJK punctuation and full-width symbols.
pub fn is_han(c: char) -> bool;

/// Broad CJK test: Han, kana, CJK punctuation, full-width forms,
/// and CJK extension blocks.
pub fn is_cjk(c: char) -> bool;

/// Remove CJK code points; keep all other bytes unchanged.
pub fn remove_cjk(bytes: &[u8]) -> Vec<u8>;

/// Drop lines containing CJK; if a dropped line also contains ASCII letters,
/// fall back to per-character removal. Whitespace is normalized afterward.
pub fn remove_cjk_lines(text: &[u8]) -> Vec<u8>;

/// Keep CJK lines only; mixed CJK/English input falls back to character-level
/// filtering. Whitespace is normalized afterward.
pub fn keep_cjk_only(text: &[u8]) -> Vec<u8>;

/// Trim ASCII whitespace and collapse internal runs to one space.
pub fn normalize_ws(s: &[u8]) -> Vec<u8>;

/// Return the first run of Han characters as a short gloss.
/// If a full-width `）` exists, start after it. If no Han is found,
/// return the trimmed original input.
pub fn short_zh(zh: &str) -> String;

/// Count letters/digits for pause timing.
pub fn count_chars(text: &str) -> i32;

/// Language classification for a subtitle text sample.
///
/// This is a sample classification, not a whole-track conclusion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedLang {
    /// At least 80% of the sample lines are English-only lines.
    EnglishOnly,
    /// The sample has English but does not reach the English-only threshold.
    /// This includes mixed Chinese/English lines.
    Bilingual,
    /// No ASCII English letters, but at least one CJK character exists.
    NoEnglish,
    /// Empty sample, or neither English nor CJK was found.
    Unknown,
}

/// Classify a slice of cleaned subtitle lines.
pub fn classify_lines(lines: &[String]) -> DetectedLang;
```

## SRT parsing

`SrtBlock` keeps the raw SRT shape: index, timecode, start, end, and text.
`SrtCue` is the millisecond form used by the app.

`parse_timecode` accepts both comma and dot after the seconds field:

```text
00:00:01,250 -> 1.25
00:00:01.250 -> 1.25
```

`parse_file` reads the file, handles UTF-8, GB18030, and UTF-16 BOM, then
parses blocks. Blocks with fewer than three non-empty lines or an invalid
timecode are skipped. The text lines are joined with `\n`.

`parse_file_ms` is the same parse with `start_ms` / `end_ms` rounded from
seconds.

The parser is the existing hand-written SRT parser, not a third-party
subtitle parser. It does not resolve application data paths; the caller passes
the file path. `SrtCue` does not contain the app-specific `english` field;
English derivation stays in the application.

`match_block` is not included because it currently has no production call.
`resolve_srt_from_video` is not included because it contains application path
rules.

## Subtitle text cleanup

`clean_text` is for display. It removes matched `{...}` and `<...>` regions and
converts `\N` or `\n` to a newline. It preserves line breaks.

`plain_text` is for counting and analysis. It removes paired `{...}` and
`<...>` regions, joins multiple lines with spaces, and collapses whitespace.

These helpers clean subtitle text; they do not parse ASS files and do not
generate ASS tags.

## Text helpers

### Han versus CJK

`is_han` only matches Han characters. `is_cjk` is broader and also matches
kana, CJK punctuation, full-width forms, and extension blocks.

To test whether a whole string contains Han characters:

```rust
use pl_subtitle_text::is_han;

let has_han = "hello 你好".chars().any(is_han);
assert!(has_han);
```

Do not use `is_han` when the question is "does this contain any CJK
character?"; use `is_cjk` for that.

### Removing CJK

`remove_cjk` works on bytes and removes CJK code points while preserving all
other bytes. It does not normalize whitespace.

`remove_cjk_lines` is line-based:

- a line without CJK is kept;
- a line with CJK and no ASCII letters is dropped;
- if a dropped line also contains ASCII letters, the whole text falls back to
  per-character removal;
- whitespace is normalized at the end.

`keep_cjk_only` is the mirror operation. It keeps CJK lines and drops lines
without CJK. Mixed CJK/English input falls back to character-level filtering.

The byte-slice signatures are kept because these functions are ports of the
existing C behavior. Normal Rust callers can pass `text.as_bytes()`.

### Whitespace, glosses, and pause counting

`normalize_ws` trims ASCII whitespace and collapses internal ASCII whitespace
runs to one space.

`short_zh` returns the first Han run, used for short subtitle glosses. It skips
everything up to the first full-width `）` when present, and returns the
trimmed original input when there is no Han character.

`count_chars` normalizes full-width brackets, strips `[..]` annotations, and
counts only ASCII letters and digits. English tokenization for word lookup is
not part of this crate; it lives in the internal `pl-known-words` crate.

## Language classification

Each sample line is classified as:

- English-only: has ASCII letters and no CJK;
- mixed: has ASCII letters and CJK;
- CJK-only: has CJK and no ASCII letters;
- neutral: neither, such as an empty line, digits, or punctuation.

The sample result is:

1. Empty input: `Unknown`.
2. English-only lines are **80% or more** of all lines: `EnglishOnly`.
3. Otherwise, if there is at least one English-only or mixed line: `Bilingual`.
4. Otherwise, if there is at least one CJK character: `NoEnglish`.
5. Otherwise: `Unknown`.

Important:

- `EnglishOnly` means "at least 80% of this sample is English-only", not
  "the whole subtitle track is English".
- Digits and punctuation do not count as English.
- CJK uses the broad `is_cjk` range. `NoEnglish` means "no ASCII English",
  not "definitely Chinese"; kana and CJK punctuation also fall into this bucket.
- The 80% threshold is fixed to preserve the existing behavior.

## Examples

```rust
use pl_subtitle_text::{classify_lines, DetectedLang};

assert_eq!(classify_lines(&[]), DetectedLang::Unknown);

assert_eq!(
    classify_lines(&["Hello".into(), "OK".into()]),
    DetectedLang::EnglishOnly
);

assert_eq!(
    classify_lines(&["Hello".into(), "你好".into()]),
    DetectedLang::Bilingual
);

assert_eq!(
    classify_lines(&["Hello 你好".into()]),
    DetectedLang::Bilingual
);

assert_eq!(
    classify_lines(&["你好".into(), "世界".into()]),
    DetectedLang::NoEnglish
);

assert_eq!(
    classify_lines(&["123".into(), "!!!".into()]),
    DetectedLang::Unknown
);
```

## Sampling limit

The crate only sees the lines the caller provides.

- Three lines produce a three-line sample classification.
- Full subtitle cues produce a full-cue classification.
- Do not display `EnglishOnly` as "this track is English".
- In UI, describe the result as a preview sample: English-leaning, bilingual,
  no English, or unknown.

## Migration

SRT parsing moves from:

- `plcore/src/service/common/srt_util.rs`

Subtitle cleanup moves from:

- `MePlayer/src-tauri/src/subtitle_source/subtitle_utils.rs` (`clean_text`)
- `plcore/src/service/common/srt_analyze.rs` (`plaintext` -> `plain_text`)

Text helpers move from:

- `plcore/src/service/common/string_util.rs`

Language classification moves from:

- `pl-mpv-ipc/src/subtitle.rs`

Migration mapping:

- `SrtBlock`, `SrtCue`, `parse_timecode`, `parse_file`, and `parse_file_ms`
  move as the SRT module.
- `clean_text` and `plain_text` move as subtitle cleanup helpers.
- `DetectedLang` moves unchanged.
- `content_detected` becomes `classify_lines`.
- `is_cjk` becomes a public predicate; the classifier keeps the same broad
  range.
- `is_han`, `remove_cjk`, `remove_cjk_lines`, `keep_cjk_only`, `normalize_ws`,
  `short_zh`, and `decode_utf8` move as text helpers.
- `count_chars` moves from `plcore` pause timing into this crate.

Stays in the application or domain crates:

- `SrtCue.english`
- `english_only`
- `match_block` until it has a production caller
- `resolve_srt_from_video`
- `srt_analyze`
- English tokenization (`tokens`) in `pl-known-words`
- `default_rank`
- `candidate_zh_score`
- `zh_sid`
- `apply_final_selection`
- subtitle ordering and final switching
- any UI display

Stays in `pl-mpv-ipc`:

- `probe_embedded`
- `preview_lines`
- `SubtitleCandidate`
- `declared_lang` stored as-is
- mpv connection, commands, and property access
- `AssText`, `SubtitleLayout`, and ASS overlay generation

## Status

The crate now contains the moved text helpers, SRT parser, subtitle cleanup, and
sample language classifier. `plcore`, `pl-mpv-ipc`, and MePlayer call the new
crate.

The migration is behavior-preserving: the SRT parser, the four-value algorithm,
and the 80% threshold are unchanged.
