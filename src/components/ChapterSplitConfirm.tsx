import { AlertTriangle, BookOpen, CheckCircle2, Scissors } from 'lucide-react';
import { SplitResult, SplitWarning } from '../types';
import { confirmSplit } from '../hooks/useIPC';
import { useState } from 'react';

interface ChapterSplitConfirmProps {
  splitResult: SplitResult;
  bookId: string;
  onConfirm: () => void;
}

function getWarningText(warning: SplitWarning): string {
  switch (warning.type) {
    case 'ShortChapter':
      return `第 ${warning.idx} 章过短（${warning.chars} 字）${warning.title ? `：${warning.title}` : ''}`;
    case 'LongChapter':
      return `第 ${warning.idx} 章过长（${warning.chars} 字）${warning.title ? `：${warning.title}` : ''}`;
    case 'LowConfidence':
      return `第 ${warning.idx} 章置信度较低（${((warning.confidence || 0) * 100).toFixed(0)}%）`;
    case 'GapInIndex':
      return `章节序号跳跃：期望 ${warning.expected}，实际 ${warning.found}`;
    default:
      return '未知警告';
  }
}

function getQualityColor(quality: string): string {
  switch (quality) {
    case 'High': return 'text-emerald-400';
    case 'Medium': return 'text-yellow-400';
    case 'Low': return 'text-orange-400';
    case 'Failed': return 'text-red-400';
    default: return 'text-slate-400';
  }
}

export default function ChapterSplitConfirm({ splitResult, bookId, onConfirm }: ChapterSplitConfirmProps) {
  const [confirming, setConfirming] = useState(false);

  async function handleConfirm() {
    setConfirming(true);
    try {
      await confirmSplit(bookId);
      onConfirm();
    } catch {
      // 即使确认失败也继续
      onConfirm();
    } finally {
      setConfirming(false);
    }
  }

  const previewChapters = splitResult.chapters.slice(0, 20);

  return (
    <div className="space-y-4">
      {/* 质量概要 */}
      <div className="flex items-center gap-3 p-3 bg-slate-700/50 rounded-lg">
        <BookOpen className="w-5 h-5 text-slate-400" />
        <div className="flex-1">
          <div className="flex items-center gap-2">
            <span className="text-sm text-white font-medium">
              共 {splitResult.chapters.length} 章
            </span>
            <span className={`text-xs font-medium ${getQualityColor(splitResult.quality)}`}>
              质量: {splitResult.quality}
            </span>
          </div>
          <span className="text-xs text-slate-400">
            总计 {(splitResult.total_chars / 10000).toFixed(1)} 万字
          </span>
        </div>
      </div>

      {/* 警告列表 */}
      {splitResult.warnings.length > 0 && (
        <div className="space-y-1.5">
          <div className="flex items-center gap-1.5 text-xs text-yellow-400">
            <AlertTriangle className="w-3.5 h-3.5" />
            <span>{splitResult.warnings.length} 条警告</span>
          </div>
          <div className="max-h-28 overflow-y-auto space-y-1 pl-5">
            {splitResult.warnings.map((warning, i) => (
              <p key={i} className="text-xs text-slate-400">
                {getWarningText(warning)}
              </p>
            ))}
          </div>
        </div>
      )}

      {/* 章节预览 */}
      <div className="space-y-1.5">
        <p className="text-xs text-slate-400 font-medium">章节预览</p>
        <div className="max-h-48 overflow-y-auto bg-slate-900/50 rounded-lg p-3 space-y-1">
          {previewChapters.map((ch) => (
            <div key={ch.idx} className="flex items-center justify-between text-xs">
              <span className="text-slate-300 truncate flex-1 mr-2">
                {ch.idx}. {ch.title || '(无标题)'}
              </span>
              <span className="text-slate-500 whitespace-nowrap">{ch.char_count} 字</span>
            </div>
          ))}
          {splitResult.chapters.length > 20 && (
            <p className="text-xs text-slate-500 text-center pt-1">
              ... 还有 {splitResult.chapters.length - 20} 章
            </p>
          )}
        </div>
      </div>

      {/* 操作按钮 */}
      <div className="flex gap-3 pt-2">
        <button
          onClick={handleConfirm}
          disabled={confirming}
          className="flex-1 flex items-center justify-center gap-2 px-4 py-2.5 bg-emerald-600 hover:bg-emerald-500 disabled:bg-emerald-800 text-white rounded-lg transition-colors font-medium text-sm"
        >
          <CheckCircle2 className="w-4 h-4" />
          确认开始构建
        </button>
        <button
          className="flex items-center justify-center gap-2 px-4 py-2.5 bg-slate-700 hover:bg-slate-600 text-slate-300 rounded-lg transition-colors text-sm"
        >
          <Scissors className="w-4 h-4" />
          手动指定分隔符
        </button>
      </div>
    </div>
  );
}
