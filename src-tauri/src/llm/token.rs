/// 估算字符串的 token 数量
/// 中文：大约 1 个字 ≈ 1.5 token
/// 英文：大约 4 个字符 ≈ 1 token
/// 这是粗略估计，用于预算控制
pub fn estimate_tokens(text: &str) -> usize {
    let mut count = 0usize;
    for ch in text.chars() {
        if ch.is_ascii() {
            count += 1;  // ASCII 字符约 0.25 token，累计 4 个算 1 个
        } else {
            count += 3;  // CJK 字符约 1.5 token，用 3 来表示(后面除2)
        }
    }
    // 粗略转换
    (count + 1) / 2
}

/// 截断文本到指定 token 预算
pub fn truncate_to_token_budget(text: &str, max_tokens: usize) -> String {
    let mut result = String::new();
    let mut current_tokens = 0usize;

    for ch in text.chars() {
        let ch_tokens = if ch.is_ascii() { 1 } else { 3 };
        current_tokens += ch_tokens;

        if (current_tokens + 1) / 2 > max_tokens {
            result.push_str("...");
            break;
        }
        result.push(ch);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimate_tokens() {
        // 纯中文
        assert!(estimate_tokens("你好世界") > 3);
        // 纯英文
        assert!(estimate_tokens("hello world") > 2);
        // 混合
        assert!(estimate_tokens("hello 你好") > 3);
    }

    #[test]
    fn test_truncate() {
        let text = "这是一段很长的中文文本用于测试截断功能";
        let truncated = truncate_to_token_budget(text, 10);
        assert!(truncated.len() < text.len());
    }
}
