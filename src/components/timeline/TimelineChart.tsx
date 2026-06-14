import ReactECharts from 'echarts-for-react';
import { BookEvent, EventType } from '../../types';

// 事件类型到颜色的映射
const TYPE_COLORS: Record<EventType, string> = {
  milestone: '#10b981',   // emerald
  battle: '#ef4444',      // red
  breakthrough: '#f59e0b', // amber
  acquire: '#3b82f6',     // blue
  death: '#64748b',       // slate
  romance: '#ec4899',     // pink
  revelation: '#a855f7',  // purple
  conspiracy: '#6366f1',  // indigo
};

// Y轴分类标签
const TYPE_LABELS: string[] = ['里程碑', '战斗', '突破', '获得', '死亡', '感情', '揭秘'];
const TYPE_VALUES: EventType[] = ['milestone', 'battle', 'breakthrough', 'acquire', 'death', 'romance', 'revelation'];

function typeToY(type: EventType): number {
  const idx = TYPE_VALUES.indexOf(type);
  return idx >= 0 ? idx : 0;
}

interface TimelineChartProps {
  events: BookEvent[];
  onEventClick?: (event: BookEvent) => void;
}

export default function TimelineChart({ events, onEventClick }: TimelineChartProps) {
  const getOption = () => ({
    backgroundColor: 'transparent',
    tooltip: {
      trigger: 'item' as const,
      backgroundColor: '#1e293b',
      borderColor: '#334155',
      textStyle: { color: '#e2e8f0' },
      formatter: (params: any) => {
        const evt = events[params.dataIndex];
        if (!evt) return '';
        return `
          <div style="max-width: 280px">
            <div style="font-weight: bold; margin-bottom: 4px;">第${evt.chapter}章：${evt.title}</div>
            ${evt.description ? `<div style="font-size: 12px; color: #94a3b8; margin-bottom: 4px;">${evt.description}</div>` : ''}
            ${evt.quote ? `<div style="font-size: 11px; color: #64748b; font-style: italic; border-left: 2px solid #475569; padding-left: 6px;">"${evt.quote.slice(0, 80)}${evt.quote.length > 80 ? '...' : ''}"</div>` : ''}
          </div>
        `;
      },
    },
    grid: {
      left: '80px',
      right: '40px',
      top: '20px',
      bottom: '60px',
    },
    xAxis: {
      type: 'value' as const,
      name: '章节',
      nameTextStyle: { color: '#94a3b8' },
      min: 1,
      axisLine: { lineStyle: { color: '#334155' } },
      axisTick: { lineStyle: { color: '#334155' } },
      axisLabel: { color: '#94a3b8' },
      splitLine: { lineStyle: { color: '#1e293b' } },
    },
    yAxis: {
      type: 'category' as const,
      data: TYPE_LABELS,
      axisLine: { lineStyle: { color: '#334155' } },
      axisTick: { show: false },
      axisLabel: { color: '#94a3b8', fontSize: 12 },
    },
    dataZoom: [
      {
        type: 'slider' as const,
        xAxisIndex: 0,
        start: 0,
        end: 100,
        height: 20,
        bottom: 10,
        borderColor: '#334155',
        backgroundColor: '#1e293b',
        fillerColor: 'rgba(16, 185, 129, 0.15)',
        handleStyle: { color: '#10b981' },
        textStyle: { color: '#94a3b8' },
        dataBackground: {
          lineStyle: { color: '#334155' },
          areaStyle: { color: '#1e293b' },
        },
      },
      {
        type: 'inside' as const,
        xAxisIndex: 0,
      },
    ],
    series: [
      {
        type: 'scatter',
        symbolSize: (data: number[]) => Math.max(data[3] * 8, 12),
        data: events.map((e) => [e.chapter, typeToY(e.type), e.title, e.importance]),
        itemStyle: {
          color: (params: any) => {
            const evt = events[params.dataIndex];
            return evt ? TYPE_COLORS[evt.type] || '#64748b' : '#64748b';
          },
          shadowBlur: 6,
          shadowColor: 'rgba(0,0,0,0.3)',
        },
        emphasis: {
          itemStyle: {
            shadowBlur: 12,
            shadowColor: 'rgba(16, 185, 129, 0.5)',
            borderWidth: 2,
            borderColor: '#fff',
          },
        },
      },
    ],
  });

  const onChartClick = (params: any) => {
    if (params.dataIndex !== undefined && onEventClick) {
      const evt = events[params.dataIndex];
      if (evt) onEventClick(evt);
    }
  };

  return (
    <div className="w-full h-full min-h-[300px]">
      <ReactECharts
        option={getOption()}
        style={{ width: '100%', height: '100%' }}
        opts={{ renderer: 'canvas' }}
        onEvents={{ click: onChartClick }}
        theme="dark"
      />
    </div>
  );
}
