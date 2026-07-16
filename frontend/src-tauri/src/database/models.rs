use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct MeetingModel {
    pub id: String,
    pub title: String,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
    pub folder_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct DateTimeUtc(pub DateTime<Utc>);

impl From<NaiveDateTime> for DateTimeUtc {
    fn from(naive: NaiveDateTime) -> Self {
        DateTimeUtc(DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc))
    }
}

// Renamed from TranscriptSegment to Transcript to match the table name
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Transcript {
    pub id: String,
    pub meeting_id: String,
    pub transcript: String,
    pub timestamp: String,
    pub summary: Option<String>,
    pub action_items: Option<String>,
    pub key_points: Option<String>,
    // Recording-relative timestamps for audio-transcript synchronization
    pub audio_start_time: Option<f64>,
    pub audio_end_time: Option<f64>,
    pub duration: Option<f64>,
    // Speaker source attribution (Me / Guest labels); NULL = attribution unavailable
    pub audio_source: Option<String>,
    pub source_confidence: Option<f64>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct SummaryProcess {
    pub meeting_id: String,
    pub status: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub error: Option<String>,
    pub result: Option<String>, // JSON
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    pub chunk_count: i64,
    pub processing_time: f64,
    pub metadata: Option<String>, // JSON
    pub result_backup: Option<String>, // Backup of result before regeneration
    pub result_backup_timestamp: Option<chrono::DateTime<chrono::Utc>>, // When backup was created
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct TranscriptChunk {
    pub meeting_id: String,
    pub meeting_name: Option<String>,
    pub transcript_text: String,
    pub model: String,
    pub model_name: String,
    pub chunk_size: Option<i64>,
    pub overlap: Option<i64>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Setting {
    pub id: String,
    pub provider: String,
    pub model: String,
    #[sqlx(rename = "whisperModel")]
    #[serde(rename = "whisperModel")]
    pub whisper_model: String,
    #[sqlx(rename = "groqApiKey")]
    #[serde(rename = "groqApiKey")]
    pub groq_api_key: Option<String>,
    #[sqlx(rename = "openaiApiKey")]
    #[serde(rename = "openaiApiKey")]
    pub openai_api_key: Option<String>,
    #[sqlx(rename = "anthropicApiKey")]
    #[serde(rename = "anthropicApiKey")]
    pub anthropic_api_key: Option<String>,
    #[sqlx(rename = "ollamaApiKey")]
    #[serde(rename = "ollamaApiKey")]
    pub ollama_api_key: Option<String>,
    #[sqlx(rename = "openRouterApiKey")]
    #[serde(rename = "openRouterApiKey")]
    pub open_router_api_key: Option<String>,
    #[sqlx(rename = "ollamaEndpoint")]
    #[serde(rename = "ollamaEndpoint")]
    pub ollama_endpoint: Option<String>,
    /// Custom OpenAI-compatible endpoint configuration stored as JSON
    #[sqlx(rename = "customOpenAIConfig")]
    #[serde(rename = "customOpenAIConfig")]
    pub custom_openai_config: Option<String>,
}

impl Setting {
    /// Parse the custom OpenAI config from JSON string
    pub fn get_custom_openai_config(&self) -> Option<crate::summary::CustomOpenAIConfig> {
        self.custom_openai_config.as_ref().and_then(|json| {
            serde_json::from_str(json).ok()
        })
    }
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct TranscriptSetting {
    pub id: String,
    pub provider: String,
    pub model: String,
    #[sqlx(rename = "whisperApiKey")]
    #[serde(rename = "whisperApiKey")]
    pub whisper_api_key: Option<String>,
    #[sqlx(rename = "deepgramApiKey")]
    #[serde(rename = "deepgramApiKey")]
    pub deepgram_api_key: Option<String>,
    #[sqlx(rename = "elevenLabsApiKey")]
    #[serde(rename = "elevenLabsApiKey")]
    pub eleven_labs_api_key: Option<String>,
    #[sqlx(rename = "groqApiKey")]
    #[serde(rename = "groqApiKey")]
    pub groq_api_key: Option<String>,
    #[sqlx(rename = "openaiApiKey")]
    #[serde(rename = "openaiApiKey")]
    pub openai_api_key: Option<String>,
}

/// Valid `audio_source` wire values for a transcript segment (per contracts/ipc-and-schema.md
/// and data-model.md). Kept local to avoid coupling the database module to `audio::source_attribution`.
const VALID_AUDIO_SOURCES: [&str; 4] = ["microphone", "system", "mixed", "unknown"];

/// Normalizes transcript speaker-source attribution fields before persistence so the DB `CHECK`
/// constraints can never be violated by frontend/event input.
///
/// - Maps any `audio_source` outside {microphone, system, mixed, unknown} to `None`.
/// - Drops `source_confidence` when there is no valid `audio_source`.
/// - Sets `source_confidence` to `None` when it is non-finite or outside `[0.0, 1.0]`
///   (per data-model.md §Validation / testing-strategy.md: "NaN/>1 confidence -> NULL" — NULL, not clamp).
pub fn normalize_transcript_source_fields(
    source: Option<String>,
    confidence: Option<f64>,
) -> (Option<String>, Option<f64>) {
    let source = source.filter(|s| VALID_AUDIO_SOURCES.contains(&s.as_str()));

    if source.is_none() {
        // No (valid) source => confidence is meaningless.
        return (None, None);
    }

    let confidence = confidence.filter(|c| c.is_finite() && (0.0..=1.0).contains(c));

    (source, confidence)
}

#[cfg(test)]
mod tests {
    use super::normalize_transcript_source_fields;

    #[test]
    fn keeps_valid_source_and_confidence() {
        let (s, c) = normalize_transcript_source_fields(Some("microphone".to_string()), Some(0.8));
        assert_eq!(s.as_deref(), Some("microphone"));
        assert_eq!(c, Some(0.8));
    }

    #[test]
    fn accepts_all_valid_sources() {
        for src in ["microphone", "system", "mixed", "unknown"] {
            let (s, _) = normalize_transcript_source_fields(Some(src.to_string()), Some(0.5));
            assert_eq!(s.as_deref(), Some(src));
        }
    }

    #[test]
    fn drops_confidence_when_source_missing() {
        let (s, c) = normalize_transcript_source_fields(None, Some(0.9));
        assert_eq!(s, None);
        assert_eq!(c, None);
    }

    #[test]
    fn maps_out_of_enum_source_to_none_and_drops_confidence() {
        let (s, c) = normalize_transcript_source_fields(Some("speaker".to_string()), Some(0.9));
        assert_eq!(s, None);
        assert_eq!(c, None);
    }

    #[test]
    fn nulls_out_of_range_confidence() {
        // Contract: an out-of-range confidence is set to NULL (never clamped).
        let (_, hi) = normalize_transcript_source_fields(Some("system".to_string()), Some(1.7));
        assert_eq!(hi, None);
        let (_, lo) = normalize_transcript_source_fields(Some("system".to_string()), Some(-0.4));
        assert_eq!(lo, None);
        // Boundaries are kept.
        let (_, one) = normalize_transcript_source_fields(Some("system".to_string()), Some(1.0));
        assert_eq!(one, Some(1.0));
        let (_, zero) = normalize_transcript_source_fields(Some("system".to_string()), Some(0.0));
        assert_eq!(zero, Some(0.0));
    }

    #[test]
    fn nulls_non_finite_confidence() {
        let (_, nan) = normalize_transcript_source_fields(Some("mixed".to_string()), Some(f64::NAN));
        assert_eq!(nan, None);
        let (_, inf) =
            normalize_transcript_source_fields(Some("mixed".to_string()), Some(f64::INFINITY));
        assert_eq!(inf, None);
    }

    #[test]
    fn allows_source_without_confidence() {
        let (s, c) = normalize_transcript_source_fields(Some("microphone".to_string()), None);
        assert_eq!(s.as_deref(), Some("microphone"));
        assert_eq!(c, None);
    }
}
