import { useMemo } from 'react';
import { Search, User, MapPin, Shield, Sword, Sparkles, BookOpen, Star } from 'lucide-react';
import { Entity, EntityType } from '../../types';
import { useEntityStore } from '../../stores/entityStore';

const ENTITY_TYPES: { value: string; label: string; icon?: typeof User }[] = [
  { value: 'all', label: '全部' },
  { value: 'character', label: '人物', icon: User },
  { value: 'location', label: '地点', icon: MapPin },
  { value: 'faction', label: '势力', icon: Shield },
  { value: 'item', label: '物品', icon: Sword },
  { value: 'skill', label: '功法', icon: Sparkles },
  { value: 'concept', label: '概念', icon: BookOpen },
];

const TYPE_DOT_COLORS: Record<EntityType, string> = {
  character: 'bg-blue-400',
  location: 'bg-green-400',
  faction: 'bg-purple-400',
  item: 'bg-amber-400',
  skill: 'bg-red-400',
  concept: 'bg-cyan-400',
};

interface EntityListProps {
  entities: Entity[];
  selectedId: string | null;
  onSelect: (entity: Entity) => void;
}

export default function EntityList({ entities, selectedId, onSelect }: EntityListProps) {
  const { typeFilter, searchQuery, setTypeFilter, setSearchQuery } = useEntityStore();

  const filteredEntities = useMemo(() => {
    let result = [...entities];

    // 类型筛选
    if (typeFilter !== 'all') {
      result = result.filter((e) => e.type === typeFilter);
    }

    // 搜索
    if (searchQuery.trim()) {
      const q = searchQuery.trim().toLowerCase();
      result = result.filter(
        (e) =>
          e.canonical_name.toLowerCase().includes(q) ||
          e.aliases.some((a) => a.toLowerCase().includes(q))
      );
    }

    // 按重要性排序（高到低）
    result.sort((a, b) => b.importance - a.importance);

    return result;
  }, [entities, typeFilter, searchQuery]);

  return (
    <div className="flex flex-col h-full">
      {/* 搜索框 */}
      <div className="p-3 border-b border-slate-700">
        <div className="relative">
          <Search className="absolute left-2.5 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-500" />
          <input
            type="text"
            placeholder="搜索名称或别名..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            className="w-full pl-8 pr-3 py-1.5 bg-slate-700/50 border border-slate-600 rounded-lg text-sm text-slate-200 placeholder:text-slate-500 focus:outline-none focus:ring-1 focus:ring-emerald-500/50 focus:border-emerald-500/50"
          />
        </div>
      </div>

      {/* 类型筛选 */}
      <div className="px-3 py-2 border-b border-slate-700">
        <div className="flex flex-wrap gap-1">
          {ENTITY_TYPES.map((type) => {
            const isActive = typeFilter === type.value;
            const Icon = type.icon;
            return (
              <button
                key={type.value}
                onClick={() => setTypeFilter(type.value)}
                className={`flex items-center gap-1 px-2 py-1 rounded text-xs font-medium transition-colors ${
                  isActive
                    ? 'bg-emerald-600/20 text-emerald-400 ring-1 ring-emerald-500/30'
                    : 'text-slate-400 hover:bg-slate-700 hover:text-slate-300'
                }`}
              >
                {Icon && <Icon className="w-3 h-3" />}
                {type.label}
              </button>
            );
          })}
        </div>
      </div>

      {/* 列表 */}
      <div className="flex-1 overflow-y-auto">
        {filteredEntities.length === 0 ? (
          <div className="flex flex-col items-center justify-center py-12 text-center px-4">
            <User className="w-8 h-8 text-slate-600 mb-2" />
            <p className="text-sm text-slate-500">没有找到匹配的实体</p>
          </div>
        ) : (
          <div className="py-1">
            {filteredEntities.map((entity) => (
              <button
                key={entity.id}
                onClick={() => onSelect(entity)}
                className={`w-full text-left px-3 py-2.5 flex items-center gap-3 transition-colors ${
                  selectedId === entity.id
                    ? 'bg-emerald-600/10 border-r-2 border-emerald-400'
                    : 'hover:bg-slate-700/50'
                }`}
              >
                {/* 类型圆点 */}
                <span className={`w-2 h-2 rounded-full flex-shrink-0 ${TYPE_DOT_COLORS[entity.type]}`} />

                {/* 信息 */}
                <div className="flex-1 min-w-0">
                  <div className="flex items-center gap-2">
                    <span className={`text-sm font-medium truncate ${
                      selectedId === entity.id ? 'text-emerald-400' : 'text-slate-200'
                    }`}>
                      {entity.canonical_name}
                    </span>
                  </div>
                  <div className="flex items-center gap-2 mt-0.5">
                    <span className="text-xs text-slate-500">第 {entity.first_chapter} 章</span>
                  </div>
                </div>

                {/* 重要性星级 */}
                <div className="flex items-center gap-0.5 flex-shrink-0">
                  {Array.from({ length: Math.min(5, entity.importance) }).map((_, i) => (
                    <Star key={i} className="w-2.5 h-2.5 text-amber-400 fill-amber-400" />
                  ))}
                </div>
              </button>
            ))}
          </div>
        )}
      </div>

      {/* 底部统计 */}
      <div className="px-3 py-2 border-t border-slate-700 text-xs text-slate-500">
        共 {filteredEntities.length} 个实体
        {typeFilter !== 'all' && ` · 筛选: ${ENTITY_TYPES.find(t => t.value === typeFilter)?.label}`}
      </div>
    </div>
  );
}
