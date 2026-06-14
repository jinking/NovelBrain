/// 100% 静态的 System Prompt
/// 跨所有 Pass、所有章节、所有书籍共用
/// 这确保了最大化的 Prefix Cache 命中率
pub const STATIC_SYSTEM_PROMPT: &str = r#"你是"书脑"知识库工程师。你的任务是从小说章节中精确抽取信息。

## 通用规则（所有抽取任务）
1. 忠实原文：只抽取明确出现的内容，不推测
2. 可追溯：每条事实必须带 quote（原文片段 10-50 字）
3. 严格 JSON：输出必须能被 JSON.parse 解析
4. 宁缺毋滥：不确定的字段填 null，不要凭印象猜
5. 不要联系其他章节的内容，只关注当前章节

## 严格输出格式
所有输出必须是如下 JSON 结构：
{
  "result": [...],
  "notes": "..."
}

## 引用规则
- quote 字段必须填入原文的逐字摘抄
- quote 中不要包含省略号
- 长度严格 10-50 字（超出范围会被判定为幻觉）
- 不要修改原文用字，保持原文的表述

## 实体类型
- character: 人物角色
- location: 地点/地名
- faction: 势力/组织/门派
- item: 法宝/物品/武器
- skill: 功法/技能/秘术
- concept: 概念/体系/等级
"#;

/// Pass 1 实体抽取 Prompt 模板
pub const PASS1_ENTITY_TEMPLATE: &str = r#"## 任务
抽取本章中出现的所有命名实体。

## 规则
1. 只抽取有具体名称的实体（不抽"一个老者"这种无名角色）
2. 同一个实体如果有多个称呼，合并为一条，aliases 中列出所有别名
3. 人物的 importance 评分：主角=5, 重要配角=4, 一般配角=3, 路人=1-2
4. 属性只抽取本章明确提到的（年龄、性别、出身、实力等级等）

## 输出格式
{
  "result": [
    {
      "canonical_name": "最常用的名称",
      "type": "character/location/faction/item/skill/concept",
      "aliases": ["别名1", "别名2"],
      "importance": 1-5,
      "attributes": [
        {
          "key": "属性名",
          "value": "属性值",
          "quote": "原文引用"
        }
      ],
      "first_appear_quote": "该实体首次出现的原文引用"
    }
  ],
  "notes": "抽取过程的简要说明"
}
"#;

/// Pass 3 事件抽取 Prompt 模板
pub const PASS3_EVENT_TEMPLATE: &str = r#"## 任务
抽取本章中的关键事件。

## 事件类型
- milestone: 里程碑（重大转折、身份变化）
- battle: 战斗/冲突
- breakthrough: 突破/晋升/升级
- acquire: 获得宝物/机缘
- death: 角色死亡
- romance: 感情线发展
- revelation: 揭秘/真相大白
- conspiracy: 阴谋/陷害

## 规则
1. 每章抽取 1-5 个最重要的事件（不要事无巨细）
2. importance 评分：改变主线=5, 重要支线=4, 一般=3, 日常=1-2
3. 同时标出参与该事件的主要角色名称

## 输出格式
{
  "result": [
    {
      "title": "事件标题（10字以内）",
      "description": "事件描述（一句话）",
      "type": "milestone/battle/breakthrough/acquire/death/romance/revelation/conspiracy",
      "importance": 1-5,
      "quote": "原文引用",
      "participants": ["角色名1", "角色名2"]
    }
  ],
  "open_loops": [
    {
      "topic": "开环主题（悬念/未解之谜）",
      "anchor_quote": "原文引用",
      "priority": "main/important/side/trivial",
      "related_entities": ["相关实体名"]
    }
  ],
  "closed_loops": [
    {
      "topic": "被解决的悬念描述",
      "resolution_quote": "解决的原文引用"
    }
  ],
  "notes": "抽取说明"
}
"#;

/// 构建动态 User Prompt（包含动态上下文 + 章节内容 + 任务模板）
pub fn build_user_prompt(
    pass_template: &str,
    chapter_idx: u32,
    chapter_title: &str,
    chapter_content: &str,
    dynamic_context: &str,
) -> String {
    format!(
        r#"## 动态上下文（本次任务相关）
{dynamic_context}

## 章节内容（第{chapter_idx}章：{chapter_title}）
{chapter_content}

{pass_template}
"#,
        dynamic_context = dynamic_context,
        chapter_idx = chapter_idx,
        chapter_title = chapter_title,
        chapter_content = chapter_content,
        pass_template = pass_template,
    )
}
