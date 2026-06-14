import { BookOpen } from 'lucide-react';
import { useNavigate } from 'react-router-dom';

interface ChapterAnchorProps {
  bookId: string;
  chapter: number;
  quote?: string;
}

export default function ChapterAnchor({ bookId, chapter, quote }: ChapterAnchorProps) {
  const navigate = useNavigate();

  function handleClick(e: React.MouseEvent) {
    e.stopPropagation();
    const params = new URLSearchParams();
    params.set('chapter', String(chapter));
    if (quote) {
      params.set('highlight', quote.slice(0, 50));
    }
    navigate(`/reader/${bookId}?${params.toString()}`);
  }

  return (
    <button
      onClick={handleClick}
      className="inline-flex items-center gap-1 text-xs text-emerald-400 hover:text-emerald-300 hover:underline transition-colors"
      title={`跳转到第 ${chapter} 章`}
    >
      <BookOpen className="w-3 h-3" />
      <span>第 {chapter} 章</span>
    </button>
  );
}
