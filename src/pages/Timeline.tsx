// 时间线页面 - 展示书籍中的事件时间线
import { useState, useEffect, useMemo } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { Clock, BookOpen, X } from 'lucide-react';
import { BookEvent, EventType } from '../types';
import { useBookStore } from '../stores/bookStore';
import { getEvents } from '../hooks/useIPC';
import TimelineChart from '../components/timeline/TimelineChart';
import EventFilter from '../components/timeline/EventFilter';

const ALL_EVENT_TYPES: EventType[] = [
  'milestone', 'battle', 'breakthrough', 'acquire', 'death', 'romance', 'revelation',
];

export default function Timeline() {
  const { bookId } = useParams();
  const navigate = useNavigate();
  const { currentBook } = useBookStore();

  const [events, setEvents] = useState<BookEvent[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [selectedEvent, setSelectedEvent] = useState<BookEvent | null>(null);

  // 筛选状态
  const [activeTypes, setActiveTypes] = useState<Set<EventType>>(new Set(ALL_EVENT_TYPES));
  const [minImportance, setMinImportance] = useState(1);

  // 加载事件数据
  useEffect(() => {
    if (!bookId) return;

    setLoading(true);
    setError(null);

    getEvents(bookId)
      .then((data) => {
        setEvents(data as BookEvent[]);
      })
      .catch((err) => {
        setError(typeof err === 'string' ? err : '加载事件失败');
      })
      .finally(() => {
        setLoading(false);
      });
  }, [bookId]);

  // 筛选事件
  const filteredEvents = useMemo(() => {
    return events.filter(
      (e) => activeTypes.has(e.type) && e.importance >= minImportance
    );
  }, [events, activeTypes, minImportance]);

  // 切换事件类型
  const handleToggleType = (type: EventType) => {
    setActiveTypes((prev) => {
      const next = new Set(prev);
      if (next.has(type)) {
        next.delete(type);
      } else {
        next.add(type);
      }
      return next;
    });
  };

  // 点击事件 - 跳转到阅读器
  const handleGoToReader = (event: BookEvent) => {
    if (!bookId) return;
    const highlightParam = event.quote ? `&highlight=${encodeURIComponent(event.quote.slice(0, 50))}` : '';
    navigate(`/reader/${bookId}?chapter=${event.chapter}${highlightParam}`);
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="text-center">
          <Clock className="w-8 h-8 text-emerald-400 animate-pulse mx-auto mb-3" />
          <p className="text-slate-400 text-sm">加载时间线数据...</p>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="text-center">
          <p className="text-red-400 text-sm">{error}</p>
        </div>
      </div>
    );
  }

  return (
    <div className="flex flex-col h-full">
      {/* 顶部筛选栏 */}
      <div className="p-4 border-b border-slate-700 bg-slate-800/50">
        <div className="flex items-center gap-3 mb-3">
          <Clock className="w-4 h-4 text-emerald-400" />
          <h2 className="text-sm font-medium text-white">
            事件时间线
            {currentBook && (
              <span className="ml-2 text-slate-500 font-normal">— {currentBook.title}</span>
            )}
          </h2>
          <span className="text-xs text-slate-500 ml-auto">
            {filteredEvents.length} / {events.length} 事件
          </span>
        </div>
        <EventFilter
          activeTypes={activeTypes}
          onToggleType={handleToggleType}
          minImportance={minImportance}
          onImportanceChange={setMinImportance}
        />
      </div>

      {/* 时间线图表 */}
      <div className="flex-1 p-4 min-h-0">
        {filteredEvents.length === 0 ? (
          <div className="flex items-center justify-center h-full text-slate-500 text-sm">
            暂无匹配的事件数据
          </div>
        ) : (
          <TimelineChart events={filteredEvents} onEventClick={setSelectedEvent} />
        )}
      </div>

      {/* 底部事件详情面板 */}
      {selectedEvent && (
        <div className="border-t border-slate-700 bg-slate-800/80 p-4">
          <div className="flex items-start justify-between gap-4">
            <div className="flex-1 min-w-0">
              <div className="flex items-center gap-2 mb-1">
                <span className="text-xs text-slate-500">第 {selectedEvent.chapter} 章</span>
                <span className="text-xs px-1.5 py-0.5 rounded bg-emerald-500/20 text-emerald-400">
                  {selectedEvent.type}
                </span>
                <span className="text-xs text-slate-500">
                  重要性 {selectedEvent.importance}
                </span>
              </div>
              <h3 className="text-base font-medium text-white mb-1">{selectedEvent.title}</h3>
              {selectedEvent.description && (
                <p className="text-sm text-slate-400 mb-2">{selectedEvent.description}</p>
              )}
              {selectedEvent.quote && (
                <p className="text-xs text-slate-500 italic border-l-2 border-slate-600 pl-3 line-clamp-2">
                  "{selectedEvent.quote}"
                </p>
              )}
            </div>
            <div className="flex items-center gap-2 shrink-0">
              <button
                onClick={() => handleGoToReader(selectedEvent)}
                className="flex items-center gap-1.5 px-3 py-1.5 text-xs bg-emerald-600/20 text-emerald-400 rounded-md hover:bg-emerald-600/30 transition-colors"
              >
                <BookOpen className="w-3.5 h-3.5" />
                查看原文
              </button>
              <button
                onClick={() => setSelectedEvent(null)}
                className="p-1.5 text-slate-500 hover:text-white rounded-md hover:bg-slate-700 transition-colors"
              >
                <X className="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
