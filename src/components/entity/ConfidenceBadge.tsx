import { AlertTriangle } from 'lucide-react';
import * as Tooltip from '@radix-ui/react-tooltip';
import { Confidence, QuoteValidation } from '../../types';

interface ConfidenceBadgeProps {
  confidence: Confidence;
  validation?: QuoteValidation;
}

export default function ConfidenceBadge({ confidence, validation }: ConfidenceBadgeProps) {
  if (confidence === 'high') {
    return null;
  }

  if (confidence === 'medium') {
    return (
      <span className="inline-flex items-center gap-0.5 px-1.5 py-0.5 rounded bg-yellow-500/10 text-yellow-400 text-xs">
        <AlertTriangle className="w-3 h-3" />
        <span className="sr-only">置信度中等</span>
      </span>
    );
  }

  // low confidence
  return (
    <Tooltip.Provider delayDuration={200}>
      <Tooltip.Root>
        <Tooltip.Trigger asChild>
          <span className="inline-flex items-center gap-0.5 px-1.5 py-0.5 rounded bg-slate-700/50 text-slate-500 text-xs cursor-help">
            <AlertTriangle className="w-3 h-3" />
            <AlertTriangle className="w-3 h-3" />
          </span>
        </Tooltip.Trigger>
        <Tooltip.Portal>
          <Tooltip.Content
            className="bg-slate-700 text-slate-200 text-xs px-3 py-1.5 rounded-lg shadow-lg"
            sideOffset={5}
          >
            置信度低，可能不准确
            {validation && <span className="ml-1 text-slate-400">({validation})</span>}
            <Tooltip.Arrow className="fill-slate-700" />
          </Tooltip.Content>
        </Tooltip.Portal>
      </Tooltip.Root>
    </Tooltip.Provider>
  );
}
