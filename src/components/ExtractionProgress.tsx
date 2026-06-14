import { useEffect } from 'react';
import { Loader2, AlertCircle, Zap, BookOpen } from 'lucide-react';
import { ExtractionProgress as ExtractionProgressType } from '../types';
import { getExtractionProgress } from '../hooks/useIPC';
import { useBookStore } from '../stores/bookStore';

interface ExtractionProgressProps {
  bookId: string;
}

export default function ExtractionProgressPanel({ bookId }: ExtractionProgressProps) {
  const { extractionProgress, setExtractionProgress } = useBookStore();

  useEffect(() => {
    const interval = setInterval(async () => {
      try {
        const progress = await getExtractionProgress(bookId);
        setExtractionProgress(progress as ExtractionProgressType);
      } catch {
        // 静默失败
      }
    }, 2000);

    return () => clearInterval(interval);
  }, [bookId, setExtractionProgress]);

  if (!extractionProgress) {
    return (
      <div className="flex items-center justify-center py-8">
        <Loader2 className="w-6 h-6 text-emerald-400 animate-spin" />
      </div>
    );
  }

  const { total_tasks, completed_tasks, failed_tasks, current_pass, current_chapter } = extractionProgress;
  const progressPercent = total_tasks > 0 ? Math.round((completed_tasks / total_tasks) * 100) : 0;

  return (
    <div className="bg-slate-800 rounded-lg p-6 space-y-5">
      {/* 标题 */}
      <div className="flex items-center gap-2">
        <Zap className="w-5 h-5 text-emerald-400" />
        <h3 className="text-base font-semibold text-white">知识抽取进行中</h3>
      </div>

      {/* 进度条 */}
      <div className="space-y-2">
        <div className="flex items-center justify-between text-xs">
          <span className="text-slate-400">进度</span>
          <span className="text-white font-medium">{completed_tasks} / {total_tasks}</span>
        </div>
        <div className="w-full h-2 bg-slate-700 rounded-full overflow-hidden">
          <div
            className="h-full bg-emerald-500 rounded-full transition-all duration-500 ease-out"
            style={{ width: `${progressPercent}%` }}
          />
        </div>
        <div className="text-right">
          <span className="text-xs text-emerald-400 font-medium">{progressPercent}%</span>
        </div>
      </div>

      {/* 当前状态 */}
      <div className="grid grid-cols-2 gap-3">
        {current_pass && (
          <div className="bg-slate-700/50 rounded-lg p-3">
            <p className="text-xs text-slate-400 mb-1">当前 Pass</p>
            <p className="text-sm text-white font-medium">{current_pass}</p>
          </div>
        )}
        {current_chapter !== null && (
          <div className="bg-slate-700/50 rounded-lg p-3">
            <p className="text-xs text-slate-400 mb-1">当前章节</p>
            <p className="text-sm text-white font-medium flex items-center gap-1">
              <BookOpen className="w-3.5 h-3.5" />
              第 {current_chapter} 章
            </p>
          </div>
        )}
      </div>

      {/* 失败计数 */}
      {failed_tasks > 0 && (
        <div className="flex items-center gap-2 p-2 bg-red-500/10 rounded-lg">
          <AlertCircle className="w-4 h-4 text-red-400" />
          <span className="text-xs text-red-300">{failed_tasks} 个任务失败</span>
        </div>
      )}
    </div>
  );
}
