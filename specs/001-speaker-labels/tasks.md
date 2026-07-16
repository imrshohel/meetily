# Tasks: Transcript Speaker Source Labels (Me / Guest)

**Input**: Design documents from `/specs/001-speaker-labels/` — consumed:
`plan.md`, `spec.md`, `research.md`, `data-model.md`, `backend-spec.md`, `frontend-spec.md`,
`contracts/ipc-and-schema.md`, `testing-strategy.md`, `quickstart.md`, and the **LOCKED mockup**
`mockups/speaker-labels.html` (binding visual contract) + `mockups/design-comparison.html` (decision).
Blueprint: upstream PR `Zackriya-Solutions/meetily#539`.

**Tests**: INCLUDED — `testing-strategy.md` was generated and Constitution III mandates Test-First for
this audio/DB core. Test tasks are written to FAIL first. **Runner: Rust `cargo test`; frontend `bun
test` (`bun:test` API — the repo's existing convention, e.g. `frontend/tests/lib/*.test.ts`).**

**Organization**: grouped by user story (US1 P1 → US2 P2 → US3 P3), each independently testable.

## Format: `[ID] [P?] [Story?] [Size] [Risk?] Description + file path`

---

## Phase 1: Setup (Shared Infrastructure)

- [ ] T001 [S] [risk] Add DB migration in `frontend/src-tauri/migrations/` — **use the next timestamped filename per the existing migration convention** (e.g. `20260717xxxxxx_add_transcript_audio_source.sql`); nullable `audio_source TEXT` + `source_confidence REAL` with CHECK constraints, **no back-fill** (per data-model.md §Migration).
- [ ] T002 [S] Register the new audio submodule: add `pub mod source_attribution;` in `frontend/src-tauri/src/audio/mod.rs`.
- [ ] T003 [S] Configure frontend test tooling: add a `"test": "bun test"` script to `frontend/package.json`, plus `@testing-library/react` + `happy-dom` dev deps for the `<SourceBadge>` component test. (Mapper/logic tests use `bun:test` natively like existing `tests/lib/*.test.ts`; the runner `bun` already exists — this only adds the DOM libs + convenience script.)

---

## Phase 2: Foundational (Blocking Prerequisites)

**⚠️ CRITICAL**: shared by ≥2 stories — must complete before US1/US2/US3.

- [ ] T004 [M] [risk] Write **FAILING** Rust unit tests (`cargo test`) in `frontend/src-tauri/src/audio/source_attribution.rs` (`#[cfg(test)]`): mic-dominant→`microphone`, system-dominant→`system`, overlap→`mixed`, silence→`unknown`, confidence clamp, and the **never-false-`microphone`** cross-talk guard (SC-002).
- [ ] T005 [L] [risk] Implement `SourceAttributionTimeline` + `classify_segment(start_ms,end_ms) -> (AudioSource, confidence)` in `frontend/src-tauri/src/audio/source_attribution.rs` (per-frame energy accumulation, dominance-ratio + dB-margin decision, alternation guard) per backend-spec.md; make T004 pass. (depends: T004)
- [ ] T006 [M] Extend Rust transcript model + IPC types: add `audio_source: Option<String>` + `source_confidence: Option<f64>` to `Transcript` (`frontend/src-tauri/src/database/models.rs`) and `TranscriptSegment`/`MeetingTranscript` (`frontend/src-tauri/src/api/api.rs`); add `normalize_transcript_source_fields()` + its `cargo test` unit tests (per contracts/ + data-model.md).
- [ ] T007 [P] [S] Add optional `audio_source` + `source_confidence` to the `Transcript` type in `frontend/src/types/index.ts`.
- [ ] T008 [P] [M] Write **FAILING** `bun:test` tests in `frontend/tests/lib/transcriptSource.test.ts`: `Me`/`Guest`/`null` mapping, low-confidence `microphone`→`Guest` (never a false Me), `isUncertainSource`, tooltip formatting, `formatTranscriptLine` prefixes.
- [ ] T009 [M] Implement `frontend/src/lib/transcriptSource.ts` — `transcriptSourceLabel`, `isUncertainSource`, `transcriptSourceTooltip`, `formatTranscriptLine`, `DISPLAY_CONFIDENCE_THRESHOLD = 0.55`; make T008 pass. (depends: T008)
- [ ] T010 [M] Create shared `<SourceBadge>` in `frontend/src/components/SourceBadge.tsx` + `bun test` component test (Testing Library + happy-dom) — **reproduces LOCKED mockup regions 1–5** per `mockups/speaker-labels.html`: `Me` (blue pill), `Guest` (grey pill), `Guest`-uncertain (grey pill + **dashed outline**), **no render when label null**, and the hover `title` tooltip (source + confidence). App pill tokens, not #539's bordered tag. (depends: T009, T003)

**Checkpoint**: engine + types + mapper + badge ready — stories can begin.

---

## Phase 3: User Story 1 — Live labels during a meeting (Priority: P1) 🎯 MVP

**Goal**: live transcript segments tagged `Me` (mic) / `Guest` (system), uncertain → `Guest` never `Me`.
**Independent Test**: record with separate mic + system audio; own lines show `Me`, system lines `Guest`, overlap `Guest` — never a false `Me` (spec AS1–3).

- [ ] T011 [P] [US1] [M] Write **FAILING** integration test (`cargo test`) for live attribution (spec AS1–3) — mic segment→`microphone`, system→`system`, overlap→`mixed`, cross-talk **never** `microphone` — in `frontend/src-tauri/src/audio/transcription/` test module. **Also assert SC-003**: `classify_segment` is O(covered-frames) with no extra audio decode/pass (a timing/allocation sanity check), so attribution adds no perceptible latency.
- [ ] T012 [US1] [L] [risk] Extend `AudioMixerRingBuffer::extract_window()` in `frontend/src-tauri/src/audio/pipeline.rs` to emit pre-normalization mic-energy + raw system-energy **alongside** the mixer windows, feeding the `SourceAttributionTimeline`; the mixed output path stays **byte-identical** (FR-002). (high-blast-radius file)
- [ ] T013 [US1] [M] In `frontend/src-tauri/src/audio/transcription/worker.rs`, call `classify_segment` per VAD speech segment and attach `audio_source`/`source_confidence` to the emitted `TranscriptUpdate` (replaces hard-coded `source='Audio'`). (depends: T005, T012)
- [ ] T014 [US1] [S] Carry `audio_source`/`source_confidence` onto live segments from the `transcript-update` event in `frontend/src/contexts/TranscriptContext.tsx`.
- [ ] T015 [US1] [S] Render `<SourceBadge>` per segment in the **live** transcript — `frontend/src/app/_components/TranscriptPanel.tsx` via `frontend/src/components/TranscriptView.tsx` + `VirtualizedTranscriptView.tsx` — **reproduces the LOCKED mockup Transcript region (live view)**. (depends: T010, T014)

**Checkpoint**: US1 fully functional — the MVP (live Me/Guest labels).

---

## Phase 4: User Story 2 — Labels persist on the saved meeting (Priority: P2)

**Goal**: saved transcript keeps labels; copy + summary carry them; imported/old + recovered stay correct.
**Independent Test**: stop → reopen → same labels; copy includes `Me:`/`Guest:`; imported audio unlabelled (SC-005).

- [ ] T016 [P] [US2] [M] Write **FAILING** integration test (`cargo test`): persist + reload round-trips `audio_source`/`source_confidence` (incl. NULL); imported / pre-feature segments stay unlabelled (SC-005). Test in `frontend/src-tauri/src/database/`.
- [ ] T017 [US2] [M] [risk] Persist the fields in `frontend/src-tauri/src/database/repositories/transcript.rs` — INSERT + SELECT `audio_source`/`source_confidence` (+ repo tests). (depends: T001, T006)
- [ ] T018 [US2] [M] Carry the fields through the frontend cache + pagination: `frontend/src/services/indexedDBService.ts` and `frontend/src/hooks/usePaginatedTranscripts.ts`.
- [ ] T019 [US2] [S] Render `<SourceBadge>` in the **saved** meeting transcript — `frontend/src/components/MeetingDetails/TranscriptPanel.tsx` — **reproduces the LOCKED mockup Transcript region (saved view)**. (depends: T010, T018)
- [ ] T020 [US2] [S] Carry `audio_source`/`source_confidence` through the **transcript-recovery** path so recovered (interrupted) transcripts keep their labels — `frontend/src/hooks/useTranscriptRecovery.ts` + `frontend/src/components/TranscriptRecovery/TranscriptRecovery.tsx`. (FR-004; PR #539 touched these files)
- [ ] T021 [P] [US2] [S] Include the `Me:`/`Guest:` prefix in copied transcript via `formatTranscriptLine` in `frontend/src/hooks/meeting-details/useCopyOperations.ts` (FR-009).
- [ ] T022 [P] [US2] [S] Include the labelled lines in the AI-summary input in `frontend/src/hooks/meeting-details/useSummaryGeneration.ts` (FR-009).

**Checkpoint**: US1 + US2 both work independently.

---

## Phase 5: User Story 3 — Turn the feature on/off (Priority: P3)

**Goal**: a default-ON Settings → Transcription toggle; off → no labels, identical transcript.
**Independent Test**: toggle off → no badge + transcript text/timing identical to on (SC-004); change applies to the next recording, not an in-progress one.

- [ ] T023 [P] [US3] [M] Write **FAILING** integration test (`cargo test`): toggle off → segments persist NULL, no badge, transcript text/timing **identical** to on (SC-004); toggling applies to the next recording, not in-progress. In `frontend/src-tauri/src/audio/`.
- [ ] T024 [US3] [S] Add `get_speaker_labels_enabled` / `set_speaker_labels_enabled` Tauri commands (default `true`) in the settings module + register in `frontend/src-tauri/src/lib.rs`.
- [ ] T025 [US3] [M] Gate attribution: read `speaker_labels_enabled` at recording start in `frontend/src-tauri/src/audio/transcription/worker.rs`; when off, **skip** `classify_segment` and emit/persist `audio_source = NULL` (Constitution V, SC-004). (depends: T013, T024)
- [ ] T026 [US3] [M] Add the **Settings → Transcription** toggle "Speaker labels (Me / Guest)" — default ON, "works best with headphones" hint — in the **Transcription tab of `frontend/src/app/settings/page.tsx`** (the transcription-settings surface, alongside `LanguageSelection` / model managers), bound to the commands — **reproduces the LOCKED mockup Settings → Transcription region (region 6)**. (depends: T024)

**Checkpoint**: all three stories independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [ ] T027 [P] [S] Coverage validation — every branch of `source_attribution.rs` + `transcriptSource.ts` covered (Constitution III): `cd frontend/src-tauri && cargo test` + `cd frontend && bun test`.
- [ ] T028 [P] [S] Accessibility — `<SourceBadge>` exposes an accessible name (source + confidence), never colour-only (frontend-spec.md §Accessibility).
- [ ] T029 [P] [S] Docs — mark Speaker Labelling **Level 1 shipped** in `docs/FEATURE_ANALYSIS.md`; verify `quickstart.md` manual-acceptance steps.
- [ ] T030 [M] **Mockup-fidelity verification** — check the built transcript badges (Me / Guest / uncertain / no-badge / tooltip) and the Settings toggle **section-by-section against the LOCKED `mockups/speaker-labels.html`**; does not pass until an exact match or an owner-approved exception (per-section ledger delegated to `/9.evaluate`).

---

## Dependencies & Execution Order

- **Setup (T001–T003)** → no deps. T003 (test tooling) unblocks the `bun test` tasks.
- **Foundational (T004–T010)** → after Setup; **blocks all stories**. Test-first: T004 before T005; T008 before T009; T009+T003 before T010.
- **US1 (T011–T015)** → after Foundational. T012 (pipeline) before T013 (worker); T014+T010 before T015.
- **US2 (T016–T022)** → after Foundational (needs T001, T006, T010). Independent of US1.
- **US3 (T023–T026)** → after Foundational. T024 before T025/T026. T025 depends on T013 (worker).
- **Polish (T027–T030)** → after the desired stories. T030 (fidelity) last.

## Parallel Opportunities

- Foundational: **T007 [P]** and **T008 [P]** run alongside the Rust track (T004–T006).
- Once Foundational done, **US1 / US2 / US3 can proceed in parallel** (different files, independently testable).
- Within US2: **T021 [P]** (copy) and **T022 [P]** (summary) run together.
- All FAILING test tasks (T011, T016, T023) [P] can be written in parallel up front.

## Implementation Strategy

- **MVP** = Setup + Foundational + **US1** → live Me/Guest labels. Stop, validate (SC-002/SC-003), demo.
- **Incremental**: + US2 (persistence, recovery, copy, summary) → + US3 (toggle) → Polish + fidelity check.
- **Cherry-pick lever**: T005/T006/T009 can start from PR #539's `source_attribution.rs` / `transcriptSource.ts` / migration, then apply the deltas (Me/Guest, pill visual, the new toggle).

## Mockup Region Coverage (LOCKED — every region has ≥1 task)

| # | LOCKED mockup region | Task(s) |
|---|----------------------|---------|
| 1 | Transcript badge `Me` (blue pill) | T010, T015 (live), T019 (saved) |
| 2 | Transcript badge `Guest` (grey pill) | T010, T015, T019 |
| 3 | Transcript badge `Guest`-uncertain (dashed) | T010, T015, T019 |
| 4 | Transcript — no badge (no data / off) | T010, T015, T019, T025 |
| 5 | Hover tooltip (source + confidence) | T010 |
| 6 | Settings → Transcription toggle | T026 |

All 6 regions covered; **no region unmapped, none simplified**. T030 verifies fidelity section-by-section.

## Notes

- 30 tasks: Setup 3 · Foundational 7 · US1 5 · US2 7 · US3 4 · Polish 4.
- Test tasks (T004, T008, T011, T016, T023) are written to FAIL before implementation (Constitution III).
- No cross-story dependencies that break independence; commit after each task or logical group.
