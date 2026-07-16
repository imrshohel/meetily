import { describe, expect, test } from "bun:test";
import {
  DISPLAY_CONFIDENCE_THRESHOLD,
  transcriptSourceLabel,
  isUncertainSource,
  transcriptSourceTooltip,
  formatTranscriptLine,
} from "../../src/lib/transcriptSource";
import type { Transcript } from "../../src/types";

describe("transcriptSourceLabel", () => {
  test("confident microphone -> Me", () => {
    expect(transcriptSourceLabel("microphone", 0.94)).toBe("Me");
  });
  test("confident system -> Guest", () => {
    expect(transcriptSourceLabel("system", 0.9)).toBe("Guest");
  });
  test("mixed / unknown -> Guest", () => {
    expect(transcriptSourceLabel("mixed", 0.9)).toBe("Guest");
    expect(transcriptSourceLabel("unknown", 0.9)).toBe("Guest");
  });
  test("low-confidence microphone -> Guest (never a false Me)", () => {
    expect(transcriptSourceLabel("microphone", DISPLAY_CONFIDENCE_THRESHOLD - 0.01)).toBe("Guest");
    expect(transcriptSourceLabel("microphone", 0.1)).toBe("Guest");
  });
  test("no attribution -> null (no badge)", () => {
    expect(transcriptSourceLabel(null, 0.9)).toBeNull();
    expect(transcriptSourceLabel(undefined, undefined)).toBeNull();
  });
  test("non-finite / out-of-range confidence -> Guest, never Me", () => {
    expect(transcriptSourceLabel("microphone", Number.NaN)).toBe("Guest");
    expect(transcriptSourceLabel("microphone", 1.5)).toBe("Guest");
  });
});

describe("isUncertainSource", () => {
  test("confident Me is not uncertain", () => {
    expect(isUncertainSource("microphone", 0.94)).toBe(false);
  });
  test("confident system Guest is not uncertain", () => {
    expect(isUncertainSource("system", 0.9)).toBe(false);
  });
  test("mixed / unknown Guest is uncertain", () => {
    expect(isUncertainSource("mixed", 0.9)).toBe(true);
    expect(isUncertainSource("unknown", 0.4)).toBe(true);
  });
  test("low-confidence (fell back to Guest) is uncertain", () => {
    expect(isUncertainSource("microphone", 0.3)).toBe(true);
  });
  test("no attribution is not uncertain (no badge)", () => {
    expect(isUncertainSource(null, null)).toBe(false);
  });
});

describe("transcriptSourceTooltip", () => {
  test("formats source + confidence percent", () => {
    expect(transcriptSourceTooltip("microphone", 0.91)).toBe("Source: Microphone (91% confidence)");
    expect(transcriptSourceTooltip("mixed", 0.41)).toBe("Source: Mixed (41% confidence)");
  });
  test("source only when confidence missing", () => {
    expect(transcriptSourceTooltip("system", null)).toBe("Source: System");
  });
  test("null when no attribution", () => {
    expect(transcriptSourceTooltip(null, 0.9)).toBeNull();
  });
});

describe("formatTranscriptLine", () => {
  const base = { id: "1", text: "hello", timestamp: "14:30:05" } as Transcript;
  test("prefixes Me: / Guest: when labelled", () => {
    expect(formatTranscriptLine({ ...base, audio_source: "microphone", source_confidence: 0.94 }, "00:04"))
      .toBe("00:04 Me: hello");
    expect(formatTranscriptLine({ ...base, audio_source: "system", source_confidence: 0.9 }, "00:11"))
      .toBe("00:11 Guest: hello");
  });
  test("omits prefix when unlabelled", () => {
    expect(formatTranscriptLine({ ...base }, "00:34")).toBe("00:34 hello");
  });
});
