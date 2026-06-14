import { useState } from 'react';
import { Star, Copy, Check, ChevronDown, ChevronUp, Edit3 } from 'lucide-react';
import { Entity, EntityAttribute, BookEvent, EntityType } from '../../types';
import EntityAttributes from './EntityAttributes';
import ChapterAnchor from './ChapterAnchor';
import ConfidenceBadge from './ConfidenceBadge';

interface EntityCardProps {
  entity: Entity;
  attributes: EntityAttribute[];
  events: BookEvent[];
}

const TYPE_LABELS: Record<EntityType, string> = {
  character: '人物',
  location: '地点',
  faction: '势力',
  item: '物品',
  skill: '功法',
  concept: '概念',
};

const TYPE_COLORS: Record<EntityType, string> = {
  character: 'bg-blue-500/20 text-blue-400',
  location: 'bg-green-500/20 text-green-400',
  faction: 'bg-purple-500/20 text-purple-400',
  item: 'bg-amber-500/20 text-amber-400',
  skill: 'bg-red-500/20 text-red-400',
  concept: 'bg-cyan-500/20 text-cyan-400',
};

function ImportanceStars({ importance }: { importance: number }) {
  const stars = Math.min(5, Math.max(1, importance));
  return (
    <div className="flex items-center gap-0.5">
      {Array.from({ length: 5 }).map((_, i) => (
        <Star
          key={i}
          className={`w-3.5 h-3.5 ${
            i < stars ? 'text-amber-400 fill-amber-400' : 'text-slate-600'
          }`}
        />
      ))}
    </div>
  );
}

export default function EntityCard({ entity, attributes, events }: EntityCardProps) {
  const [copiedAlias, setCopiedAlias] = useState(false);
  const [showAllEvents, setShowAllEvents] = useState(false);

  const sortedEvents = [...events].sort((a, b) => a.chapter - b.chapter);
  const displayedEvents = showAllEvents ? sortedEvents : sortedEvents.slice(0, 5);

  function handleCopyAliases() {
    const text = [entity.canonical_name, ...entity.aliases].join('、');
    navigator.clipboard.writeText(text);
    setCopiedAlias(true);
    setTimeout(() => setCopiedAlias(false), 2000);
  }

  return (
    <div className="bg-slate-800 rounded-xl border border-slate-700 overflow-hidden">
      {/* 头部 */}
      <div className="p-6 border-b border-slate-700">
        <div className="flex items-start justify-between mb-3">
          <div className="flex items-center gap-3">
            <h2 className="text-xl font-bold text-white">{entity.canonical_name}</h2>
            <span className={`px-2 py-0.5 rounded-full text-xs font-medium ${TYPE_COLORS[entity.type]}`}>
              {TYPE_LABELS[entity.type]}
            </span>
            {entity.status && entity.status !== 'normal' && (
              <span className="px-2 py-0.5 rounded-full text-xs font-medium bg-slate-600/50 text-slate-300">
                {entity.status}
              </span>
            )}
          </div>
          <ImportanceStars importance={entity.importance} />
        </div>

        {/* 别名 */}
        {entity.aliases.length > 0 && (
          <div className="flex items-center gap-2 mt-2">
            <span className="text-xs text-slate-500">别名：</span>
            <div className="flex flex-wrap gap-1.5">
              {entity.aliases.map((alias, i) => (
                <span key={i} className="text-sm text-slate-300 bg-slate-700/50 px-2 py-0.5 rounded">
                  {alias}
                </span>
              ))}
            </div>
            <button
              onClick={handleCopyAliases}
              className="text-slate-500 hover:text-slate-300 transition-colors ml-1"
              title="复制所有别名"
            >
              {copiedAlias ? (
                <Check className="w-3.5 h-3.5 text-emerald-400" />
              ) : (
                <Copy className="w-3.5 h-3.5" />
              )}
            </button>
          </div>
        )}

        {/* 首次登场 */}
        <div className="flex items-center gap-2 mt-3 text-sm text-slate-400">
          <span>首次登场：</span>
          <ChapterAnchor bookId={entity.book_id} chapter={entity.first_chapter} />
          <ConfidenceBadge confidence={entity.confidence} />
        </div>
      </div>

      {/* 属性区域 */}
      {attributes.length > 0 && (
        <div className="p-6 border-b border-slate-700">
          <EntityAttributes attributes={attributes} bookId={entity.book_id} />
        </div>
      )}

      {/* 关键经历 */}
      {sortedEvents.length > 0 && (
        <div className="p-6 border-b border-slate-700">
          <h4 className="text-xs font-medium text-slate-500 uppercase tracking-wider mb-3">
            关键经历（按章节排序）
          </h4>
          <div className="space-y-2">
            {displayedEvents.map((event) => (
              <div
                key={event.id}
                className="flex items-start gap-3 py-1.5 px-2 rounded hover:bg-slate-700/30 transition-colors"
              >
                <ChapterAnchor bookId={entity.book_id} chapter={event.chapter} quote={event.quote} />
                <div className="flex-1 min-w-0">
                  <span className="text-sm text-slate-200">{event.title}</span>
                  {event.description && (
                    <p className="text-xs text-slate-400 mt-0.5 truncate">{event.description}</p>
                  )}
                </div>
                <ConfidenceBadge confidence={event.confidence} />
              </div>
            ))}
          </div>

          {sortedEvents.length > 5 && (
            <button
              onClick={() => setShowAllEvents(!showAllEvents)}
              className="mt-3 flex items-center gap-1 text-xs text-emerald-400 hover:text-emerald-300 transition-colors"
            >
              {showAllEvents ? (
                <>
                  <ChevronUp className="w-3.5 h-3.5" />
                  收起
                </>
              ) : (
                <>
                  <ChevronDown className="w-3.5 h-3.5" />
                  共 {sortedEvents.length} 件，点击展开
                </>
              )}
            </button>
          )}
        </div>
      )}

      {/* 底部操作 */}
      <div className="px-6 py-3 flex items-center justify-end">
        <button className="flex items-center gap-1.5 text-xs text-slate-400 hover:text-slate-200 transition-colors px-3 py-1.5 rounded hover:bg-slate-700/50">
          <Edit3 className="w-3.5 h-3.5" />
          校正信息
        </button>
      </div>
    </div>
  );
}
