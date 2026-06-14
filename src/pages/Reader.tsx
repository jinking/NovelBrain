// 阅读器页面 - 小说阅读视图
import { useState, useEffect, useCallback } from 'react';
import { useParams, useSearchParams } from 'react-router-dom';
import { BookMarked, Loader2 } from 'lucide-react';
import { useBookStore } from '../stores/bookStore';
import { useReaderStore } from '../stores/readerStore';
import { getChapter } from '../hooks/useIPC';
import ChapterNav from '../components/reader/ChapterNav';
import ChapterContent from '../components/reader/ChapterContent';

export default function Reader() {
  const { bookId } = useParams();
  const [searchParams, setSearchParams] = useSearchParams();
  const { currentBook } = useBookStore();
  const {
    currentChapter,
    totalChapters,
    chapterContent,
    chapterTitle,
    highlightText,
    setCurrentChapter,
    setTotalChapters,
    setChapterContent,
    setChapterTitle,
    setHighlightText,
    updateReadingProgress,
  } = useReaderStore();

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [chapterTitles, setChapterTitles] = useState<Record<number, string>>({});

  // 初始化总章节数
  useEffect(() => {
    if (currentBook) {
      setTotalChapters(currentBook.total_chapters);
    }
  }, [currentBook, setTotalChapters]);

  // 从 URL 参数读取章节和高亮
  useEffect(() => {
    const chapterParam = searchParams.get('chapter');
    const highlightParam = searchParams.get('highlight');

    if (chapterParam) {
      const num = parseInt(chapterParam, 10);
      if (!isNaN(num) && num >= 1) {
        setCurrentChapter(num);
      }
    }

    if (highlightParam) {
      setHighlightText(decodeURIComponent(highlightParam));
    } else {
      setHighlightText(null);
    }
  }, [searchParams, setCurrentChapter, setHighlightText]);

  // 加载章节内容
  const loadChapter = useCallback(
    async (chapterNum: number) => {
      if (!bookId) return;

      setLoading(true);
      setError(null);

      try {
        const data = await getChapter(bookId, chapterNum);
        if (data) {
          setChapterContent(data.content || '');
          setChapterTitle(data.title || null);
          // 缓存章节标题
          if (data.title) {
            setChapterTitles((prev) => ({ ...prev, [chapterNum]: data.title }));
          }
          // 更新阅读进度
          updateReadingProgress(bookId, chapterNum);
        }
      } catch (err) {
        setError(typeof err === 'string' ? err : '加载章节失败');
        setChapterContent('');
        setChapterTitle(null);
      } finally {
        setLoading(false);
      }
    },
    [bookId, setChapterContent, setChapterTitle, updateReadingProgress]
  );

  // 章节变化时加载内容
  useEffect(() => {
    if (currentChapter > 0) {
      loadChapter(currentChapter);
    }
  }, [currentChapter, loadChapter]);

  // 切换章节
  const handleChapterSelect = (chapter: number) => {
    setCurrentChapter(chapter);
    setHighlightText(null);
    setSearchParams({ chapter: String(chapter) });
  };

  const handlePrevChapter = () => {
    if (currentChapter > 1) {
      handleChapterSelect(currentChapter - 1);
    }
  };

  const handleNextChapter = () => {
    if (currentChapter < totalChapters) {
      handleChapterSelect(currentChapter + 1);
    }
  };

  if (!currentBook) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="text-center">
          <BookMarked className="w-8 h-8 text-slate-500 mx-auto mb-3" />
          <p className="text-slate-400 text-sm">请先从书架选择一本书籍</p>
        </div>
      </div>
    );
  }

  return (
    <div className="flex h-full">
      {/* 左侧章节导航 */}
      <div className="w-56 border-r border-slate-700 overflow-y-auto bg-slate-800/30">
        <ChapterNav
          totalChapters={totalChapters}
          currentChapter={currentChapter}
          chapterTitles={chapterTitles}
          onChapterSelect={handleChapterSelect}
        />
      </div>

      {/* 右侧内容 */}
      <div className="flex-1 overflow-y-auto bg-slate-900">
        {loading ? (
          <div className="flex items-center justify-center h-full">
            <div className="text-center">
              <Loader2 className="w-6 h-6 text-emerald-400 animate-spin mx-auto mb-2" />
              <p className="text-slate-500 text-sm">加载中...</p>
            </div>
          </div>
        ) : error ? (
          <div className="flex items-center justify-center h-full">
            <p className="text-red-400 text-sm">{error}</p>
          </div>
        ) : (
          <ChapterContent
            chapterNum={currentChapter}
            totalChapters={totalChapters}
            title={chapterTitle}
            content={chapterContent}
            highlightText={highlightText}
            onPrevChapter={handlePrevChapter}
            onNextChapter={handleNextChapter}
          />
        )}
      </div>
    </div>
  );
}
