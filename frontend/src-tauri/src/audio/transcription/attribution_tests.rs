//! T011 — US1 live source-attribution integration tests (spec AS1–3, SC-002, SC-003).
//!
//! Drives the real [`SourceAttributionTimeline`] with synthesized mic-dominant,
//! system-dominant, simultaneous, alternating, and cross-talk windows, then checks
//! the exact `(Option<String>, Option<f32>)` attribution fields the transcription
//! worker attaches to each emitted `TranscriptUpdate` per VAD speech segment via the
//! [`segment_attribution_fields`] seam.
//!
//! The energy values mirror the classifier's own proven unit tests in
//! `source_attribution.rs` (e.g. balanced 0.5/0.5 → Mixed, mic 0.8 → Microphone), so
//! these assertions pin the *worker integration* contract, not the classifier itself.

use crate::audio::source_attribution::{SourceAttributionTimeline, TranscriptAudioSource};
use crate::audio::transcription::worker::segment_attribution_fields;

const SR: u32 = 48_000;
const FRAME: usize = 4_800; // 100 ms @ 48 kHz

fn constant(value: f32, len: usize) -> Vec<f32> {
    vec![value; len]
}

/// AS1: the user's own speech (mic-dominant) → `microphone` → wire "microphone".
#[test]
fn mic_dominant_segment_attributes_to_microphone() {
    let mut timeline = SourceAttributionTimeline::new();
    timeline.append_window(&constant(0.8, FRAME), &constant(0.03, FRAME), SR);

    let attribution = timeline.classify_segment(0.0, 100.0);
    assert_eq!(attribution.audio_source, TranscriptAudioSource::Microphone);

    let (source, confidence) = segment_attribution_fields(Some(attribution));
    assert_eq!(source.as_deref(), Some("microphone"));
    assert!(confidence.unwrap() >= 0.72);
}

/// AS2: the remote party (system-dominant) → `system` → wire "system".
#[test]
fn system_dominant_segment_attributes_to_system() {
    let mut timeline = SourceAttributionTimeline::new();
    timeline.append_window(&constant(0.03, FRAME), &constant(0.8, FRAME), SR);

    let attribution = timeline.classify_segment(0.0, 100.0);
    assert_eq!(attribution.audio_source, TranscriptAudioSource::System);

    let (source, _confidence) = segment_attribution_fields(Some(attribution));
    assert_eq!(source.as_deref(), Some("system"));
}

/// AS3 (simultaneous): both streams active in the same frames → `mixed`.
#[test]
fn simultaneous_active_segment_attributes_to_mixed() {
    let mut timeline = SourceAttributionTimeline::new();
    timeline.append_window(&constant(0.5, FRAME), &constant(0.5, FRAME), SR);

    let attribution = timeline.classify_segment(0.0, 100.0);
    assert_eq!(attribution.audio_source, TranscriptAudioSource::Mixed);

    let (source, _confidence) = segment_attribution_fields(Some(attribution));
    assert_eq!(source.as_deref(), Some("mixed"));
}

/// AS3 (turn-taking): mic then system across the segment → `mixed` via alternation.
#[test]
fn alternating_overlap_segment_attributes_to_mixed() {
    let mut timeline = SourceAttributionTimeline::new();
    timeline.append_window(&constant(0.7, FRAME * 2), &constant(0.03, FRAME * 2), SR);
    timeline.append_window(&constant(0.03, FRAME * 2), &constant(0.7, FRAME * 2), SR);

    let attribution = timeline.classify_segment(0.0, 400.0);
    assert_eq!(attribution.audio_source, TranscriptAudioSource::Mixed);
}

/// SC-002: cross-talk / bleed where the mic is only *slightly* louder than the system
/// must NEVER be a confident `microphone` (attributing the remote party's words to the
/// user is the worst failure). It resolves to `mixed`.
#[test]
fn crosstalk_never_false_microphone() {
    let mut timeline = SourceAttributionTimeline::new();
    // Mic louder, but a loud simultaneous system bleed keeps mic_ratio (~0.66) below the
    // microphone dominance threshold, so it is not a confident microphone.
    timeline.append_window(&constant(0.7, FRAME), &constant(0.5, FRAME), SR);

    let attribution = timeline.classify_segment(0.0, 100.0);
    assert_ne!(
        attribution.audio_source,
        TranscriptAudioSource::Microphone,
        "cross-talk must not be labelled a confident microphone (SC-002)"
    );
    assert_eq!(attribution.audio_source, TranscriptAudioSource::Mixed);

    let (source, _confidence) = segment_attribution_fields(Some(attribution));
    assert_ne!(source.as_deref(), Some("microphone"));
}

/// SC-004 seam: when attribution is absent (setting disabled / segment not classified)
/// the worker attaches NULL fields — never a fabricated label.
#[test]
fn disabled_attribution_yields_null_fields() {
    let (source, confidence) = segment_attribution_fields(None);
    assert_eq!(source, None);
    assert_eq!(confidence, None);
}

/// SC-003: `classify_segment` runs one cheap pass over the retained (pruned) timeline frames —
/// no extra audio decode. Its
/// signature takes only `(start_ms, end_ms)` over `&self`, so it *cannot* re-decode or
/// mutate audio (compile-time proof); this guards that it stays a cheap, deterministic,
/// side-effect-free read even over a long timeline, so attribution adds no perceptible
/// latency.
#[test]
fn classify_segment_is_cheap_and_side_effect_free() {
    let mut timeline = SourceAttributionTimeline::new();
    for _ in 0..600 {
        // 60 s of 100 ms frames.
        timeline.append_window(&constant(0.6, FRAME), &constant(0.2, FRAME), SR);
    }

    let first = timeline.classify_segment(10_000.0, 13_000.0);

    let start = std::time::Instant::now();
    for _ in 0..1_000 {
        let again = timeline.classify_segment(10_000.0, 13_000.0);
        // Deterministic: identical inputs -> identical output, no accumulated state.
        assert_eq!(again.audio_source, first.audio_source);
        assert_eq!(again.source_confidence, first.source_confidence);
    }
    // Loose upper bound — 1000 classifications over 600 frames is trivial work; a
    // regression that added a decode/allocation pass would blow well past this.
    assert!(
        start.elapsed() < std::time::Duration::from_millis(500),
        "classify_segment should stay cheap (no extra audio pass)"
    );
}

/// SC-004 (US3): the speaker-labels toggle gates classification. When disabled, the worker
/// skips `classify_segment` and emits NULL attribution regardless of the audio — segments
/// persist NULL and render no badge, and the transcript text/timing are untouched (the
/// classification path only *adds* the two optional fields). This mirrors the worker's
/// `if attribution_enabled { Some(classify) } else { None }` gate. The setting is read once
/// in `start_transcription_task`, so a mid-recording toggle does not affect the in-progress
/// session — it applies to the next recording.
///
/// (The store-backed `get/set_speaker_labels_enabled` round-trip is exercised via the running
/// app / a Tauri harness, not this pure unit test; here we pin the gating contract itself.)
#[test]
fn sc004_toggle_gates_attribution() {
    let mut timeline = SourceAttributionTimeline::new();
    timeline.append_window(&constant(0.8, FRAME), &constant(0.03, FRAME), SR);

    // Mirror the worker's gate: classify only when enabled.
    let gate = |enabled: bool| -> (Option<String>, Option<f32>) {
        let attribution = if enabled {
            Some(timeline.classify_segment(0.0, 100.0))
        } else {
            None
        };
        segment_attribution_fields(attribution)
    };

    // Disabled → NULL attribution (no badge), even though the audio is clearly mic-dominant.
    assert_eq!(gate(false), (None, None));

    // Enabled → the SAME audio yields a microphone label. Only the attribution fields differ
    // between the two paths; transcript text/timing are identical by construction (SC-004).
    let (source, confidence) = gate(true);
    assert_eq!(source.as_deref(), Some("microphone"));
    assert!(confidence.unwrap() >= 0.72);
}
