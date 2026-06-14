import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { Plus, BookOpen, AlertCircle, Loader2, CheckCircle2, FileText } from 'lucide-react';
import { useBookStore } from '../stores/bookStore';
import { listBooks } from '../hooks/useIPC';
import { Book, BookStatus } from '../types';
import ImportDialog from '../components/ImportDialog';

const statusConfig: Record<BookStatus, { label: string; color: string; icon: typeof CheckCircle2 }> = {
  imported: { label: '已导入', color: 'bg-blue-500/20 text-blue-400', icon: FileText },
  splitting: { label: '切分中', color: 'bg-yellow-500/20 text-yellow-400', icon: Loader2 },
  extracting: { label: '抽取中', color: 'bg-amber-500/20 text-amber-400', icon: Loader2 },
  ready: { label: '已就绪', color: 'bg-emerald-500/20 text-emerald-400', icon: CheckCircle2 },
  error: { label: '错误', color: 'bg-red-500/20 text-red-400', icon: AlertCircle },
};

function formatChars(chars: number | null): string {
  if (chars === null) return '未知';
  if (chars >= 10000) return `${(chars / 10000).toFixed(1)}万字`;
  return `${chars}字`;
}

export default function Bookshelf() {
  const { books, setBooks, setCurrentBook } = useBookStore();
  const [showImport, setShowImport] = useState(false);
  const [loading, setLoading] = useState(true);
  const navigate = useNavigate();

  useEffect(() => {
    loadBooks();
  }, []);

  async function loadBooks() {
    try {
      setLoading(true);
      const result = await listBooks();
      setBooks(result as Book[]);
    } catch {
      // 后端未就绪时使用空数组
      setBooks([]);
    } finally {
      setLoading(false);
    }
  }

  function handleBookClick(book: Book) {
    setCurrentBook(book);
    if (book.status === 'ready') {
      navigate(`/entities/${book.id}`);
    }
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center h-full bg-slate-900">
        <Loader2 className="w-8 h-8 text-emerald-400 animate-spin" />
      </div>
    );
  }

  return (
    <div className="p-8 h-full bg-slate-900">
      {/* 顶部栏 */}
      <div className="flex items-center justify-between mb-8">
        <h2 className="text-2xl font-bold text-white">我的书架</h2>
        <button
          onClick={() => setShowImport(true)}
          className="flex items-center gap-2 px-4 py-2 bg-emerald-600 hover:bg-emerald-500 text-white rounded-lg transition-colors font-medium"
        >
          <Plus className="w-4 h-4" />
          导入书籍
        </button>
      </div>

      {/* 书籍列表 */}
      {books.length === 0 ? (
        <div className="flex flex-col items-center justify-center py-24 text-center">
          <BookOpen className="w-16 h-16 text-slate-600 mb-4" />
          <h3 className="text-lg font-medium text-slate-400 mb-2">书架为空</h3>
          <p className="text-sm text-slate-500 mb-6 max-w-sm">
            导入一本小说文件（.txt 或 .epub），BookBrain 将自动切分章节并构建知识图谱。
          </p>
          <button
            onClick={() => setShowImport(true)}
            className="flex items-center gap-2 px-5 py-2.5 bg-emerald-600 hover:bg-emerald-500 text-white rounded-lg transition-colors"
          >
            <Plus className="w-4 h-4" />
            导入第一本书
          </button>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {books.map((book) => {
            const status = statusConfig[book.status];
            const StatusIcon = status.icon;
            return (
              <div
                key={book.id}
                onClick={() => handleBookClick(book)}
                className="bg-slate-800 rounded-lg p-5 hover:bg-slate-750 hover:ring-1 hover:ring-emerald-500/30 transition-all cursor-pointer group"
              >
                <div className="flex items-start justify-between mb-3">
                  <h3 className="text-base font-semibold text-white group-hover:text-emerald-400 transition-colors truncate flex-1 mr-2">
                    {book.title}
                  </h3>
                  <span className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium ${status.color}`}>
                    <StatusIcon className={`w-3 h-3 ${book.status === 'splitting' || book.status === 'extracting' ? 'animate-spin' : ''}`} />
                    {status.label}
                  </span>
                </div>
                <div className="flex items-center gap-4 text-xs text-slate-400">
                  <span>{book.total_chapters} 章</span>
                  <span>{formatChars(book.total_chars)}</span>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {/* 导入对话框 */}
      {showImport && (
        <ImportDialog
          onClose={() => setShowImport(false)}
          onSuccess={() => {
            setShowImport(false);
            loadBooks();
          }}
        />
      )}
    </div>
  );
}
