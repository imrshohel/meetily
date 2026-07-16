import React from 'react';
import {
  transcriptSourceLabel,
  isUncertainSource,
  transcriptSourceTooltip,
} from '@/lib/transcriptSource';

/**
 * Feature 001 — inline per-segment source badge. Reproduces the LOCKED mockup
 * (`specs/001-speaker-labels/mockups/speaker-labels.html`) regions 1–5:
 *   1) `Me` (blue pill)   2) `Guest` (grey pill)   3) `Guest`-uncertain (grey pill + dashed outline)
 *   4) no badge when there is no channel data   5) hover tooltip (source + confidence).
 * App pill tokens (rounded-full) — deliberately not #539's bordered tag.
 */
export interface SourceBadgeProps {
  audioSource?: string | null;
  sourceConfidence?: number | null;
  className?: string;
}

export function SourceBadge({ audioSource, sourceConfidence, className = '' }: SourceBadgeProps) {
  const label = transcriptSourceLabel(audioSource, sourceConfidence);
  if (!label) {
    return null; // region 4 — no channel data / feature off → render nothing (text unaffected)
  }
  const uncertain = isUncertainSource(audioSource, sourceConfidence);
  const tooltip = transcriptSourceTooltip(audioSource, sourceConfidence) ?? undefined;
  const color = label === 'Me' ? 'bg-blue-100 text-blue-700' : 'bg-gray-100 text-gray-600';
  // Accessible name carries the source + confidence so the state is not conveyed by colour alone (a11y).
  const accessibleName = `Speaker: ${label}${uncertain ? ' (uncertain)' : ''}${tooltip ? ` — ${tooltip}` : ''}`;

  return (
    <span
      title={tooltip}
      aria-label={accessibleName}
      className={`inline-flex items-center rounded-full px-2 py-0.5 text-[12px] font-medium ${color} ${className}`.trim()}
      style={uncertain ? { outline: '1px dashed #cbd5e1', outlineOffset: '1px' } : undefined}
    >
      {label}
    </span>
  );
}

export default SourceBadge;
