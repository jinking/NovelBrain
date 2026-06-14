import { useEffect, useRef, useState } from 'react';

interface HighlightQuoteProps {
  quote: string;
  content: string;
}

export default function HighlightQuote({ quote, content }: HighlightQuoteProps) {
  const markerRef = useRef<HTMLDivElement>(null);
  const [visible, setVisible] = useState(true);

  useEffect(() => {
    if (!quote || !content.includes(quote)) {
      setVisible(false);
      return;
    }

    setVisible(true);

    // 延迟滚动到高亮位置
    const timer = setTimeout(() => {
      if (markerRef.current) {
        markerRef.current.scrollIntoView({
          behavior: 'smooth',
          block: 'center',
        });
      }
    }, 300);

    // 3 秒后淡出提示
    const fadeTimer = setTimeout(() => {
      setVisible(false);
    }, 3000);

    return () => {
      clearTimeout(timer);
      clearTimeout(fadeTimer);
    };
  }, [quote, content]);

  if (!visible || !quote) return null;

  return (
    <div
      ref={markerRef}
      className="mb-4 px-4 py-3 bg-emerald-500/10 border border-emerald-500/30 rounded-lg transition-opacity duration-500"
      style={{ opacity: visible ? 1 : 0 }}
    >
      <p className="text-xs text-emerald-400 font-medium mb-1">定位到引用</p>
      <p className="text-sm text-slate-300 italic line-clamp-2">"{quote}"</p>
    </div>
  );
}
