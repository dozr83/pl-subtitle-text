# pl-subtitle-text

[English](README.md) | 简体中文

仓库地址：<https://github.com/dozr83/pl-subtitle-text>

一个用于字幕文本工具、SRT 解析和基于样本的语言判断的小型纯 Rust crate。

它做三类事：

- 文本工具：判断汉字/CJK、去 CJK、空白归一化、提取中文短释义、暂停字符计数；
- SRT 解析：把 `.srt` 文件解析成块或毫秒 cue；
- 语言判断：判断一小段字幕样本更像纯英文、中英双语、没有英文，还是判断不出来。

它不解析 ASS 文件。ASS 覆盖层文本由 `pl-mpv-ipc` 生成；ASS 播放由 mpv/libass 处理。

## 范围

- 从字节切片解码一个 UTF-8 码点。
- 判断一个字符是不是汉字，或是不是更宽的 CJK 字符。
- 去掉 CJK、按行去掉 CJK、只保留 CJK。
- 归一化 ASCII 空白。
- 从一段中文解释里取第一段汉字，作为字幕短释义。
- 按现有计时规则统计暂停字符数。
- 把 SRT 时间码解析成秒。
- 把 SRT 文件解析成 `SrtBlock` 或毫秒 `SrtCue`。
- 清理字幕文本：去掉 `{...}`、`<...>` 标签，处理 `\N`。
- 把一小段字幕文本样本分成四个语言类别。
- 只读取调用方传入的 SRT 文件路径，不做应用路径查找。

## 非目标

- 不解析 ASS 文件。这个 crate 里没有 ASS 文件解析器。
- 不做 ASS 覆盖层布局或标签生成；这些留在 `pl-mpv-ipc`。
- 不做外挂 `.ass` 发现。
- 不做整条字幕轨扫描。输入是样本，输出只是样本分类。
- 不做字幕时长分析、暂停计时用字符统计、词频统计、生词流程。
- 不读取或规范化元数据语言，例如 `eng`、`chi`、`und`。
- 不做默认字幕选择。
- 不做 `zh_sid` 中英配对。
- 不做最终 `sid` / `secondary-sid` 切换。
- 不做应用数据根目录或“视频路径找 SRT”的路径解析。
- 不做 UI、日志、配置、路径解析。
- 不自动清理 ASS 标签；只保留 SRT 文本清理的小工具。

## 依赖

```toml
[dependencies]
pl-subtitle-text = { git = "https://github.com/dozr83/pl-subtitle-text.git" }
```

## 公开接口

crate 根导出 SRT 解析、文本工具和语言判断：

```rust
/// 一个解析出来的 SRT 块。
#[derive(Clone, Debug, PartialEq)]
pub struct SrtBlock {
    pub index: String,    // SRT 序号行
    pub timecode: String, // 原始时间码行
    pub start: f64,       // 秒
    pub end: f64,         // 秒
    pub text: String,     // 字幕文本，多行用 `\n` 连接
}

/// 一个带毫秒时间戳的 SRT cue。
#[derive(Clone, Debug, PartialEq)]
pub struct SrtCue {
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

/// 把 `HH:MM:SS,mmm` 或 `HH:MM:SS.mmm` 解析成秒。
/// 输入非法时返回 -1.0。
pub fn parse_timecode(s: &str) -> f64;

/// 把 SRT 文件解析成块。
/// 支持 UTF-8、GB18030、UTF-16 BOM，并归一化换行。
/// 文件读不到时返回 None。
pub fn parse_file(path: &str) -> Option<Vec<SrtBlock>>;

/// 把 SRT 文件解析成毫秒 cue。
pub fn parse_file_ms(path: &str) -> Option<Vec<SrtCue>>;

/// 清理用于显示的字幕文本：
/// 去掉 `{...}` 和 `<...>` 标签，把 `\N` / `\n` 转换行。
pub fn clean_text(raw: &str) -> String;

/// 清理用于统计/分析的字幕文本：
/// 去掉成对的 `{...}` 和 `<...>` 标签，多行用空格合并，
/// 再把连续空白压成一个空格。
pub fn plain_text(raw: &str) -> String;

/// 从 bytes 开头解码一个 UTF-8 码点。
/// 返回 (码点, 字节长度)；非法或被截断的序列返回第一个字节和长度 1。
pub fn decode_utf8(bytes: &[u8]) -> (u32, usize);

/// 只判断汉字：U+4E00..=U+9FFF 和 U+3400..=U+4DBF。
/// 不包含 CJK 标点和全角符号。
pub fn is_han(c: char) -> bool;

/// 宽 CJK 判断：汉字、假名、CJK 标点、全角字符、CJK 扩展区。
pub fn is_cjk(c: char) -> bool;

/// 去掉 CJK 码点，保留其他所有字节不变。
pub fn remove_cjk(bytes: &[u8]) -> Vec<u8>;

/// 按行去掉含 CJK 的行；如果被丢掉的行里还有 ASCII 字母，
/// 回退到按字符删除。最后统一做空白归一化。
pub fn remove_cjk_lines(text: &[u8]) -> Vec<u8>;

/// 只保留含 CJK 的行；中英混排行回退到按字符过滤。
/// 最后统一做空白归一化。
pub fn keep_cjk_only(text: &[u8]) -> Vec<u8>;

/// 去掉首尾 ASCII 空白，把中间连续空白压成一个空格。
pub fn normalize_ws(s: &[u8]) -> Vec<u8>;

/// 取第一段连续汉字作为短释义。
/// 如果存在全角 `）`，从它后面开始找；没有汉字时返回去首尾空白后的原文。
pub fn short_zh(zh: &str) -> String;

/// 暂停计时用的字母/数字计数。
pub fn count_chars(text: &str) -> i32;

/// 对字幕文本样本做语言分类。
///
/// 这是样本分类，不是整条字幕轨的最终结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedLang {
    /// 样本中至少 80% 的行是纯英文行。
    EnglishOnly,
    /// 样本中有英文，但没达到纯英文阈值；包括中英混排。
    Bilingual,
    /// 样本中没有 ASCII 英文字母，但存在 CJK 字符。
    NoEnglish,
    /// 样本为空，或既没有英文也没有 CJK。
    Unknown,
}

/// 对一组已经清理好的字幕行做语言分类。
pub fn classify_lines(lines: &[String]) -> DetectedLang;
```

## SRT 解析

`SrtBlock` 保留 SRT 原始形状：序号、时间码、开始、结束、文本。
`SrtCue` 是程序使用的毫秒形式。

`parse_timecode` 同时接受秒后面的逗号和点：

```text
00:00:01,250 -> 1.25
00:00:01.250 -> 1.25
```

`parse_file` 读取文件，处理 UTF-8、GB18030、UTF-16 BOM，然后解析块。
少于三个非空行的块、时间码非法的块会跳过。文本行之间用 `\n` 连接。

`parse_file_ms` 用同一套解析，把秒四舍五入成 `start_ms` / `end_ms`。

解析器是现有的手写 SRT 解析器，不是第三方字幕解析库。它不解析应用数据路径；文件路径由调用方传入。`SrtCue` 不包含应用专用的 `english` 字段；英文字段仍在应用层生成。

`match_block` 不放进来，因为现在没有生产调用。
`resolve_srt_from_video` 不放进来，因为里面有应用路径规则。

## 字幕文本清理

`clean_text` 用于显示。它去掉成对的 `{...}` 和 `<...>` 区域，把 `\N` 或 `\n` 转换行，保留换行。

`plain_text` 用于统计和分析。它去掉成对的 `{...}` 和 `<...>` 区域，多行用空格合并，再把连续空白压成一个空格。

这两个函数只清理字幕文本；它们不解析 ASS 文件，也不生成 ASS 标签。

## 文本工具

### 汉字和 CJK 的区别

`is_han` 只匹配汉字。`is_cjk` 更宽，还包含假名、CJK 标点、全角字符和扩展区。

判断一整段文本里有没有汉字：

```rust
use pl_subtitle_text::is_han;

let has_han = "hello 你好".chars().any(is_han);
assert!(has_han);
```

如果问题是“有没有任何 CJK 字符”，不要用 `is_han`，要用 `is_cjk`。

### 去 CJK

`remove_cjk` 直接处理字节，去掉 CJK 码点，保留其他字节；它不做空白归一化。

`remove_cjk_lines` 按行处理：

- 不含 CJK 的行保留；
- 含 CJK、但不含 ASCII 字母的行丢掉；
- 如果被丢掉的行里同时有 ASCII 字母，整段回退到按字符删除；
- 最后统一做空白归一化。

`keep_cjk_only` 是反向操作：保留含 CJK 的行，丢掉不含 CJK 的行；中英混排行回退到按字符过滤。

这几个函数保留字节切片签名，是为了保持现有 C 行为。正常 Rust 调用方传 `text.as_bytes()` 即可。

### 空白、短释义、暂停计数

`normalize_ws` 去掉首尾 ASCII 空白，把中间连续的 ASCII 空白压成一个空格。

`short_zh` 取第一段连续汉字，用于字幕短释义。存在全角 `）` 时从它后面开始找；没有汉字时返回去首尾空白后的原文。

`count_chars` 先把全角方括号归一化，再去掉 `[..]` 注释，只统计 ASCII 字母和数字。英文分词不属于这个 crate，放在内部 `pl-known-words`。

## 语言判断

每一行样本先分成：

- 纯英文行：有 ASCII 字母，没有 CJK；
- 混排行：有 ASCII 字母，也有 CJK；
- 纯 CJK 行：有 CJK，没有 ASCII 字母；
- 中性行：两者都没有，例如空行、纯数字、纯符号。

汇总规则：

1. 输入为空：`Unknown`。
2. 纯英文行占全部行的 **80% 及以上**：`EnglishOnly`。
3. 否则，只要存在纯英文行或混排行：`Bilingual`。
4. 否则，只要存在 CJK 字符：`NoEnglish`。
5. 否则：`Unknown`。

注意：

- `EnglishOnly` 表示“这个样本里至少 80% 是纯英文行”，不表示整条字幕轨一定是纯英文。
- 数字和标点不算英文。
- CJK 使用宽的 `is_cjk` 范围。`NoEnglish` 表示“没有 ASCII 英文”，不表示“一定是中文”；假名和 CJK 标点也会进入这一类。
- 80% 阈值固定，迁移时不要改行为。

## 示例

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

## 采样限制

这个 crate 只看到调用方给它的行。

- 给 3 行，就是 3 行样本的分类。
- 给完整字幕，才是完整字幕的分类。
- 不要把 `EnglishOnly` 直接显示成“这轨是纯英文”。
- 界面上应写成预览采样结果：偏英文、双语、没有英文、未知。

## 迁移来源

SRT 解析从这些文件移入：

- `plcore/src/service/common/srt_util.rs`

字幕清理从这些文件移入：

- `MePlayer/src-tauri/src/subtitle_source/subtitle_utils.rs`（`clean_text`）
- `plcore/src/service/common/srt_analyze.rs`（`plaintext` 改为 `plain_text`）

文本工具从这些文件移入：

- `plcore/src/service/common/string_util.rs`

语言判断从这些文件移入：

- `pl-mpv-ipc/src/subtitle.rs`

对应关系：

- `SrtBlock`、`SrtCue`、`parse_timecode`、`parse_file`、`parse_file_ms` 作为 SRT 模块移入。
- `clean_text`、`plain_text` 作为字幕清理移入。
- `DetectedLang` 原样移入。
- `content_detected` 公开名改为 `classify_lines`。
- `is_cjk` 变成公开判断函数，语言分类继续使用同一个宽范围。
- `is_han`、`remove_cjk`、`remove_cjk_lines`、`keep_cjk_only`、`normalize_ws`、`short_zh`、`decode_utf8` 作为文本工具移入。
- `count_chars` 从 `plcore` 的暂停计时移入。

留在应用层或业务 crate：

- `SrtCue.english`
- `english_only`
- `match_block`，等它有生产调用再说
- `resolve_srt_from_video`
- `srt_analyze`
- `default_rank`
- `candidate_zh_score`
- `zh_sid`
- `apply_final_selection`
- 字幕候选排序和最终切轨
- 任何 UI 展示

留在 `pl-mpv-ipc`：

- `probe_embedded`
- `preview_lines`
- `SubtitleCandidate`
- `declared_lang` 原样保存
- mpv 连接、命令、属性读取
- `AssText`、`SubtitleLayout`、ASS 覆盖层生成

## 当前状态

crate 已经包含搬过来的文本工具、SRT 解析、字幕清理和样本语言判断。`plcore`、`pl-mpv-ipc` 和 MePlayer 已改为调用这个 crate。

迁移只做等价搬运：SRT 解析、四值算法和 80% 阈值都没有改。
