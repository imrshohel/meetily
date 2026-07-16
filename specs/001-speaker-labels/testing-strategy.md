# Testing Strategy: Speaker Source Labels (Me / Guest)

**Branch**: `001-speaker-labels` | **Plan**: [plan.md](./plan.md)

Constitution **Principle III (Test-First, NON-NEGOTIABLE)**: the classifier, the label mapper, and the
migration are core logic and MUST ship with tests that exercise **both a success path and ≥1
failure/edge path**, written before implementation. Frameworks: `cargo test` (Rust) and **`bun test`**
for TS — the repo's existing convention uses the `bun:test` API (see `frontend/tests/lib/*.test.ts`),
plus `@testing-library/react` + `happy-dom` for the `<SourceBadge>` component test (added in setup task
T003). PR #539 shipped equivalents (`source_attribution` unit tests + `tests/lib/transcriptSource.test.ts`)
— reuse/adapt them.

## Rust unit tests — `audio/source_attribution.rs`

| Test | Asserts | Path |
|------|---------|------|
| mic dominant → `microphone` | high mic energy, low system → `microphone`, confidence high | success |
| system dominant → `system` | low mic, high system → `system` | success |
| both active / alternating → `mixed` | overlap ≥ margins → `mixed`, not `microphone` | edge |
| silence / no energy → `unknown` | no usable energy → `unknown`, low/none confidence | edge |
| **cross-talk never fakes `microphone`** | system loud + mic bleed → `system`/`mixed`, **never `microphone`** | failure-guard (SC-002) |
| confidence clamped | out-of-range/NaN inputs normalize to a valid `[0,1]`/NULL | edge |

## Rust — persistence / normalization (`api.rs`, `repositories/transcript.rs`)

- `normalize_transcript_source_fields`: valid source passes; unknown-enum → NULL; NaN/>1 confidence → NULL.
- INSERT + SELECT round-trips `audio_source`/`source_confidence` (including NULL).
- Migration applies cleanly; existing rows read back with NULL (no back-fill).

## TS unit tests — `lib/transcriptSource.ts`

| Test | Asserts |
|------|---------|
| `microphone` + conf ≥ 0.55 → `Me` | success |
| `system` / `mixed` / `unknown` → `Guest` | success |
| `microphone` + conf < 0.55 → `Guest` (never a false Me) | failure-guard |
| `audio_source = null` → `null` (no badge) | edge |
| `isUncertainSource` true for mixed/unknown/low-conf Guest, false for confident cases | edge |
| tooltip formats "Source: Microphone (94% confidence)"; null when no source | success/edge |
| `formatTranscriptLine` adds `Me:`/`Guest:`; omits prefix when unlabelled | success/edge |

## Component tests — `<SourceBadge>` + transcript views

- Renders blue `Me` / grey `Guest` pill; dashed outline when `uncertain`.
- Renders **nothing** when label is null (segment text unaffected).
- Accessible name includes source + confidence (not colour-only).

## Integration / acceptance (mapped to user stories)

| User story | Test |
|-----------|------|
| **US1** (live labels) | recording with separate mic/system → mic segments `Me`, system segments `Guest`, uncertain → `Guest` never `Me` (AS1–3) |
| **US2** (persistence) | stop → reopen meeting → same labels present; copy includes `Me:`/`Guest:`; summary input includes labels |
| **US3** (toggle) | toggle off → segments persist NULL, no badge, **transcript text/timing identical** to on (SC-004); change applies next recording, not in-progress |
| **FR-007 / SC-005** | imported audio + pre-feature meeting → 100% segments unlabelled |

## Coverage targets

- New Rust module `source_attribution.rs` + the TS mapper: **every branch** of the classification and
  mapping logic covered (success + failure/edge), per Principle III.
- The SC-002 "never a false Me" guard and the SC-004 "identical when off" guarantee each have a
  dedicated test — these are the two trust/safety invariants.

## Out of test scope

- Absolute attribution accuracy across real hardware (SC-001's 90%) is validated by manual/field
  testing, not unit tests (it depends on the user's audio setup); unit tests assert the *logic and
  conservative invariants*, not real-world acoustic accuracy.
- **SC-003 (no perceptible latency)** is guaranteed by design (classification runs over
  already-buffered per-stream energy, O(covered-frames), no extra audio pass) and sanity-checked in
  T011 — not a wall-clock benchmark.
- **SC-006 (a user can identify their own lines)** is an adoption/outcome metric verified by a manual
  "find what you said" check, not an automated test.
