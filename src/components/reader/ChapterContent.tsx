import { ReactNode } from 'react';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import HighlightQuote from './HighlightQuote';

interface ChapterContentProps {
  chapterNum: number;
  totalChapters: number;
  title: string | null;
  content: string;
  highlightText: string | null;
  onPrevChapter?: () => void;
  onNextChapter?: () => void;
}

function renderHighlightedContent(content: string, highlight: string | null): ReactNode[] {
  if (!highlight || !content) {
    return content.split('\n').map((paragraph, i) => (
      <p key={i} className={paragraph.trim() ? 'mb-4 text-slate-200 leading-relaxed' : 'mb-2'}>
        {paragraph || '\u00A0'}
      </p>
    ));
  }

  return content.split('\n').map((paragraph, i) => {
    if (!paragraph.trim()) {
      return <p key={i} className="mb-2">{'\u00A0'}</p>;
    }
    if (!paragraph.includes(highlight)) {
      return (
        <p key={i} className="mb-4 text-slate-200 leading-relaxed">
          {paragraph}
        </p>
      );
    }
    // 包含高亮文本的段落
    const parts = paragraph.split(highlight);
    return (
      <p key={i} className="mb-4 text-slate-200 leading-relaxed">
        {parts.map((part, j) => (
          <span key={j}>
            {part}
            {j < parts.length - 1 && (
              <mark className="bg-emerald-500/30 text-emerald-200 px-1 rounded">
                {highlight}
              </mark>
            )}
          </span>
        ))}
      </p>
    );
  });
}

export default function ChapterContent({
  chapterNum,
  totalChapters,
  title,
  content,
  highlightText,
  onPrevChapter,
  onNextChapter,
}: ChapterContentProps) {
  return (
    <div className="max-w-3xl mx-auto px-8 py-6">
      {/* 顶部章节信息 */}
      <div className="flex items-center justify-between mb-6 pb-4 border-b border-slate-700/50">
        <span className="text-xs text-slate-500">
          第 {chapterNum} 章 / 共 {totalChapters} 章
        </span>
        <div className="flex items-center gap-2">
          <button
            onClick={onPrevChapter}
            disabled={chapterNum <= 1}
            className="p-1.5 rounded-md text-slate-400 hover:bg-slate-700 hover:text-white disabled:opacity-30 disabled:cursor-not-allowed transition-colors"
          >
            <ChevronLeft className="w-4 h-4" />
          </button>
          <button
            onClick={onNextChapter}
            disabled={chapterNum >= totalChapters}
            className="p-1.5 rounded-md text-slate-400 hover:bg-slate-700 hover:text-white disabled:opacity-30 disabled:cursor-not-allowed transition-colors"
          >
            <ChevronRight className="w-4 h-4" />
          </button>
        </div>
      </div>

      {/* 章节标题 */}
      {title && (
        <h2 className="text-xl font-bold text-white mb-6">{title}</h2>
      )}

      {/* 高亮引用定位 */}
      {highlightText && (
        <HighlightQuote quote={highlightText} content={content} />
      )}

      {/* 正文内容 */}
      <div className="text-base leading-relaxed">
        {renderHighlightedContent(content, highlightText)}
      </div>

      {/* 底部翻页 */}
      <div className="flex items-center justify-between mt-10 pt-6 border-t border-slate-700/50">
        <button
          onClick={onPrevChapter}
          disabled={chapterNum <= 1}
          className="flex items-center gap-2 px-4 py-2 text-sm text-slate-400 hover:text-white disabled:opacity-30 disabled:cursor-not-allowed transition-colors"
        >
          <ChevronLeft className="w-4 h-4" />
          上一章
        </button>
        <span className="text-xs text-slate-600">第 {chapterNum} 章</span>
        <button
          onClick={onNextChapter}
          disabled={chapterNum >= totalChapters}
          className="flex items-center gap-2 px-4 py-2 text-sm text-slate-400 hover:text-white disabled:opacity-30 disabled:cursor-not-allowed transition-colors"
        >
          下一章
          <ChevronRight className="w-4 h-4" />
        </button>
      </div>
    </div>
  );
}
