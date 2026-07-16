import { afterEach, describe, expect, test } from "bun:test";
import { cleanup, render, screen } from "@testing-library/react";
import { SourceBadge } from "@/components/SourceBadge";

// Feature 001 (T010) — DOM component test for the shared <SourceBadge>.
// Verifies it reproduces the LOCKED mockup regions 1-5
// (specs/001-speaker-labels/mockups/speaker-labels.html):
//   1) Me (blue pill)  2) Guest (grey pill)  3) Guest-uncertain (grey pill + dashed outline)
//   4) no render when there is no channel data  5) hover tooltip (source + confidence).

afterEach(() => cleanup());

describe("SourceBadge", () => {
  test("region 1 — confident microphone renders 'Me' as a blue pill", () => {
    render(<SourceBadge audioSource="microphone" sourceConfidence={0.94} />);
    const badge = screen.getByText("Me");
    expect(badge.className).toContain("bg-blue-100");
    expect(badge.className).toContain("text-blue-700");
    expect(badge.className).toContain("rounded-full");
  });

  test("region 2 — confident system renders 'Guest' as a grey pill", () => {
    render(<SourceBadge audioSource="system" sourceConfidence={0.9} />);
    const badge = screen.getByText("Guest");
    expect(badge.className).toContain("bg-gray-100");
    expect(badge.className).toContain("text-gray-600");
    expect(badge.getAttribute("style") ?? "").not.toContain("dashed");
  });

  test("region 3 — uncertain Guest (mixed) gets a dashed outline", () => {
    render(<SourceBadge audioSource="mixed" sourceConfidence={0.9} />);
    const badge = screen.getByText("Guest");
    expect(badge.getAttribute("style") ?? "").toContain("dashed");
  });

  test("region 3b — low-confidence microphone falls back to Guest + dashed (never a false Me)", () => {
    render(<SourceBadge audioSource="microphone" sourceConfidence={0.3} />);
    expect(screen.queryByText("Me")).toBeNull();
    const badge = screen.getByText("Guest");
    expect(badge.getAttribute("style") ?? "").toContain("dashed");
  });

  test("region 4 — no attribution renders nothing", () => {
    const { container } = render(<SourceBadge audioSource={null} sourceConfidence={null} />);
    expect(container.innerHTML).toBe("");
  });

  test("region 5 — hover tooltip carries source + confidence", () => {
    render(<SourceBadge audioSource="microphone" sourceConfidence={0.91} />);
    expect(screen.getByText("Me").getAttribute("title")).toBe(
      "Source: Microphone (91% confidence)",
    );
  });

  test("a11y — accessible name conveys the source, not colour alone", () => {
    render(<SourceBadge audioSource="system" sourceConfidence={0.9} />);
    expect(screen.getByText("Guest").getAttribute("aria-label") ?? "").toContain("Guest");
  });
});
