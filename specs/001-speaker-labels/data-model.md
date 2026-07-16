# Data Model: Speaker Source Labels (Me / Guest)

## Entities

### Transcript Segment (extended — existing entity)

A unit of transcribed speech, persisted in the `transcripts` table and cached in IndexedDB. This
feature adds two **nullable** attributes; all existing fields are unchanged.

| Field | Type | New? | Notes |
|-------|------|------|-------|
| id | TEXT PK | — | existing |
| meeting_id | TEXT FK → meetings | — | existing, `ON DELETE CASCADE` |
| transcript | TEXT | — | segment text (unchanged) |
| timestamp | TEXT | — | existing |
| audio_start_time / audio_end_time / duration | REAL? | — | existing (audio-sync fields) |
| **audio_source** | TEXT? | **yes** | one of `microphone` \| `system` \| `mixed` \| `unknown`; **NULL = attribution unavailable** |
| **source_confidence** | REAL? | **yes** | 0.0–1.0; NULL when `audio_source` is NULL or confidence is not finite |

**Validation rules**
- `audio_source` ∈ {`microphone`,`system`,`mixed`,`unknown`} or NULL (enforced by a `CHECK`
  constraint + Rust normalization).
- `source_confidence`: finite and clamped to `[0,1]`; set to NULL if `audio_source` is NULL, or if
  the raw value is non-finite / out of range (mirrors #539's `normalize_transcript_source_fields`).
- **NULL is distinct from `unknown`**: NULL = "we did not attribute this segment" (feature off,
  imported, pre-feature); `unknown` = "attributed, but the source could not be determined".
- **No back-fill**: existing rows keep `audio_source = NULL` forever (FR-007, SC-005).

### Source Label (derived — presentation only, not stored)

Computed in the frontend from `(audio_source, source_confidence)`; never persisted.

| Value | Derivation |
|-------|-----------|
| `Me` | `audio_source = microphone` AND `source_confidence ≥ 0.55` |
| `Guest` | `audio_source ∈ {system, mixed, unknown}` OR (`microphone` AND `confidence < 0.55`) |
| `null` (no badge) | `audio_source IS NULL` |
| `isUncertain` (style flag only) | label = `Guest` AND (`audio_source ∈ {mixed, unknown}` OR `confidence < 0.55`) → renders the dashed outline |

`DISPLAY_CONFIDENCE_THRESHOLD = 0.55` (single constant, shared with the backend `display_label`).

> **Terminology**: the no-label state appears as **`none` / `null` / "unlabelled" / "no badge"** across
> these docs — all synonyms for "no `audio_source`" (renders no badge).

### Speaker-Labels Setting

| Field | Type | Default | Notes |
|-------|------|---------|-------|
| speaker_labels_enabled | boolean | **true** | persisted in the existing settings store; read at recording start |

## Relationships

```
meetings 1 ──< transcripts (segments)         [existing; audio_source/source_confidence added to child]
settings: speaker_labels_enabled              [singleton preference; gates whether attribution runs]
```

## Lifecycle / State transitions

```
Recording start ─→ read speaker_labels_enabled
   │
   ├─ enabled  ─→ per VAD segment: classify_segment() → audio_source + confidence
   │                 └─→ emitted on TranscriptUpdate ─→ persisted (transcripts.audio_source/confidence)
   │                        └─→ frontend derives Me / Guest / uncertain ─→ badge + tooltip + copy/summary
   │
   └─ disabled ─→ segment emitted/persisted with audio_source = NULL ─→ no badge (identical transcript text)

Imported / re-transcribed / pre-feature segments ─→ audio_source = NULL (never back-filled) ─→ no badge
```

## Migration (schema delta)

```sql
-- <next-timestamp>_add_transcript_audio_source.sql
-- (name it with the next timestamp per the existing frontend/src-tauri/migrations/ convention)
ALTER TABLE transcripts ADD COLUMN audio_source TEXT
  CHECK (audio_source IS NULL OR audio_source IN ('microphone','system','mixed','unknown'));
ALTER TABLE transcripts ADD COLUMN source_confidence REAL
  CHECK (source_confidence IS NULL OR (source_confidence >= 0.0 AND source_confidence <= 1.0));
-- Both nullable, no default backfill: existing rows remain NULL (= attribution unavailable).
```
