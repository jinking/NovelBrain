import { EventType } from '../../types';

const EVENT_TYPES: { value: EventType; label: string; color: string; bgClass: string }[] = [
  { value: 'milestone', label: '里程碑', color: 'bg-emerald-500', bgClass: 'bg-emerald-500/20 text-emerald-400 border-emerald-500/50' },
  { value: 'battle', label: '战斗', color: 'bg-red-500', bgClass: 'bg-red-500/20 text-red-400 border-red-500/50' },
  { value: 'breakthrough', label: '突破', color: 'bg-amber-500', bgClass: 'bg-amber-500/20 text-amber-400 border-amber-500/50' },
  { value: 'acquire', label: '获得', color: 'bg-blue-500', bgClass: 'bg-blue-500/20 text-blue-400 border-blue-500/50' },
  { value: 'death', label: '死亡', color: 'bg-slate-500', bgClass: 'bg-slate-500/20 text-slate-400 border-slate-500/50' },
  { value: 'romance', label: '感情', color: 'bg-pink-500', bgClass: 'bg-pink-500/20 text-pink-400 border-pink-500/50' },
  { value: 'revelation', label: '揭秘', color: 'bg-purple-500', bgClass: 'bg-purple-500/20 text-purple-400 border-purple-500/50' },
];

interface EventFilterProps {
  activeTypes: Set<EventType>;
  onToggleType: (type: EventType) => void;
  minImportance: number;
  onImportanceChange: (value: number) => void;
}

export default function EventFilter({
  activeTypes,
  onToggleType,
  minImportance,
  onImportanceChange,
}: EventFilterProps) {
  return (
    <div className="flex items-center gap-4 flex-wrap">
      {/* 事件类型标签 */}
      <div className="flex items-center gap-2 flex-wrap">
        <span className="text-xs text-slate-500 font-medium mr-1">类型筛选</span>
        {EVENT_TYPES.map((et) => {
          const isActive = activeTypes.has(et.value);
          return (
            <button
              key={et.value}
              onClick={() => onToggleType(et.value)}
              className={`inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md text-xs font-medium border transition-all ${
                isActive
                  ? et.bgClass
                  : 'bg-slate-800 text-slate-500 border-slate-700 opacity-50 hover:opacity-75'
              }`}
            >
              <span className={`w-2 h-2 rounded-full ${et.color}`} />
              {et.label}
            </button>
          );
        })}
      </div>

      {/* 重要性阈值 */}
      <div className="flex items-center gap-2 ml-auto">
        <span className="text-xs text-slate-500">重要性 ≥ {minImportance}</span>
        <input
          type="range"
          min={1}
          max={10}
          value={minImportance}
          onChange={(e) => onImportanceChange(Number(e.target.value))}
          className="w-24 h-1.5 bg-slate-700 rounded-lg appearance-none cursor-pointer accent-emerald-500"
        />
      </div>
    </div>
  );
}
