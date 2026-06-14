interface ChapterNavProps {
  totalChapters: number;
  currentChapter: number;
  chapterTitles?: Record<number, string>;
  onChapterSelect: (chapter: number) => void;
}

export default function ChapterNav({
  totalChapters,
  currentChapter,
  chapterTitles,
  onChapterSelect,
}: ChapterNavProps) {
  const chapters = Array.from({ length: totalChapters }, (_, i) => i + 1);

  return (
    <div className="flex flex-col h-full">
      <div className="px-4 py-3 border-b border-slate-700">
        <h3 className="text-sm font-medium text-slate-300">章节目录</h3>
        <p className="text-xs text-slate-500 mt-0.5">共 {totalChapters} 章</p>
      </div>
      <div className="flex-1 overflow-y-auto">
        <ul className="py-1">
          {chapters.map((chapterNum) => {
            const isActive = chapterNum === currentChapter;
            const title = chapterTitles?.[chapterNum];
            return (
              <li key={chapterNum}>
                <button
                  onClick={() => onChapterSelect(chapterNum)}
                  className={`w-full text-left px-4 py-2 text-sm transition-colors relative ${
                    isActive
                      ? 'bg-emerald-600/10 text-emerald-400'
                      : 'text-slate-400 hover:bg-slate-700/50 hover:text-slate-200'
                  }`}
                >
                  {/* 左侧高亮条 */}
                  {isActive && (
                    <span className="absolute left-0 top-1 bottom-1 w-0.5 bg-emerald-500 rounded-r" />
                  )}
                  <span className="font-mono text-xs text-slate-500 mr-2">
                    {String(chapterNum).padStart(3, '0')}
                  </span>
                  <span className="truncate">
                    {title || `第 ${chapterNum} 章`}
                  </span>
                </button>
              </li>
            );
          })}
        </ul>
      </div>
    </div>
  );
}
