import { useState } from 'react';
import { ChevronDown, ChevronRight, Quote } from 'lucide-react';
import { EntityAttribute } from '../../types';
import ChapterAnchor from './ChapterAnchor';
import ConfidenceBadge from './ConfidenceBadge';

interface EntityAttributesProps {
  attributes: EntityAttribute[];
  bookId: string;
}

// 属性分组配置
const ATTRIBUTE_GROUPS: Record<string, { label: string; keys: string[] }> = {
  basic: {
    label: '基本信息',
    keys: ['年龄', '性别', '出身', '身份', '种族', '外貌', '性格'],
  },
  cultivation: {
    label: '修炼相关',
    keys: ['境界', '等级', '功法', '武技', '血脉', '体质', '灵根'],
  },
};

function getGroupForKey(key: string): string {
  for (const [group, config] of Object.entries(ATTRIBUTE_GROUPS)) {
    if (config.keys.some((k) => key.includes(k))) {
      return group;
    }
  }
  return 'other';
}

function groupAttributes(attributes: EntityAttribute[]): Record<string, EntityAttribute[]> {
  const groups: Record<string, EntityAttribute[]> = {
    basic: [],
    cultivation: [],
    other: [],
  };

  for (const attr of attributes) {
    const group = getGroupForKey(attr.key);
    if (!groups[group]) groups[group] = [];
    groups[group].push(attr);
  }

  return groups;
}

const GROUP_LABELS: Record<string, string> = {
  basic: '基本信息',
  cultivation: '修炼相关',
  other: '其他属性',
};

export default function EntityAttributes({ attributes, bookId }: EntityAttributesProps) {
  const groups = groupAttributes(attributes);

  return (
    <div className="space-y-4">
      {Object.entries(groups).map(([groupKey, attrs]) => {
        if (attrs.length === 0) return null;
        return (
          <AttributeGroup
            key={groupKey}
            label={GROUP_LABELS[groupKey] || groupKey}
            attributes={attrs}
            bookId={bookId}
          />
        );
      })}
    </div>
  );
}

interface AttributeGroupProps {
  label: string;
  attributes: EntityAttribute[];
  bookId: string;
}

function AttributeGroup({ label, attributes, bookId }: AttributeGroupProps) {
  return (
    <div>
      <h4 className="text-xs font-medium text-slate-500 uppercase tracking-wider mb-2">
        {label}
      </h4>
      <div className="space-y-1.5">
        {attributes.map((attr) => (
          <AttributeRow key={attr.id} attribute={attr} bookId={bookId} />
        ))}
      </div>
    </div>
  );
}

interface AttributeRowProps {
  attribute: EntityAttribute;
  bookId: string;
}

function AttributeRow({ attribute, bookId }: AttributeRowProps) {
  const [showQuote, setShowQuote] = useState(false);

  return (
    <div className="group">
      <div className="flex items-center gap-2 py-1 px-2 rounded hover:bg-slate-700/30 transition-colors">
        <span className="text-sm text-slate-400 min-w-[4rem]">{attribute.key}</span>
        <span className="text-sm text-slate-200 flex-1">{attribute.value}</span>
        <ConfidenceBadge confidence={attribute.confidence} validation={attribute.validation} />
        <ChapterAnchor bookId={bookId} chapter={attribute.chapter} quote={attribute.quote} />
        {attribute.quote && (
          <button
            onClick={() => setShowQuote(!showQuote)}
            className="text-slate-500 hover:text-slate-300 transition-colors"
            title="查看原文引用"
          >
            {showQuote ? (
              <ChevronDown className="w-3.5 h-3.5" />
            ) : (
              <ChevronRight className="w-3.5 h-3.5" />
            )}
          </button>
        )}
      </div>
      {showQuote && attribute.quote && (
        <div className="ml-4 mt-1 mb-2 px-3 py-2 bg-slate-700/30 rounded border-l-2 border-emerald-500/50">
          <div className="flex items-start gap-1.5">
            <Quote className="w-3 h-3 text-slate-500 mt-0.5 flex-shrink-0" />
            <p className="text-xs text-slate-400 italic leading-relaxed">{attribute.quote}</p>
          </div>
        </div>
      )}
    </div>
  );
}
