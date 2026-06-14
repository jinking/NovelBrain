use lazy_static::lazy_static;
use std::collections::HashSet;

lazy_static! {
    static ref JIEBA: jieba_rs::Jieba = jieba_rs::Jieba::new();
    static ref STOP_WORDS: HashSet<&'static str> = {
        let mut s = HashSet::new();
        s.extend(&["他", "她", "它", "这", "那", "此", "其", "彼"]);
        s.extend(&["那少年", "此人", "那人", "这人", "那位", "这位"]);
        s.extend(&["的", "了", "和", "与", "或", "但", "而", "然后", "于是"]);
        s.extend(&["说", "道", "看", "想", "走", "来", "去", "到", "在"]);
        s.extend(&["一个", "一道", "一声", "不是", "就是", "还是"]);
        s
    };
}

/// Quote 验证结果
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum QuoteValidation {
    Verified,       // 完全匹配
    NearVerified,   // BM25 90%+ 关键词覆盖
    Summarized,     // 跨段但关键词一致的总结型 quote
    Suspicious,     // 可疑，标灰
    Stitched,       // 真正缝合（关键名词不一致）
    NotFound,       // 找不到
}

/// 从 quote 中提取有判别力的关键词
pub fn extract_keywords(quote: &str) -> Vec<String> {
    let tokens = JIEBA.cut(quote, true);
    tokens.into_iter()
        .filter(|t| {
            let t = t.trim();
            !STOP_WORDS.contains(t)
            && t.chars().count() >= 2
            && !t.chars().all(|c| c.is_ascii_digit() || "零一二三四五六七八九十百千万".contains(c))
        })
        .map(|t| t.to_string())
        .collect()
}

/// BM25 关键词覆盖率
pub fn bm25_coverage(keywords: &[String], chapter_content: &str) -> f64 {
    if keywords.is_empty() { return 0.0; }
    let found = keywords.iter()
        .filter(|kw| chapter_content.contains(kw.as_str()))
        .count();
    found as f64 / keywords.len() as f64
}

/// 关键名词一致性检查（防止张冠李戴）
pub fn check_keyword_consistency(keywords: &[String], chapter_content: &str) -> bool {
    keywords.iter()
        .filter(|kw| is_likely_proper_noun(kw))
        .all(|kw| chapter_content.contains(kw.as_str()))
}

fn is_likely_proper_noun(word: &str) -> bool {
    let len = word.chars().count();
    len >= 2 && len <= 5 && !STOP_WORDS.contains(word)
}

/// 计算关键词跨度
fn compute_span(keywords: &[String], chapter_content: &str) -> usize {
    let positions: Vec<usize> = keywords.iter()
        .filter_map(|kw| chapter_content.find(kw.as_str()))
        .collect();
    if positions.len() < 2 { return 0; }
    let min = *positions.iter().min().unwrap();
    let max = *positions.iter().max().unwrap();
    chapter_content[min..max].matches("\n\n").count()
}

/// 完整的 Quote 校验（v4 版本）
pub fn validate_quote(quote: &str, chapter_content: &str) -> QuoteValidation {
    // Step 1: 完全匹配
    if chapter_content.contains(quote) {
        return QuoteValidation::Verified;
    }
    
    // Step 2: 标准化匹配（去掉空白差异）
    let normalized_chapter = chapter_content.replace([' ', '\t', '\u{3000}'], "");
    let normalized_quote = quote.replace([' ', '\t', '\u{3000}'], "");
    if normalized_chapter.contains(&normalized_quote) {
        return QuoteValidation::Verified;
    }
    
    // Step 3: BM25 关键词覆盖率
    let keywords = extract_keywords(quote);
    if keywords.is_empty() {
        return QuoteValidation::Suspicious;
    }
    
    let coverage = bm25_coverage(&keywords, chapter_content);
    
    if coverage < 0.5 {
        return QuoteValidation::NotFound;
    }
    
    // Step 4: 关键名词一致性检查
    if !check_keyword_consistency(&keywords, chapter_content) {
        return QuoteValidation::Stitched;
    }
    
    // Step 5: 跨度检查
    let span = compute_span(&keywords, chapter_content);
    
    if coverage >= 0.9 {
        if span > 3 {
            return QuoteValidation::Summarized;  // 跨段总结，保留但标黄
        }
        return QuoteValidation::NearVerified;
    } else if coverage >= 0.7 {
        return QuoteValidation::Suspicious;
    } else {
        return QuoteValidation::NotFound;
    }
}
