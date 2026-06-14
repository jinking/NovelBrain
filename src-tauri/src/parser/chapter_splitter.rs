use lazy_static::lazy_static;
use regex::Regex;
use serde::{Deserialize, Serialize};

lazy_static! {
    /// 章节标题正则规则集（按置信度从高到低排列）
    ///
    /// 共 7 级规则，覆盖常见中文小说章节格式：
    /// - 1.0: 标准「第X章/节」格式
    /// - 0.95: 带括号/书名号的章节标题
    /// - 0.90: 数字章节、英文 Chapter
    /// - 0.85: 序章/终章/番外等特殊章节
    /// - 0.75: 纯数字行（风险较高）
    static ref CHAPTER_PATTERNS: Vec<(Regex, f64)> = vec![
        // 置信度 1.0：标准格式
        (Regex::new(r"(?m)^第[零一二三四五六七八九十百千万\d]+章\s*[^\n]*$").unwrap(), 1.0),
        (Regex::new(r"(?m)^第[零一二三四五六七八九十百千万\d]+节\s*[^\n]*$").unwrap(), 1.0),
        // 置信度 0.95：带括号/书名号
        (Regex::new(r"(?m)^【第[零一二三四五六七八九十百千万\d]+章[^】]*】\s*$").unwrap(), 0.95),
        (Regex::new(r"(?m)^\(第[零一二三四五六七八九十百千万\d]+章[^\)]*\)\s*$").unwrap(), 0.95),
        // 置信度 0.9：数字章节
        (Regex::new(r"(?m)^第\s*\d+\s*章\s*[^\n]*$").unwrap(), 0.90),
        (Regex::new(r"(?m)^Chapter\s+\d+\s*[^\n]*$").unwrap(), 0.90),
        // 置信度 0.85：序章/终章/番外等
        (Regex::new(r"(?m)^(序章|序|终章|尾声|楔子|后记|番外|外传|附录|引子|前言)\s*[^\n]*$").unwrap(), 0.85),
        // 置信度 0.75：纯数字行（风险较高）
        (Regex::new(r"(?m)^\d{1,4}[\.、。]\s*[^\n]{2,20}$").unwrap(), 0.75),
    ];
}

/// 切分候选点，记录一个可能的章节标题位置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitCandidate {
    /// 标题在原文中的字节偏移
    pub byte_offset: usize,
    /// 标题文本
    pub title: String,
    /// 匹配置信度 (0.0 ~ 1.0)
    pub confidence: f64,
    /// 匹配的规则索引
    pub pattern_idx: usize,
}

/// 原始章节数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawChapter {
    /// 章节序号（从 1 开始）
    pub idx: u32,
    /// 章节标题（可能为 None，如果整本书无法切分）
    pub title: Option<String>,
    /// 章节内容（包含标题行）
    pub content: String,
    /// 字符数
    pub char_count: u32,
    /// 在原文中的起始字节偏移
    pub byte_offset_start: usize,
    /// 在原文中的结束字节偏移
    pub byte_offset_end: usize,
    /// 该章节的切分置信度
    pub split_confidence: f64,
}

/// 切分质量评估
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SplitQuality {
    /// 高质量：大部分章节置信度高
    High,
    /// 中等质量：有较多低置信度章节
    Medium,
    /// 低质量：仅找到极少章节
    Low,
    /// 失败：未能找到任何章节标题
    Failed,
}

/// 切分过程中的警告信息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SplitWarning {
    /// 章节字数过少（< 500 字）
    ShortChapter { idx: u32, chars: u32 },
    /// 章节字数过多（> 20000 字）
    LongChapter { idx: u32, chars: u32 },
    /// 低置信度章节标题
    LowConfidence {
        idx: u32,
        title: String,
        confidence: f64,
    },
    /// 章节序号不连续
    GapInIndex { expected: u32, found: u32 },
}

/// 章节切分结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitResult {
    /// 切分后的章节列表
    pub chapters: Vec<RawChapter>,
    /// 切分质量评估
    pub quality: SplitQuality,
    /// 切分过程中的警告
    pub warnings: Vec<SplitWarning>,
    /// 全书总字符数
    pub total_chars: usize,
}

/// 在文本中查找所有章节标题候选
///
/// 遍历所有正则规则，收集所有匹配，按字节偏移排序后去重。
pub fn find_chapter_candidates(text: &str) -> Vec<SplitCandidate> {
    let mut candidates: Vec<SplitCandidate> = Vec::new();

    for (i, (pattern, confidence)) in CHAPTER_PATTERNS.iter().enumerate() {
        for m in pattern.find_iter(text) {
            let title = m.as_str().trim().to_string();
            // 检查标题长度合理性
            if title.chars().count() > 50 {
                continue;
            }
            // 检查前面是否有换行（确保是行首匹配）
            let before_ok = m.start() == 0 || text[..m.start()].ends_with('\n');
            if !before_ok {
                continue;
            }

            candidates.push(SplitCandidate {
                byte_offset: m.start(),
                title,
                confidence: *confidence,
                pattern_idx: i,
            });
        }
    }

    candidates.sort_by_key(|c| c.byte_offset);
    dedup_candidates(candidates)
}

/// 去重：偏移量相近的取置信度高的
///
/// 当两个候选的字节偏移差距小于 10 时，保留置信度更高的那个。
fn dedup_candidates(candidates: Vec<SplitCandidate>) -> Vec<SplitCandidate> {
    if candidates.len() <= 1 {
        return candidates;
    }

    let mut result = Vec::new();
    let mut i = 0;
    while i < candidates.len() {
        let mut best = candidates[i].clone();
        let mut j = i + 1;
        while j < candidates.len() && candidates[j].byte_offset.abs_diff(best.byte_offset) < 10 {
            if candidates[j].confidence > best.confidence {
                best = candidates[j].clone();
            }
            j += 1;
        }
        result.push(best);
        i = j;
    }
    result
}

/// 从候选列表构建章节数据
///
/// 将连续的候选点之间的文本作为各章节的内容。
/// 如果没有候选点，整本书作为一章返回。
fn build_chapters(text: &str, candidates: &[SplitCandidate]) -> Vec<RawChapter> {
    if candidates.is_empty() {
        // 没有找到章节标题，整本书当作一章
        return vec![RawChapter {
            idx: 1,
            title: None,
            content: text.to_string(),
            char_count: text.chars().count() as u32,
            byte_offset_start: 0,
            byte_offset_end: text.len(),
            split_confidence: 0.0,
        }];
    }

    let mut chapters = Vec::new();

    for (i, candidate) in candidates.iter().enumerate() {
        let start = candidate.byte_offset;
        let end = if i + 1 < candidates.len() {
            candidates[i + 1].byte_offset
        } else {
            text.len()
        };

        let content = text[start..end].to_string();
        let char_count = content.chars().count() as u32;

        chapters.push(RawChapter {
            idx: (i + 1) as u32,
            title: Some(candidate.title.clone()),
            content,
            char_count,
            byte_offset_start: start,
            byte_offset_end: end,
            split_confidence: candidate.confidence,
        });
    }

    chapters
}

/// 验证章节质量，生成警告信息
///
/// 检查内容包括：
/// - 过短章节（< 500 字）
/// - 过长章节（> 20000 字）
/// - 低置信度标题（< 0.85）
fn validate_chapters(chapters: &[RawChapter]) -> Vec<SplitWarning> {
    let mut warnings = Vec::new();

    for ch in chapters {
        if ch.char_count < 500 {
            warnings.push(SplitWarning::ShortChapter {
                idx: ch.idx,
                chars: ch.char_count,
            });
        }
        if ch.char_count > 20000 {
            warnings.push(SplitWarning::LongChapter {
                idx: ch.idx,
                chars: ch.char_count,
            });
        }
        if ch.split_confidence < 0.85 {
            warnings.push(SplitWarning::LowConfidence {
                idx: ch.idx,
                title: ch.title.clone().unwrap_or_default(),
                confidence: ch.split_confidence,
            });
        }
    }

    warnings
}

/// 主入口：切分一本书的文本为章节
///
/// 流程：
/// 1. 使用正则规则集查找所有章节标题候选
/// 2. 去重并按位置排序
/// 3. 根据候选点切分文本
/// 4. 评估切分质量
/// 5. 生成警告信息
pub fn split_book(text: &str) -> SplitResult {
    let candidates = find_chapter_candidates(text);
    let total = candidates.len();
    let low_confidence_count = candidates.iter().filter(|c| c.confidence < 0.85).count();

    let quality = match (total, low_confidence_count) {
        (0, _) => SplitQuality::Failed,
        (1, _) => SplitQuality::Low,
        (n, low) if (low as f64 / n as f64) > 0.3 => SplitQuality::Medium,
        _ => SplitQuality::High,
    };

    let chapters = build_chapters(text, &candidates);
    let warnings = validate_chapters(&chapters);
    let total_chars = text.chars().count();

    SplitResult {
        chapters,
        quality,
        warnings,
        total_chars,
    }
}

/// 使用自定义分隔符切分文本（用户手动指定）
///
/// 适用于自动切分效果不理想时，用户提供自定义分隔符进行切分。
/// 过滤掉字符数少于 100 的片段。
pub fn split_book_with_separator(text: &str, separator: &str) -> SplitResult {
    let parts: Vec<&str> = text.split(separator).collect();
    let chapters: Vec<RawChapter> = parts
        .iter()
        .enumerate()
        .map(|(i, part)| {
            let content = part.to_string();
            let char_count = content.chars().count() as u32;
            RawChapter {
                idx: (i + 1) as u32,
                title: None,
                content,
                char_count,
                byte_offset_start: 0, // 简化处理
                byte_offset_end: 0,
                split_confidence: 0.8,
            }
        })
        .filter(|ch| ch.char_count > 100) // 过滤掉太短的片段
        .collect();

    let warnings = validate_chapters(&chapters);
    let total_chars = text.chars().count();
    let quality = if chapters.len() > 1 {
        SplitQuality::Medium
    } else {
        SplitQuality::Failed
    };

    SplitResult {
        chapters,
        quality,
        warnings,
        total_chars,
    }
}
