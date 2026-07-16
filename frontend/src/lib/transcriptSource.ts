import type { Transcript } from '@/types';

/**
 * Feature 001 — Transcript speaker source labels (Me / Guest).
 * Ported from upstream PR #539's `transcriptSource.ts`, with the deltas from `/3.clarify`:
 *   - display wording is **Me / Guest** (was Me/Speaker),
 *   - an added `isUncertainSource()` helper drives the dashed-outline cue on uncertain Guests.
 * The mapping is intentionally binary + conservative: a confident microphone becomes "Me"; everything
 * else (system, mixed, unknown, or below-threshold) becomes "Guest", so a false "Me" is impossible.
 */
export const DISPLAY_CONFIDENCE_THRESHOLD = 0.55;

/**
 * Map a segment's raw attribution to the BINARY presentation label. Returns `null` when there is no
 * attribution at all (`audio_source` missing/NULL — pre-feature, imported, re-transcribed, or feature
 * off), so the UI renders no badge and copy/summary omit the label rather than fabricating one.
 */
export function transcriptSourceLabel(
  audioSource?: string | null,
  sourceConfidence?: number | null,
): 'Me' | 'Guest' | null {
  if (audioSource == null) {
    return null;
  }
  if (
    typeof sourceConfidence !== 'number'
    || !Number.isFinite(sourceConfidence)
    || sourceConfidence > 1
    || sourceConfidence < DISPLAY_CONFIDENCE_THRESHOLD
  ) {
    return 'Guest';
  }
  switch (audioSource) {
    case 'microphone':
      return 'Me';
    case 'system':
    default:
      return 'Guest';
  }
}

/**
 * True when a `Guest` label is uncertain — the source is `mixed`/`unknown`, or a microphone/other
 * source fell below the confidence threshold. Drives ONLY the dashed-outline style cue; it never
 * changes the label. Confident `system` and confident `microphone` are NOT uncertain.
 */
export function isUncertainSource(
  audioSource?: string | null,
  sourceConfidence?: number | null,
): boolean {
  if (transcriptSourceLabel(audioSource, sourceConfidence) !== 'Guest') {
    return false;
  }
  if (audioSource === 'mixed' || audioSource === 'unknown') {
    return true;
  }
  if (
    typeof sourceConfidence !== 'number'
    || !Number.isFinite(sourceConfidence)
    || sourceConfidence < DISPLAY_CONFIDENCE_THRESHOLD
  ) {
    return true;
  }
  return false;
}

/**
 * Human-readable raw attribution for the badge tooltip: the underlying four-state `audio_source` plus
 * confidence, e.g. "Source: Microphone (91% confidence)". Does NOT collapse the state, so a hover over
 * a "Guest" badge reveals whether it was system, mixed, unknown, or a low-confidence microphone.
 * Returns `null` when there is no attribution (no tooltip attached).
 */
export function transcriptSourceTooltip(
  audioSource?: string | null,
  sourceConfidence?: number | null,
): string | null {
  if (audioSource == null) {
    return null;
  }
  const source = audioSource.charAt(0).toUpperCase() + audioSource.slice(1);
  if (typeof sourceConfidence === 'number' && Number.isFinite(sourceConfidence)) {
    const pct = Math.round(Math.max(0, Math.min(1, sourceConfidence)) * 100);
    return `Source: ${source} (${pct}% confidence)`;
  }
  return `Source: ${source}`;
}

/**
 * Format a transcript line for copy / AI-summary input, prefixed with the speaker label when present:
 * `"14:30:05 Me: ..."` / `"14:30:05 Guest: ..."`; unlabelled lines omit the prefix (FR-009).
 */
export function formatTranscriptLine(transcript: Transcript, formattedTime: string): string {
  const label = transcriptSourceLabel(transcript.audio_source, transcript.source_confidence);
  return label
    ? `${formattedTime} ${label}: ${transcript.text}`
    : `${formattedTime} ${transcript.text}`;
}
